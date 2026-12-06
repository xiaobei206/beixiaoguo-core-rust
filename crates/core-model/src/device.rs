//! Anonymous device DTOs and validation matching the pinned Go model.

use serde::{Deserialize, Serialize};

use crate::serde_helpers::{
    i32_or_null, i64_or_null, string_or_null, u16_or_null,
};
use crate::{CoreError, ErrorCode, GoTime};

/// Describes the configured device; it is not a hardware identifier.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeviceDescriptor {
    #[serde(default, deserialize_with = "string_or_null")]
    pub brand: String,
    #[serde(default, deserialize_with = "string_or_null")]
    pub model: String,
    #[serde(default, deserialize_with = "string_or_null")]
    pub os_version: String,
    #[serde(default, deserialize_with = "i32_or_null")]
    pub os_api: i32,
    #[serde(default, deserialize_with = "string_or_null")]
    pub build: String,
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "string_or_null"
    )]
    pub rom_version: String,
    #[serde(default, deserialize_with = "string_or_null")]
    pub resolution: String,
    #[serde(default, deserialize_with = "i32_or_null")]
    pub dpi: i32,
    #[serde(default, deserialize_with = "string_or_null")]
    pub channel: String,
}

impl DeviceDescriptor {
    /// Validates protocol-facing fields using the byte-length and delimiter
    /// restrictions enforced by the Go Core.
    pub fn validate(&self) -> Result<(), CoreError> {
        let required = [
            &self.brand,
            &self.model,
            &self.os_version,
            &self.build,
            &self.resolution,
            &self.channel,
        ];
        if required.iter().any(|value| {
            value.is_empty()
                || value.len() > 64
                || value.chars().any(char::is_control)
                || value.chars().any(|ch| matches!(ch, ';' | '(' | ')'))
        }) {
            return Err(CoreError::new(
                ErrorCode::InvalidArgument,
                "device.validate",
            ));
        }

        if !self.rom_version.is_empty()
            && (self.rom_version.trim().is_empty()
                || self.rom_version.len() > 64
                || self.rom_version.chars().any(char::is_control)
                || self
                    .rom_version
                    .chars()
                    .any(|ch| matches!(ch, ';' | '(' | ')')))
        {
            return Err(CoreError::new(
                ErrorCode::InvalidArgument,
                "device.validate",
            ));
        }
        if self.os_api <= 0 || self.dpi <= 0 {
            return Err(CoreError::new(
                ErrorCode::InvalidArgument,
                "device.validate",
            ));
        }

        let Some((height, width)) = self.resolution.split_once('*') else {
            return Err(CoreError::new(
                ErrorCode::InvalidArgument,
                "device.validate",
            ));
        };
        if height.is_empty()
            || width.is_empty()
            || !height.bytes().all(|byte| byte.is_ascii_digit())
            || !width.bytes().all(|byte| byte.is_ascii_digit())
            || width.contains('*')
        {
            return Err(CoreError::new(
                ErrorCode::InvalidArgument,
                "device.validate",
            ));
        }
        Ok(())
    }

    /// Uses the explicit ROM value or the Go-compatible release-keys suffix.
    pub fn playback_rom_version(&self) -> String {
        if !self.rom_version.is_empty() {
            return self.rom_version.clone();
        }
        if self.build.is_empty() || self.build.ends_with("+release-keys") {
            return self.build.clone();
        }
        format!("{}+release-keys", self.build)
    }
}

/// Versioned anonymous installation state. No account credentials or
/// device_token field exists in this model.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeviceProfile {
    #[serde(default, deserialize_with = "u16_or_null")]
    pub schema_version: u16,
    #[serde(default, deserialize_with = "device_descriptor_or_null")]
    pub device: DeviceDescriptor,
    #[serde(default, deserialize_with = "string_or_null")]
    pub cdid: String,
    #[serde(default, deserialize_with = "string_or_null")]
    pub openudid: String,
    #[serde(default, deserialize_with = "string_or_null")]
    pub clientudid: String,
    #[serde(default, deserialize_with = "string_or_null")]
    pub oaid: String,
    #[serde(default, deserialize_with = "string_or_null")]
    pub request_id: String,
    #[serde(
        default,
        rename = "device_id_str",
        skip_serializing_if = "String::is_empty",
        deserialize_with = "string_or_null"
    )]
    pub device_id: String,
    #[serde(
        default,
        rename = "install_id_str",
        skip_serializing_if = "String::is_empty",
        deserialize_with = "string_or_null"
    )]
    pub install_id: String,
    #[serde(
        default,
        rename = "klink_egdi",
        skip_serializing_if = "String::is_empty",
        deserialize_with = "string_or_null"
    )]
    pub klink_egdi: String,
    #[serde(
        default,
        skip_serializing_if = "String::is_empty",
        deserialize_with = "string_or_null"
    )]
    pub ttreq: String,
    #[serde(
        default,
        rename = "store_region",
        skip_serializing_if = "String::is_empty",
        deserialize_with = "string_or_null"
    )]
    pub store_region: String,
    #[serde(
        default,
        rename = "store_region_src",
        skip_serializing_if = "String::is_empty",
        deserialize_with = "string_or_null"
    )]
    pub store_region_src: String,
    #[serde(
        default,
        rename = "last_device_heartbeat_at",
        skip_serializing_if = "crate::serde_helpers::is_zero_i64",
        deserialize_with = "i64_or_null"
    )]
    pub last_device_heartbeat_at: i64,
    #[serde(
        default,
        rename = "last_device_heartbeat_attempt_at",
        skip_serializing_if = "crate::serde_helpers::is_zero_i64",
        deserialize_with = "i64_or_null"
    )]
    pub last_device_heartbeat_attempt_at: i64,
    #[serde(default)]
    pub created_at: GoTime,
    // Go encoding/json does not omit zero time.Time struct values.
    #[serde(default)]
    pub registered_at: GoTime,
}

