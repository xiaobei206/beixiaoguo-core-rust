//! A small RFC3339 timestamp value with Go time.Time zero-value semantics.

use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// JSON representation of Go's zero time.Time value.
pub const GO_ZERO_TIME: &str = "0001-01-01T00:00:00Z";

/// RFC3339 timestamp serialized as a JSON string.
///
/// A missing or null input becomes the zero timestamp, and the value is still
/// serialized. This matches Go encoding/json: time.Time is a struct and is not
/// omitted by omitempty, even when its value is zero.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GoTime(String);

impl GoTime {
    /// Constructs a timestamp after checking its RFC3339 shape.
    pub fn parse(value: impl Into<String>) -> Result<Self, &'static str> {
        let value = value.into();
        if is_rfc3339(&value) {
            Ok(Self(value))
        } else {
            Err("timestamp must be RFC3339")
        }
    }

    /// Returns the stored RFC3339 representation.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Reports whether this is Go's zero time value.
    pub fn is_zero(&self) -> bool {
        self.0 == GO_ZERO_TIME
    }
}

impl Default for GoTime {
    fn default() -> Self {
        Self(GO_ZERO_TIME.to_owned())
    }
}

impl Serialize for GoTime {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for GoTime {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match Option::<String>::deserialize(deserializer)? {
            None => Ok(Self::default()),
            Some(value) if is_rfc3339(&value) => Ok(Self(value)),
            Some(_) => Err(D::Error::custom("timestamp must be RFC3339")),
        }
    }
}

fn is_ascii_digits(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.iter().all(u8::is_ascii_digit)
}

fn is_rfc3339(value: &str) -> bool {
    if value == GO_ZERO_TIME {
        return true;
    }

    let bytes = value.as_bytes();
    if bytes.len() < 20
        || !is_ascii_digits(&bytes[0..4])
        || bytes[4] != b'-'
        || !is_ascii_digits(&bytes[5..7])
        || bytes[7] != b'-'
        || !is_ascii_digits(&bytes[8..10])
        || !matches!(bytes[10], b'T' | b't')
        || !is_ascii_digits(&bytes[11..13])
        || bytes[13] != b':'
        || !is_ascii_digits(&bytes[14..16])
        || bytes[16] != b':'
        || !is_ascii_digits(&bytes[17..19])
    {
        return false;
    }

    let mut zone = 19;
    if bytes.get(zone) == Some(&b'.') {
        zone += 1;
        let fraction_start = zone;
        while bytes.get(zone).is_some_and(u8::is_ascii_digit) {
            zone += 1;
        }
        if zone == fraction_start {
            return false;
        }
    }

    match bytes.get(zone) {
        Some(&b'Z') | Some(&b'z') => zone + 1 == bytes.len(),
        Some(&b'+') | Some(&b'-') => {
            bytes.len() == zone + 6
                && is_ascii_digits(&bytes[zone + 1..zone + 3])
                && bytes[zone + 3] == b':'
                && is_ascii_digits(&bytes[zone + 4..zone + 6])
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{GO_ZERO_TIME, GoTime};

    #[test]
    fn accepts_rfc3339_and_keeps_zero_value() {
        let parsed = GoTime::parse("2026-12-06T06:00:00Z");
        assert!(parsed.is_ok());
        assert_eq!(GoTime::default().as_str(), GO_ZERO_TIME);
        assert!(GoTime::default().is_zero());
    }

    #[test]
    fn rejects_non_rfc3339_shape() {
        assert!(GoTime::parse("not-a-time").is_err());
    }
}
