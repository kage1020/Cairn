//! Readers for the lockfile's scalar values, worded as `spec/versioning-editions` "Provenance and
//! lock" words them. `serde_norway` names the field path and position only of a refusal raised
//! while a visitor holds the value, so each value is checked inside its visitor.

use std::fmt;

use serde::de::{self, DeserializeSeed, Deserializer, IgnoredAny, SeqAccess, Unexpected, Visitor};

use crate::calver::parse_language_version;

/// A string `accepts` admits, which `expecting` describes.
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

/// A whole number from `least` to `most`, which `what` names.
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

impl<T: Integer> Visitor<'_> for Whole<T> {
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
}

impl<'de, T: Integer> DeserializeSeed<'de> for Whole<T> {
    type Value = T;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<T, D::Error> {
        deserializer.deserialize_any(self)
    }
}

/// Three whole numbers, each one `each` reads, which `what` names.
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
        let mut values = [self.each.least; 3];
        for (len, value) in values.iter_mut().enumerate() {
            *value = seq
                .next_element_seed(self.each)?
                .ok_or_else(|| de::Error::invalid_length(len, &self))?;
        }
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

/// An `mc_version`, which every version table spells in printable ASCII and `cairn info` prints
/// inside one line of its report.
pub(super) fn version_label<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    deserializer.deserialize_str(Text {
        expecting: "an `mc_version` of printable ASCII characters, such as `1.21.4`",
        accepts: |label| label.chars().all(|c| c == ' ' || c.is_ascii_graphic()),
    })
}
