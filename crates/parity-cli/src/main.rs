//! Fixture-driven M1-M4 compatibility verification.

use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use core_model::{
    CatalogItem, CatalogPage, CatalogSearchOptions, CoreConfig, DeviceDescriptor, DeviceProfile,
    ErrorCode, RegistrationResult,
};
use core_playback::{PlaybackOptions, build_playback, parse_v103_playback_response};
use core_protocol::verify::{verify_m2, verify_m3};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

fn read_fixture<T: DeserializeOwned>(directory: &Path, name: &str) -> Result<T, Box<dyn Error>> {
    let path = directory.join(name);
    let contents = fs::read_to_string(&path)?;
    let parsed = serde_json::from_str(&contents)?;
    Ok(parsed)
}

fn check_round_trip<T>(
    directory: &Path,
    input_name: &str,
    expected_name: &str,
) -> Result<T, Box<dyn Error>>
where
    T: DeserializeOwned + Serialize,
{
    let input: T = read_fixture(directory, input_name)?;
    let actual = serde_json::to_value(&input)?;
    let expected: Value = read_fixture(directory, expected_name)?;
    if actual != expected {
        return Err(io::Error::other(format!(
            "fixture {input_name} did not round-trip to {expected_name}"
        ))
        .into());
    }
    Ok(input)
}

/// Reads checked-in fixtures and verifies public M1 serialization contracts.
pub fn verify_m1(directory: &Path) -> Result<(), Box<dyn Error>> {
    let profile: DeviceProfile = check_round_trip(
        directory,
        "device_profile.json",
        "device_profile_expected.json",
    )?;
    profile
        .validate()
        .map_err(|error| io::Error::other(error.to_string()))?;

    let null_profile: DeviceProfile = check_round_trip(
        directory,
        "device_profile_nulls.json",
        "device_profile_nulls_expected.json",
    )?;
    null_profile
        .validate()
        .map_err(|error| io::Error::other(error.to_string()))?;

    let descriptor: DeviceDescriptor = check_round_trip(
        directory,
        "device_descriptor.json",
        "device_descriptor_expected.json",
    )?;
    descriptor
        .validate()
        .map_err(|error| io::Error::other(error.to_string()))?;
    if descriptor.playback_rom_version() != "BUILD.123+release-keys" {
        return Err(io::Error::other("ROM compatibility derivation mismatch").into());
    }

    let _: CatalogItem = check_round_trip(
        directory,
        "catalog_item_empty_optionals.json",
        "catalog_item_empty_optionals_expected.json",
    )?;
    let _: CatalogPage = check_round_trip(
        directory,
        "catalog_page_empty.json",
        "catalog_page_empty_expected.json",
    )?;
    let _: CatalogPage = check_round_trip(
        directory,
        "catalog_page_time_fractions.json",
        "catalog_page_time_fractions_expected.json",
    )?;
    let _: CatalogPage = check_round_trip(
        directory,
        "catalog_page_null.json",
        "catalog_page_null_expected.json",
    )?;
    let _: CatalogPage = check_round_trip(
        directory,
        "catalog_page_missing_items.json",
        "catalog_page_missing_items_expected.json",
    )?;
    let _: CatalogSearchOptions = check_round_trip(
        directory,
        "catalog_search_options.json",
        "catalog_search_options_expected.json",
    )?;
    let _: RegistrationResult = check_round_trip(
        directory,
        "registration_result.json",
        "registration_result_expected.json",
    )?;

    let error_codes: Vec<ErrorCode> = read_fixture(directory, "error_codes.json")?;
    if error_codes.iter().map(ErrorCode::as_str).ne(ErrorCode::ALL) {
        return Err(io::Error::other("stable error-code vocabulary mismatch").into());
    }

    let expected_config: Value = read_fixture(directory, "default_config_expected.json")?;
    let resolved_config = CoreConfig::default()
        .resolve()
        .map_err(|error| io::Error::other(error.to_string()))?;
    if serde_json::to_value(resolved_config)? != expected_config {
        return Err(io::Error::other("zero-value resource defaults mismatch").into());
    }

    let invalid_config = CoreConfig {
        request_timeout_ms: -1,
        ..CoreConfig::default()
    };
    if invalid_config.resolve().is_ok() {
        return Err(io::Error::other("negative resource limit was accepted").into());
    }

    println!(
        "M1 verification passed: JSON fixtures, zero/null/omitempty, defaults and error codes."
    );
    Ok(())
}

