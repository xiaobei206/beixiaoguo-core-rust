//! Anonymous device registration parsing and transactional persistence.

use core_model::{CoreError, DeviceProfile, ErrorCode};
use serde_json::Value;

use crate::transport::{HttpRequest, HttpResponse};

pub trait ProfileStore: Send + Sync {
    /// Load returns None when no profile has been stored.
    fn load(&self) -> Result<Option<DeviceProfile>, CoreError>;
    /// Save must be atomic: callers observe either the old or complete new profile.
    fn save(&self, profile: &DeviceProfile) -> Result<(), CoreError>;
    fn delete(&self) -> Result<(), CoreError>;
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RegistrationResult {
    pub device_id: String,
    pub install_id: String,
    pub klink_egdi: String,
}

/// Adapter contract for endpoint wire formats. The registration body encoder
/// is injected because it is a cryptographic format boundary; no key material
/// or implementation is copied into this crate.
pub trait DeviceProtocol: Send + Sync {
    fn build_registration_request(&self, profile: &DeviceProfile)
    -> Result<HttpRequest, CoreError>;
    fn build_activation_request(&self, profile: &DeviceProfile) -> Result<HttpRequest, CoreError>;
    fn parse_registration_response(
        &self,
        response: &HttpResponse,
    ) -> Result<RegistrationResult, CoreError>;
}

pub trait RegistrationEnvelopeEncoder: Send + Sync {
    fn encode_registration(&self, profile: &DeviceProfile) -> Result<Vec<u8>, CoreError>;
}

pub struct V103DeviceProtocol<E: RegistrationEnvelopeEncoder> {
    encoder: E,
    pub register_origin: String,
    pub activation_origin: String,
}

impl<E: RegistrationEnvelopeEncoder> V103DeviceProtocol<E> {
    pub fn new(
        encoder: E,
        register_origin: impl Into<String>,
        activation_origin: impl Into<String>,
    ) -> Self {
        Self {
            encoder,
            register_origin: register_origin.into(),
            activation_origin: activation_origin.into(),
        }
    }
}

impl<E: RegistrationEnvelopeEncoder> DeviceProtocol for V103DeviceProtocol<E> {
    fn build_registration_request(
        &self,
        profile: &DeviceProfile,
    ) -> Result<HttpRequest, CoreError> {
        profile.validate()?;
        if !profile.device_id.is_empty() || !profile.install_id.is_empty() {
            return Err(CoreError::new(
                ErrorCode::DeviceRegistration,
                "device.register",
            ));
        }
        let body = self.encoder.encode_registration(profile)?;
        Ok(HttpRequest {
            method: "POST".to_owned(),
            url: format!(
                "{}/service/2/device_register/?req_id={}&tt_data=a",
                self.register_origin.trim_end_matches('/'),
                profile.request_id
            ),
            headers: vec![
                ("accept".to_owned(), "application/json".to_owned()),
                (
                    "content-type".to_owned(),
                    "application/octet-stream;tt-data=a".to_owned(),
                ),
                ("log-encode-type".to_owned(), "gzip".to_owned()),
            ],
            body: Some(body),
            signed: false,
        })
    }

    fn build_activation_request(&self, profile: &DeviceProfile) -> Result<HttpRequest, CoreError> {
        profile.validate()?;
        if profile.device_id.is_empty() || profile.install_id.is_empty() {
            return Err(CoreError::new(
                ErrorCode::DeviceActivation,
                "device.activate",
            ));
        }
        let url = format!(
            "{}/service/2/app_alert_check/?aid=8662&app_name=novelread&device_id={}&iid={}&version_code=73932&version_name=7.3.9.32",
            self.activation_origin.trim_end_matches('/'),
            profile.device_id,
            profile.install_id
        );
        Ok(HttpRequest {
            method: "GET".to_owned(),
            url,
            headers: vec![("accept".to_owned(), "application/json".to_owned())],
            body: None,
            signed: false,
        })
    }

