//! Offline fixture verifier for M2 protocol contracts.

use std::error::Error;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::device::{is_v103_device_rejection, parse_registration_response};
use crate::signing::{classify_signing_family, SigningFamily, validate_timestamp_query};
use crate::transport::TransportLimits;

/// Verifies synthetic/de-identified M2 fixtures. No fixture contains live IDs,
/// device tokens, cookies, signature outputs, or cryptographic key material.
pub fn verify_m2(directory: &Path) -> Result<(), Box<dyn Error>> {
    let defaults: Value = serde_json::from_str(&fs::read_to_string(
        directory.join("transport_defaults.json"),
    )?)?;
    let limits = TransportLimits::default();
    if defaults["request_timeout_ms"].as_u64() != Some(limits.request_timeout_ms)
        || defaults["max_response_body_bytes"].as_u64()
            != Some(limits.max_response_body_bytes as u64)
        || defaults["max_request_body_bytes"].as_u64() != Some(limits.max_request_body_bytes as u64)
        || defaults["max_concurrent_requests"].as_u64()
            != Some(limits.max_concurrent_requests as u64)
        || defaults["request_budget"].as_u64() != Some(8)
        || defaults["max_redirects"].as_u64() != Some(limits.max_redirects as u64)
    {
        return Err("M2 transport defaults differ from the Go Core contract".into());
    }

    let registrations: Value = serde_json::from_str(&fs::read_to_string(
        directory.join("registration_responses.json"),
    )?)?;
    let rows = registrations
        .as_array()
        .ok_or("registration fixture must be an array")?;
    if rows.is_empty() {
        return Err("registration fixture must not be empty".into());
    }
    for row in rows {
        let status = row["status"]
            .as_u64()
            .ok_or("registration status missing")? as u16;
        let body = row["body"].as_str().ok_or("registration body missing")?;
        parse_registration_response(status, body.as_bytes())?;
    }

    let rejections: Value = serde_json::from_str(&fs::read_to_string(
        directory.join("device_rejections.json"),
    )?)?;
    for row in rejections
        .as_array()
        .ok_or("device rejection fixture must be an array")?
    {
        let status = row["status"].as_u64().ok_or("rejection status missing")? as u16;
        let body = row["body"].as_str().ok_or("rejection body missing")?;
        let actual = is_v103_device_rejection(status, body.as_bytes());
        if actual
            != row["rejected"]
                .as_bool()
                .ok_or("rejection expectation missing")?
        {
            return Err("typed device-rejection fixture mismatch".into());
        }
    }

    let signing: Value =
        serde_json::from_str(&fs::read_to_string(directory.join("signing_vectors.json"))?)?;
    for row in signing
        .as_array()
        .ok_or("signing fixture must be an array")?
    {
        let family = match row["family"].as_str().ok_or("signing family missing")? {
            "legacy" => SigningFamily::Legacy,
            "mobile_sign_v3" => SigningFamily::MobileSignV3,
            "playback_v5" => SigningFamily::PlaybackV5,
            _ => return Err("unknown synthetic signing family".into()),
        };
        let url = row["url"].as_str().ok_or("signing URL missing")?;
        let expected = row["valid"]
            .as_bool()
            .ok_or("signing expectation missing")?;
        if validate_timestamp_query(family, url).is_ok() != expected {
            return Err("synthetic signing timestamp vector mismatch".into());
        }
        if let Some(method) = row["method"].as_str() {
            let expected_route = row["route_family"].as_str();
            let actual_route = classify_signing_family(method, url).map(|actual| match actual {
                SigningFamily::Legacy => "legacy",
                SigningFamily::MobileSignV3 => "mobile_sign_v3",
                SigningFamily::PlaybackV5 => "playback_v5",
            });
            if actual_route != expected_route {
                return Err("synthetic signing route-family vector mismatch".into());
            }
        }
    }

    println!(
        "M2 verification passed: transport defaults, registration parsing, typed device rejection and synthetic signing query vectors."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::verify_m2;
    use std::path::PathBuf;

    #[test]
    fn verifies_checked_in_m2_fixtures() {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/m2");
        let result = verify_m2(&directory);
        assert!(result.is_ok(), "M2 fixture verification failed");
    }
}