impl DeviceProfile {
    /// Validates the persisted anonymous profile and paired registration IDs.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.schema_version != 1 || self.created_at.is_zero() {
            return Err(CoreError::new(
                ErrorCode::ProfileInvalid,
                "device.profile.validate",
            ));
        }
        self.device.validate().map_err(|_| {
            CoreError::new(ErrorCode::ProfileInvalid, "device.profile.validate")
        })?;

        let identifiers = [
            &self.cdid,
            &self.openudid,
            &self.clientudid,
            &self.oaid,
            &self.request_id,
        ];
        if identifiers.iter().any(|value| {
            value.is_empty() || value.len() > 64 || value.chars().any(char::is_control)
        }) {
            return Err(CoreError::new(
                ErrorCode::ProfileInvalid,
                "device.profile.validate",
            ));
        }
        if self.device_id.is_empty() != self.install_id.is_empty()
            || self.last_device_heartbeat_at < 0
            || self.last_device_heartbeat_attempt_at < 0
        {
            return Err(CoreError::new(
                ErrorCode::ProfileInvalid,
                "device.profile.validate",
            ));
        }

        let registered_ids = [&self.device_id, &self.install_id];
        if registered_ids.iter().any(|value| {
            !value.is_empty()
                && (value.trim() != value
                    || *value == "0"
                    || value.len() > 128
                    || value.chars().any(char::is_control)
                    || value.contains(';'))
        }) {
            return Err(CoreError::new(
                ErrorCode::ProfileInvalid,
                "device.profile.validate",
            ));
        }

        let guest_fields = [
            &self.klink_egdi,
            &self.ttreq,
            &self.store_region,
            &self.store_region_src,
        ];
        if guest_fields.iter().any(|value| {
            value.len() > 4096
                || value.chars().any(char::is_control)
                || value.contains(';')
        }) {
            return Err(CoreError::new(
                ErrorCode::ProfileInvalid,
                "device.profile.validate",
            ));
        }
        Ok(())
    }
}

/// Contains only the non-secret identity pair from device registration.
///
/// JSON member names preserve Go's default exported-field spelling because
/// this type has no explicit JSON tags in the source contract.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RegistrationResult {
    #[serde(rename = "DeviceID", default, deserialize_with = "string_or_null")]
    pub device_id: String,
    #[serde(rename = "InstallID", default, deserialize_with = "string_or_null")]
    pub install_id: String,
    #[serde(rename = "KlinkEGDI", default, deserialize_with = "string_or_null")]
    pub klink_egdi: String,
}

fn device_descriptor_or_null<'de, D>(
    deserializer: D,
) -> Result<DeviceDescriptor, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(Option::<DeviceDescriptor>::deserialize(deserializer)?.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::DeviceDescriptor;

    fn valid_device() -> DeviceDescriptor {
        DeviceDescriptor {
            brand: "Synthetic".to_owned(),
            model: "Model-X".to_owned(),
            os_version: "17".to_owned(),
            os_api: 35,
            build: "BUILD.123".to_owned(),
            rom_version: String::new(),
            resolution: "2400*1080".to_owned(),
            dpi: 420,
            channel: "demo".to_owned(),
        }
    }

    #[test]
    fn derives_playback_rom_version() {
        assert_eq!(
            valid_device().playback_rom_version(),
            "BUILD.123+release-keys"
        );
    }

    #[test]
    fn rejects_invalid_resolution_and_delimiters() {
        let mut device = valid_device();
        device.resolution = "1080x2400".to_owned();
        assert!(device.validate().is_err());
        let mut device = valid_device();
        device.brand = "Bad;Brand".to_owned();
        assert!(device.validate().is_err());
    }
}