    fn parse_registration_response(
        &self,
        response: &HttpResponse,
    ) -> Result<RegistrationResult, CoreError> {
        parse_registration_response(response.status, &response.body)
    }
}

pub fn parse_registration_response(
    status: u16,
    body: &[u8],
) -> Result<RegistrationResult, CoreError> {
    if !(200..300).contains(&status) {
        return Err(CoreError::new(
            ErrorCode::HttpStatus,
            "device.registration_response",
        ));
    }
    let value: Value = serde_json::from_slice(body)
        .map_err(|_| CoreError::new(ErrorCode::DeviceRegistration, "device.registration_decode"))?;
    if let Some(code) = wire_string(value.get("code")) {
        if code != "0" {
            return Err(CoreError::new(
                ErrorCode::DeviceRegistration,
                "device.registration_code",
            ));
        }
    }
    let device_id = wire_string(value.get("device_id_str")).unwrap_or_default();
    let install_id = wire_string(value.get("install_id_str")).unwrap_or_default();
    if !numeric_id(&device_id) || !numeric_id(&install_id) {
        return Err(CoreError::new(
            ErrorCode::DeviceRegistration,
            "device.registration_identity",
        ));
    }
    let klink_egdi = wire_string(value.get("klink_egdi"))
        .or_else(|| wire_string(value.get("egdi")))
        .unwrap_or_default();
    if klink_egdi.len() > 4096
        || klink_egdi.chars().any(char::is_control)
        || klink_egdi.contains(';')
    {
        return Err(CoreError::new(
            ErrorCode::DeviceRegistration,
            "device.registration_guest_state",
        ));
    }
    Ok(RegistrationResult {
        device_id,
        install_id,
        klink_egdi,
    })
}

pub fn is_v103_device_rejection(status: u16, body: &[u8]) -> bool {
    if !(200..300).contains(&status) {
        return false;
    }
    let Ok(value) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    if wire_string(value.get("code")).is_some_and(|code| code != "0") {
        return false;
    }
    let status = value
        .get("BaseResp")
        .and_then(|v| v.get("StatusCode"))
        .and_then(|v| wire_string(Some(v)));
    matches!(status.as_deref(), Some("263175" | "263176"))
}

pub fn replace_profile_transactionally<S, F>(
    store: &S,
    candidate: &DeviceProfile,
    register: F,
) -> Result<DeviceProfile, CoreError>
where
    S: ProfileStore,
    F: FnOnce(&DeviceProfile) -> Result<RegistrationResult, CoreError>,
{
    candidate.validate()?;
    let registered = register(candidate)?;
    let mut replacement = candidate.clone();
    replacement.device_id = registered.device_id;
    replacement.install_id = registered.install_id;
    replacement.klink_egdi = registered.klink_egdi;
    replacement.validate()?;
    store.save(&replacement)?;
    Ok(replacement)
}

fn numeric_id(value: &str) -> bool {
    !value.is_empty() && value != "0" && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn wire_string(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_accepts_string_and_numeric_identity_fields() {
        let result = parse_registration_response(200, br#"{"device_id_str":7100000000000011,"install_id_str":"7200000000000022","egdi":"synthetic"}"#);
        assert!(result.is_ok());
        if let Ok(result) = result {
            assert_eq!(result.device_id, "7100000000000011");
            assert_eq!(result.install_id, "7200000000000022");
            assert_eq!(result.klink_egdi, "synthetic");
        }
    }

    #[test]
    fn device_rejection_requires_success_envelope_and_known_status() {
        assert!(is_v103_device_rejection(
            200,
            br#"{"code":0,"BaseResp":{"StatusCode":263175}}"#
        ));
        assert!(is_v103_device_rejection(
            200,
            br#"{"code":"0","BaseResp":{"StatusCode":"263176"}}"#
        ));
        assert!(!is_v103_device_rejection(
            200,
            br#"{"code":10001,"BaseResp":{"StatusCode":263175}}"#
        ));
        assert!(!is_v103_device_rejection(
            503,
            br#"{"code":0,"BaseResp":{"StatusCode":263175}}"#
        ));
    }

    #[test]
    fn rejects_invalid_registration_pair() {
        assert!(
            parse_registration_response(
                200,
                br#"{"device_id_str":"0","install_id_str":"7200000000000022"}"#
            )
            .is_err()
        );
    }
}