/// Verifies Dynamic/DASH parsing, protected-stream association and secret boundaries.
pub fn verify_m4(directory: &Path) -> Result<(), Box<dyn Error>> {
    let body = fs::read(directory.join("dynamic_dash_response.json"))?;
    let expected: Value = read_fixture(directory, "dynamic_dash_expected.json")?;
    let candidate = parse_v103_playback_response(&body, "episode-m4-001")
        .map_err(|error| io::Error::other(error.to_string()))?;
    if serde_json::to_value(&candidate)? != expected {
        return Err(io::Error::other("Dynamic/DASH candidate differs from golden fixture").into());
    }
    if candidate.streams.len() != 1 || !candidate.streams[0].protected || !candidate.streams[0].dash
    {
        return Err(io::Error::other(
            "Dynamic/DASH fixture did not retain its protected representation",
        )
        .into());
    }
    let playback = build_playback(candidate, "episode-m4-001", 1_800_000_000)
        .map_err(|error| io::Error::other(error.to_string()))?;
    let selection = playback
        .select(&PlaybackOptions::default())
        .map_err(|error| io::Error::other(error.to_string()))?;
    let derived = selection
        .derive_content_key()
        .map_err(|error| io::Error::other(error.to_string()))?;
    let expected_key: Value = read_fixture(directory, "spade_expected.json")?;
    if serde_json::json!({"hex": derived.hex(), "version": derived.version()}) != expected_key {
        return Err(io::Error::other("synthetic Spade key derivation mismatch").into());
    }
    let serialized = serde_json::to_string(&playback)?;
    let debug = format!("{playback:?}");
    if serialized.contains("mb0T+lqz")
        || debug.contains("mb0T+lqz")
        || serialized.contains("0123456789abcdef")
        || debug.contains("0123456789abcdef")
    {
        return Err(io::Error::other(
            "DRM material escaped a serialization or diagnostic boundary",
        )
        .into());
    }

    println!("M4 verification passed: Dynamic/DASH, per-stream Spade key and redaction fixture.");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let m1_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/m1");
    let m2_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/m2");
    let m3_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/m3");
    let m4_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/m4");

    match arguments.as_slice() {
        [command] if command == "verify-m1" => verify_m1(&m1_directory),
        [command, directory] if command == "verify-m1" => verify_m1(Path::new(directory)),
        [command] if command == "verify-m2" => verify_m2(&m2_directory),
        [command, directory] if command == "verify-m2" => verify_m2(Path::new(directory)),
        [command] if command == "verify-m3" => verify_m3(&m3_directory),
        [command, directory] if command == "verify-m3" => verify_m3(Path::new(directory)),
        [command] if command == "verify-m4" => verify_m4(&m4_directory),
        [command, directory] if command == "verify-m4" => verify_m4(Path::new(directory)),
        _ => Err(io::Error::other(
            "usage: parity-cli verify-m1|verify-m2|verify-m3|verify-m4 [fixture-directory]",
        )
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::{verify_m1, verify_m4};
    use std::path::PathBuf;

    #[test]
    fn verifies_checked_in_m1_golden_fixtures() {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/m1");
        let result = verify_m1(&directory);
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn verifies_checked_in_m4_dynamic_dash_and_drm_fixtures() {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/m4");
        let result = verify_m4(&directory);
        assert!(result.is_ok(), "{result:?}");
    }
}
