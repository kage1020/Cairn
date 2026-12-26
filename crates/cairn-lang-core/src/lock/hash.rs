//! sha256 hashing for [`super::Lockfile`].

use std::fmt;

use serde::de::{self, EnumAccess, Unexpected, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::block_array::BlockArrayIr;
use crate::yaml_value::tagged;

const PREFIX: &str = "sha256:";
const HEX_LEN: usize = 64;

/// Hex-encoded sha256 with the `sha256:` prefix `spec/versioning-editions` "Provenance and lock"
/// gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashHex(String);

/// A string that is not `sha256:<hex64>`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum HashParseError {
    /// Missing or wrong prefix.
    #[error("hash is missing the `sha256:` prefix")]
    MissingPrefix,
    /// Hex body had the wrong length.
    #[error("hash hex body must be {HEX_LEN} chars, got {got}")]
    WrongLength {
        /// Length actually seen.
        got: usize,
    },
    /// Hex body contained a character that is not a lower-case hex digit.
    #[error(
        "hash hex body has `{}` at index {index}, which is not a lower-case hex digit",
        .found.escape_debug()
    )]
    NotLowerHexDigit {
        /// Byte index within the hex body.
        index: usize,
        /// The character at that index.
        found: char,
    },
}

impl HashHex {
    /// The all-zero hash, written into [`super::LockInputs`] for inputs not hashed yet.
    pub const ZERO_STR: &'static str =
        "sha256:0000000000000000000000000000000000000000000000000000000000000000";

    /// The sha256 of `bytes`.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let digest = Sha256::digest(bytes);
        let mut hex = String::with_capacity(PREFIX.len() + digest.len() * 2);
        hex.push_str(PREFIX);
        for byte in digest {
            use std::fmt::Write as _;
            write!(&mut hex, "{byte:02x}").expect("writing to a String never fails");
        }
        Self(hex)
    }

    /// `sha256:000...000`, for inputs not yet populated.
    #[must_use]
    pub fn zero() -> Self {
        Self(Self::ZERO_STR.to_owned())
    }

    /// Parse a `sha256:<hex64>` literal, its digits in lower case as [`Self::from_bytes`] writes
    /// them.
    ///
    /// # Errors
    ///
    /// [`HashParseError`] when the prefix or hex body is malformed.
    pub fn parse(s: &str) -> Result<Self, HashParseError> {
        let body = s
            .strip_prefix(PREFIX)
            .ok_or(HashParseError::MissingPrefix)?;
        if body.len() != HEX_LEN {
            return Err(HashParseError::WrongLength { got: body.len() });
        }
        // A digest has one spelling, so comparing hashes as text compares digests.
        if let Some((index, found)) = body
            .char_indices()
            .find(|&(_, c)| !matches!(c, '0'..='9' | 'a'..='f'))
        {
            return Err(HashParseError::NotLowerHexDigit { index, found });
        }
        Ok(Self(s.to_owned()))
    }

    /// Borrow the underlying `sha256:<hex64>` literal.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HashHex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for HashHex {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for HashHex {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(HashVisitor)
    }
}

/// Reads a [`HashHex`] from a string.
struct HashVisitor;

impl<'de> Visitor<'de> for HashVisitor {
    type Value = HashHex;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a hash, `{PREFIX}` and {HEX_LEN} lower-case hex digits")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<HashHex, E> {
        HashHex::parse(value).map_err(E::custom)
    }

    fn visit_unit<E: de::Error>(self) -> Result<HashHex, E> {
        Err(E::invalid_type(Unexpected::Other("null"), &self))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<HashHex, A::Error> {
        tagged(data, &self)
    }
}

/// Errors raised while hashing inputs into a [`HashHex`].
#[derive(Debug, Error)]
pub enum HashError {
    /// Serialising the block-array IR failed.
    #[error("hashing resolved IR: {0}")]
    SerialiseIr(#[from] serde_json::Error),
}

/// Hash the raw `.crn` source bytes the parser saw.
#[must_use]
pub fn hash_source(src: &str) -> HashHex {
    HashHex::from_bytes(src.as_bytes())
}

/// Hash the lowered block-array IR's JSON, which is deterministic because the IR keeps its order.
///
/// # Errors
///
/// [`HashError::SerialiseIr`] if `serde_json` cannot encode the IR.
pub fn hash_resolved_ir(ir: &BlockArrayIr) -> Result<HashHex, HashError> {
    let bytes = serde_json::to_vec(ir)?;
    Ok(HashHex::from_bytes(&bytes))
}

#[cfg(test)]
mod tests {
    use super::HashHex;

    #[test]
    fn zero_is_the_prefix_and_sixty_four_hex_zeros() {
        assert_eq!(HashHex::ZERO_STR, format!("sha256:{}", "0".repeat(64)));
        assert_eq!(
            HashHex::parse(HashHex::ZERO_STR).expect("the zero hash parses"),
            HashHex::zero(),
        );
    }
}
