//! Visitors for one YAML scalar, which read it as its tag types it and refuse a value under a tag
//! of the document's own.

use std::fmt;

use serde::de::{self, Deserialize, Deserializer, EnumAccess, MapAccess, SeqAccess, Unexpected};

/// Refuses a value under a tag of the document's own, such as `!foo 1`, which `serde_norway` hands
/// a visitor as an enum.
pub(crate) fn tagged<'de, A: EnumAccess<'de>, V>(
    data: A,
    expected: &dyn de::Expected,
) -> Result<V, A::Error> {
    let (tag, _) = data.variant::<String>()?;
    Err(de::Error::invalid_type(
        Unexpected::Other(&format!("value tagged `!{tag}`")),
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
pub(crate) struct Untagged;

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
