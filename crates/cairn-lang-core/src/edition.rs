//! The Minecraft edition a build targets.

use std::fmt;
use std::str::FromStr;

use serde::de::{self, EnumAccess, Unexpected, VariantAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

/// A Minecraft edition Cairn can target.
///
/// Java sorts first: it is the base and Bedrock the diff (`spec/versioning-editions` "Backend =
/// data tables").
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Edition {
    /// Java Edition, written as `.nbt`.
    Java,
    /// Bedrock Edition, written as `.mcstructure`.
    Bedrock,
}

impl Edition {
    /// The lowercase name, as `--edition` spells it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Java => "java",
            Self::Bedrock => "bedrock",
        }
    }

    /// The capitalized name, as prose writes it.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Java => "Java",
            Self::Bedrock => "Bedrock",
        }
    }

    /// The edition this one is not.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Java => Self::Bedrock,
            Self::Bedrock => Self::Java,
        }
    }

    /// The editions a front end with one optional pin is about: the pin, or both without one.
    #[must_use]
    pub fn weighed(pin: Option<Self>) -> Vec<Self> {
        pin.map_or_else(|| vec![Self::Java, Self::Bedrock], |one| vec![one])
    }
}

impl fmt::Display for Edition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A string that names no edition.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "unknown edition `{input}`. Valid: java, bedrock. Fix: pass one of the supported edition names"
)]
pub struct UnknownEdition {
    /// The string as the caller passed it.
    pub input: String,
}

impl FromStr for Edition {
    type Err = UnknownEdition;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "java" => Ok(Self::Java),
            "bedrock" => Ok(Self::Bedrock),
            other => Err(UnknownEdition {
                input: other.to_owned(),
            }),
        }
    }
}

impl<'de> Deserialize<'de> for Edition {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(EditionVisitor)
    }
}

/// Reads an [`Edition`] from its lowercase name, plain or as a YAML tag on no value.
struct EditionVisitor;

impl<'de> Visitor<'de> for EditionVisitor {
    type Value = Edition;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("`java` or `bedrock`")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Edition, E> {
        value
            .parse()
            .map_err(|_| E::unknown_variant(value, &["java", "bedrock"]))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Edition, E> {
        Err(E::invalid_type(Unexpected::Other("null"), &self))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<Edition, A::Error> {
        let (edition, variant): (Edition, _) = data.variant()?;
        variant.unit_variant().map_err(|_: A::Error| {
            de::Error::invalid_value(
                Unexpected::Other(&format!("`!{edition}` tagging a value")),
                &self,
            )
        })?;
        Ok(edition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_and_as_str_agree() {
        assert_eq!(Edition::Java.as_str(), "java");
        assert_eq!(Edition::Bedrock.as_str(), "bedrock");
        assert_eq!(Edition::Java.to_string(), "java");
        assert_eq!(Edition::Bedrock.to_string(), "bedrock");
    }

    #[test]
    fn from_str_accepts_canonical_names() {
        assert_eq!("java".parse::<Edition>().unwrap(), Edition::Java);
        assert_eq!("bedrock".parse::<Edition>().unwrap(), Edition::Bedrock);
    }

    #[test]
    fn from_str_rejects_unknown_carrying_input() {
        let err = "foo".parse::<Edition>().unwrap_err();
        assert_eq!(err.input, "foo");
        assert_eq!(
            err.to_string(),
            "unknown edition `foo`. Valid: java, bedrock. Fix: pass one of the supported edition names",
        );
    }

    #[test]
    fn from_str_is_case_sensitive() {
        assert!("Java".parse::<Edition>().is_err());
        assert!("BEDROCK".parse::<Edition>().is_err());
    }

    #[test]
    fn ord_puts_java_before_bedrock() {
        assert!(Edition::Java < Edition::Bedrock);
    }

    #[test]
    fn serde_uses_the_lowercase_name() {
        for edition in [Edition::Java, Edition::Bedrock] {
            let json = serde_json::to_string(&edition).unwrap();
            assert_eq!(json, format!("\"{edition}\""));
            assert_eq!(serde_json::from_str::<Edition>(&json).unwrap(), edition);
        }
        assert!(serde_json::from_str::<Edition>("\"Java\"").is_err());
    }

    #[test]
    fn yaml_reads_the_name_plain_or_as_a_tag_and_names_both_otherwise() {
        assert_eq!(
            serde_norway::from_str::<Edition>("java").unwrap(),
            Edition::Java
        );
        assert_eq!(
            serde_norway::from_str::<Edition>("!bedrock").unwrap(),
            Edition::Bedrock
        );
        for (yaml, refusal) in [
            (
                "1",
                "invalid type: integer `1`, expected `java` or `bedrock`",
            ),
            ("~", "invalid type: null, expected `java` or `bedrock`"),
            (
                "!jav",
                "unknown variant `jav`, expected `java` or `bedrock`",
            ),
            (
                "!java x",
                "invalid value: `!java` tagging a value, expected `java` or `bedrock`",
            ),
            (
                "!java {}",
                "invalid value: `!java` tagging a value, expected `java` or `bedrock`",
            ),
        ] {
            assert_eq!(
                serde_norway::from_str::<Edition>(yaml)
                    .unwrap_err()
                    .to_string(),
                refusal,
                "{yaml}",
            );
        }
    }

    #[test]
    fn json_reads_the_name_alone() {
        assert_eq!(
            serde_json::from_str::<Edition>(r#"{"java": null}"#)
                .unwrap_err()
                .to_string(),
            "invalid type: map, expected `java` or `bedrock` at line 1 column 1",
        );
    }
}
