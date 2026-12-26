//! Readers for the lockfile's values, refusing in the words of `spec/versioning-editions`
//! "Provenance and lock". `serde_norway` puts a refusal raised after a value's visitor returns on
//! the mapping holding the value, so each value is checked inside its visitor.

use std::fmt;

use serde::de::{
    self, DeserializeSeed, Deserializer, EnumAccess, IgnoredAny, SeqAccess, Unexpected, Visitor,
};

use crate::calver::parse_language_version;
use crate::lex::{is_ident, is_word};

/// Reads a string that `accepts` admits, described to a refusal as `expecting`.
struct Text {
    expecting: &'static str,
    accepts: fn(&str) -> bool,
}

impl Visitor<'_> for Text {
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
}

/// An integer type a lock value is read into.
trait Integer: Copy + PartialOrd + TryFrom<i128> + fmt::Display {}

impl<T: Copy + PartialOrd + TryFrom<i128> + fmt::Display> Integer for T {}

/// Reads a whole number from `least` to `most`, described to a refusal as `what`.
#[derive(Clone, Copy)]
struct Whole<T> {
    what: &'static str,
    least: T,
    most: T,
}

impl<T: Integer> Whole<T> {
    fn within<E: de::Error>(self, value: i128, shown: Unexpected<'_>) -> Result<T, E> {
        T::try_from(value)
            .ok()
            .filter(|value| (self.least..=self.most).contains(value))
            .ok_or_else(|| E::invalid_value(shown, &self))
    }
}

impl<'de, T: Integer> Visitor<'de> for Whole<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} from {} to {}", self.what, self.least, self.most)
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<T, E> {
        self.within(value.into(), Unexpected::Signed(value))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<T, E> {
        self.within(value.into(), Unexpected::Unsigned(value))
    }

    fn visit_i128<E: de::Error>(self, value: i128) -> Result<T, E> {
        self.within(value, Unexpected::Other(&format!("integer `{value}`")))
    }

    fn visit_u128<E: de::Error>(self, value: u128) -> Result<T, E> {
        let shown = format!("integer `{value}`");
        let value = i128::try_from(value)
            .map_err(|_| E::invalid_value(Unexpected::Other(&shown), &self))?;
        self.within(value, Unexpected::Other(&shown))
    }

    fn visit_unit<E: de::Error>(self) -> Result<T, E> {
        Err(E::invalid_type(Unexpected::Other("null"), &self))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<T, A::Error> {
        tagged(data, &self)
    }
}

/// Refuses a value under a tag of the document's own, such as `!foo 1`, which `serde_norway` hands
/// a visitor as an enum.
fn tagged<'de, A: EnumAccess<'de>, V>(data: A, expected: &dyn de::Expected) -> Result<V, A::Error> {
    let (tag, _) = data.variant::<String>()?;
    Err(de::Error::invalid_type(
        Unexpected::Other(&format!("value tagged `!{tag}`")),
        expected,
    ))
}

impl<'de, T: Integer> DeserializeSeed<'de> for Whole<T> {
    type Value = T;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<T, D::Error> {
        deserializer.deserialize_any(self)
    }
}

/// Reads three whole numbers, each with `each`, described to a refusal as `what`.
struct Triple<T> {
    what: &'static str,
    each: Whole<T>,
}

impl<'de, T: Integer> Visitor<'de> for Triple<T> {
    type Value = [T; 3];

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of three whole numbers", self.what)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<[T; 3], A::Error> {
        let mut next = |len: usize| -> Result<T, A::Error> {
            seq.next_element_seed(self.each)?
                .ok_or_else(|| de::Error::invalid_length(len, &self))
        };
        let values = [next(0)?, next(1)?, next(2)?];
        let mut len = values.len();
        while seq.next_element::<IgnoredAny>()?.is_some() {
            len += 1;
        }
        if len == values.len() {
            Ok(values)
        } else {
            Err(de::Error::invalid_length(len, &self))
        }
    }

    fn visit_unit<E: de::Error>(self) -> Result<[T; 3], E> {
        Err(E::invalid_type(Unexpected::Other("null"), &self))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<[T; 3], A::Error> {
        tagged(data, &self)
    }
}

/// A `lock_schema_version`, refusing `0`, which names no revision.
pub(super) fn schema_revision<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    deserializer.deserialize_any(Whole {
        what: "a whole `lock_schema_version`",
        least: 1,
        most: u32::MAX,
    })
}

/// A target's `data_version`.
pub(super) fn data_version<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i32, D::Error> {
    deserializer.deserialize_any(Whole {
        what: "a whole `data_version`",
        least: i32::MIN,
        most: i32::MAX,
    })
}

/// A placement's or walkway's `origin`.
pub(super) fn origin<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[i32; 3], D::Error> {
    deserializer.deserialize_any(Triple {
        what: "an `origin`",
        each: Whole {
            what: "a whole number",
            least: i32::MIN,
            most: i32::MAX,
        },
    })
}

/// A placement's or walkway's `dims`.
pub(super) fn dims<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u32; 3], D::Error> {
    deserializer.deserialize_any(Triple {
        what: "`dims`",
        each: Whole {
            what: "a whole number",
            least: u32::MIN,
            most: u32::MAX,
        },
    })
}

/// A `cairn_version`, which is a release as `cairn --version` prints it.
pub(super) fn release_version<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    deserializer.deserialize_str(Text {
        expecting: "a `cairn_version` naming a Cairn release, `YYYY.M` or `YYYY.M.PATCH`",
        // `parse_language_version` accepts trailing whitespace, which the report would print.
        accepts: |version| {
            version.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                && parse_language_version(version).is_ok()
        },
    })
}

/// The first character of version label `label` that a lock cannot record, one outside printable
/// ASCII from the space to `~`.
#[must_use]
pub fn unrecordable_label_char(label: &str) -> Option<char> {
    label.chars().find(|&c| c != ' ' && !c.is_ascii_graphic())
}

/// An `mc_version`, which every version table spells in printable ASCII and `cairn info` prints
/// inside one line of its report.
pub(super) fn version_label<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    deserializer.deserialize_str(Text {
        expecting: "an `mc_version` of printable ASCII characters, such as `1.21.4`",
        accepts: |label| !label.is_empty() && unrecordable_label_char(label).is_none(),
    })
}

/// A placement's `def` or `theme`, which a source spells as one identifier.
pub(super) fn name<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    deserializer.deserialize_str(Text {
        expecting: "a name of ASCII letters, digits and `_`, other than `true` and `false`",
        accepts: is_ident,
    })
}

/// A walkway's `path_material`.
pub(super) fn block_id<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    deserializer.deserialize_str(Text {
        expecting: "a block id, `namespace:path`, such as `minecraft:gravel`",
        accepts: |id| {
            id.split_once(':')
                .is_some_and(|(namespace, path)| is_word(namespace) && is_word(path))
        },
    })
}
