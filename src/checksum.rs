use crate::keccak::keccak256;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    Length(usize),
    BadDigit(char),
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::Length(len) => write!(f, "address must be 40 hex characters, got {len}"),
            AddressError::BadDigit(ch) => write!(f, "invalid hex digit: {ch}"),
        }
    }
}

impl std::error::Error for AddressError {}

fn strip_prefix(input: &str) -> &str {
    input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input)
}

fn lower_hex(input: &str) -> Result<String, AddressError> {
    let raw = strip_prefix(input);
    let len = raw.len();
    if len != 40 {
        return Err(AddressError::Length(len));
    }
    let mut lower = String::with_capacity(40);
    for ch in raw.chars() {
        if !ch.is_ascii_hexdigit() {
            return Err(AddressError::BadDigit(ch));
        }
        lower.push(ch.to_ascii_lowercase());
    }
    Ok(lower)
}

pub fn checksum(input: &str) -> Result<String, AddressError> {
    let lower = lower_hex(input)?;
    let digest = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");
    for (i, ch) in lower.chars().enumerate() {
        if ch.is_ascii_alphabetic() {
            let nibble = if i % 2 == 0 {
                digest[i / 2] >> 4
            } else {
                digest[i / 2] & 0x0f
            };
            if nibble >= 8 {
                out.push(ch.to_ascii_uppercase());
            } else {
                out.push(ch);
            }
        } else {
            out.push(ch);
        }
    }
    Ok(out)
}

pub fn is_checksummed(input: &str) -> Result<bool, AddressError> {
    let expected = checksum(input)?;
    let raw = strip_prefix(input);
    Ok(format!("0x{raw}") == expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTOR: &str = "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359";

    #[test]
    fn applies_known_vector() {
        assert_eq!(
            checksum(VECTOR).unwrap(),
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"
        );
    }

    #[test]
    fn accepts_missing_prefix() {
        assert_eq!(
            checksum("fb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap(),
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"
        );
    }

    #[test]
    fn rejects_wrong_length() {
        assert_eq!(checksum("0x1234"), Err(AddressError::Length(4)));
    }

    #[test]
    fn rejects_non_hex_digit() {
        let input = "0xgb6916095ca1df60bb79ce92ce3ea74c37c5d359";
        assert_eq!(checksum(input), Err(AddressError::BadDigit('g')));
    }

    #[test]
    fn verifies_exact_casing() {
        assert!(is_checksummed("0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359").unwrap());
        assert!(!is_checksummed(VECTOR).unwrap());
    }
}
