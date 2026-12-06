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
    /// Constructs a timestamp after validating its RFC3339 calendar and offset.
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

fn digits(bytes: &[u8], start: usize, length: usize) -> Option<u32> {
    let end = start.checked_add(length)?;
    let slice = bytes.get(start..end)?;
    if slice.is_empty() || !slice.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(slice).ok()?.parse().ok()
}

fn is_rfc3339(value: &str) -> bool {
    if value == GO_ZERO_TIME {
        return true;
    }

    let bytes = value.as_bytes();
    if bytes.len() < 20
        || bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || bytes.get(10) != Some(&b'T')
        || bytes.get(13) != Some(&b':')
        || bytes.get(16) != Some(&b':')
    {
        return false;
    }

    let Some(year) = digits(bytes, 0, 4) else {
        return false;
    };
    let Some(month) = digits(bytes, 5, 2) else {
        return false;
    };
    let Some(day) = digits(bytes, 8, 2) else {
        return false;
    };
    let Some(hour) = digits(bytes, 11, 2) else {
        return false;
    };
    let Some(minute) = digits(bytes, 14, 2) else {
        return false;
    };
    let Some(second) = digits(bytes, 17, 2) else {
        return false;
    };

    if !(1..=12).contains(&month)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return false;
    }

    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        2 if leap_year => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if day == 0 || day > days_in_month {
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
        Some(&b'Z') => zone + 1 == bytes.len(),
        Some(&b'+') | Some(&b'-') => {
            if bytes.len() != zone + 6 || bytes.get(zone + 3) != Some(&b':') {
                return false;
            }
            let Some(offset_hour) = digits(bytes, zone + 1, 2) else {
                return false;
            };
            let Some(offset_minute) = digits(bytes, zone + 4, 2) else {
                return false;
            };
            offset_hour <= 23 && offset_minute <= 59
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
    fn rejects_invalid_calendar_clock_and_offsets() {
        for invalid in [
            "2026-99-99T25:61:61Z",
            "2026-02-29T12:00:00Z",
            "2026-04-31T12:00:00Z",
            "2026-12-06T24:00:00Z",
            "2026-12-06T12:00:00+99:00",
            "2026-12-06T12:00:00. +00:00",
        ] {
            assert!(GoTime::parse(invalid).is_err(), "accepted {invalid}");
        }
    }
}
