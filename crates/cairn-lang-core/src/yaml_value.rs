//! Visitors for one YAML scalar, which read it as its tag types it and refuse a value under a tag
//! of the document's own.

use std::borrow::Cow;
use std::fmt;

use serde::de::{
    self, Deserialize, DeserializeOwned, Deserializer, EnumAccess, MapAccess, SeqAccess, Unexpected,
};

/// What every tag YAML defines, such as `!!str`, starts with once resolved.
const YAML_NAMESPACE: &str = "tag:yaml.org,2002:";

/// What [`mark_tags`] puts ahead of a tag, the first `!` to have it reported and the second to
/// tell it from one written as `!foo`.
const MARK: &str = "!!";

/// `body` with [`MARK`] ahead of each tag of its own that it writes whole, as `!<foo>`, or through
/// a `%TAG` prefix.
pub(crate) fn mark_tags(body: &str) -> Cow<'_, str> {
    // `serde_norway` reads past a tag that does not start with `!`.
    let own = |at: &usize| {
        let tag = &body[*at..];
        !tag.starts_with('!') && !tag.starts_with(YAML_NAMESPACE)
    };
    let whole = body.match_indices("!<").map(|(at, tag)| at + tag.len());
    let prefixes = body.match_indices("%TAG").filter_map(|(at, directive)| {
        let blank = [' ', '\t'];
        let handle = body[at + directive.len()..].trim_start_matches(blank);
        let prefix = handle[handle.find(blank)?..].trim_start_matches(blank);
        Some(body.len() - prefix.len())
    });
    let mut marked: Vec<usize> = whole.chain(prefixes).filter(own).collect();
    if marked.is_empty() {
        return Cow::Borrowed(body);
    }
    marked.sort_unstable();
    let mut text = String::with_capacity(body.len() + marked.len() * MARK.len());
    let mut from = 0;
    for at in marked {
        text.push_str(&body[from..at]);
        text.push_str(MARK);
        from = at;
    }
    text.push_str(&body[from..]);
    Cow::Owned(text)
}

/// `body` as a `T`, with a tag of the document's own refused wherever it stands: as the field under
/// it says what it takes, or else as [`Untagged`] does.
pub(crate) fn from_untagged_str<T: DeserializeOwned>(body: &str) -> Result<T, serde_norway::Error> {
    let marked = mark_tags(body);
    if let Err(tagged) = serde_norway::from_str::<Untagged>(&marked) {
        return Err(serde_norway::from_str::<T>(&marked).err().unwrap_or(tagged));
    }
    // The marks also stand in text that only looks like a tag.
    serde_norway::from_str(body)
}

/// Refuses a value under a tag of the document's own, such as `!foo 1`, which `serde_norway` hands
/// a visitor as an enum.
pub(crate) fn tagged<'de, A: EnumAccess<'de>, V>(
    data: A,
    expected: &dyn de::Expected,
) -> Result<V, A::Error> {
    let (tag, _) = data.variant::<String>()?;
    // The library strips the first `!`, that of `MARK` included.
    let written = match tag.strip_prefix('!') {
        Some(whole) => format!("!<{whole}>"),
        None => format!("!{tag}"),
    };
    Err(de::Error::invalid_type(
        Unexpected::Other(&format!("value tagged `{written}`")),
        expected,
    ))
}

/// Reads a string that `accepts` admits, described to a refusal as `expecting`.
///
/// Read through `deserialize_any`: `deserialize_str` passes over a tag.
#[derive(Clone, Copy)]
pub(crate) struct Text {
    pub(crate) expecting: &'static str,
    pub(crate) accepts: fn(&str) -> bool,
}

impl Text {
    /// Reads any string.
    pub(crate) const fn any(expecting: &'static str) -> Self {
        Self {
            expecting,
            accepts: |_| true,
        }
    }

    fn number<E: de::Error>(self) -> Result<String, E> {
        Err(E::invalid_type(
            Unexpected::Other("number, not quoted text"),
            &self,
        ))
    }
}

impl<'de> de::Visitor<'de> for Text {
    type Value = String;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.expecting)
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<String, E> {
        if (self.accepts)(value) {
            Ok(value.to_owned())
        } else {
            Err(E::invalid_value(Unexpected::Str(value), &self))
        }
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<String, E> {
        self.number()
    }

    fn visit_u64<E: de::Error>(self, _: u64) -> Result<String, E> {
        self.number()
    }

    fn visit_i128<E: de::Error>(self, _: i128) -> Result<String, E> {
        self.number()
    }

    fn visit_u128<E: de::Error>(self, _: u128) -> Result<String, E> {
        self.number()
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<String, E> {
        self.number()
    }

    fn visit_unit<E: de::Error>(self) -> Result<String, E> {
        Err(E::invalid_type(Unexpected::Other("null"), &self))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<String, A::Error> {
        tagged(data, &self)
    }
}

/// What a refusal says a field that holds an identifier takes.
pub(crate) const IDENTIFIER: &str = "an identifier";

/// Reads `true` or `false`.
pub(crate) struct Flag;

impl<'de> de::Visitor<'de> for Flag {
    type Value = bool;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("`true` or `false`")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<bool, E> {
        Ok(value)
    }

    fn visit_unit<E: de::Error>(self) -> Result<bool, E> {
        Err(E::invalid_type(Unexpected::Other("null"), &self))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<bool, A::Error> {
        tagged(data, &self)
    }
}

/// A document of any shape in which nothing, a mapping or a list included, is under a tag of the
/// document's own.
struct Untagged;

impl<'de> Deserialize<'de> for Untagged {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UntaggedVisitor)
    }
}

struct UntaggedVisitor;

impl<'de> de::Visitor<'de> for UntaggedVisitor {
    type Value = Untagged;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a value under no tag of the document's own")
    }

    fn visit_bool<E>(self, _: bool) -> Result<Untagged, E> {
        Ok(Untagged)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Untagged, E> {
        Ok(Untagged)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Untagged, E> {
        Ok(Untagged)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Untagged, E> {
        Ok(Untagged)
    }

    fn visit_str<E>(self, _: &str) -> Result<Untagged, E> {
        Ok(Untagged)
    }

    fn visit_unit<E>(self) -> Result<Untagged, E> {
        Ok(Untagged)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Untagged, A::Error> {
        while seq.next_element::<Untagged>()?.is_some() {}
        Ok(Untagged)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Untagged, A::Error> {
        while map.next_entry::<Untagged, Untagged>()?.is_some() {}
        Ok(Untagged)
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<Untagged, A::Error> {
        tagged(data, &self)
    }
}
