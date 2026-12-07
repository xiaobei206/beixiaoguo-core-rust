//! Fixture-backed checks for the public ABI and update manifest contract.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use crate::{abi_version, public_mobile_operations};

pub fn verify_m7(directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let contract_path = directory.join("abi_contract.json");
    let contract_text = fs::read_to_string(&contract_path)?;
    let contract: Value = serde_json::from_str(&contract_text)?;
    if contract["abi_version"].as_u64() != Some(u64::from(abi_version()))
        || contract["max_input_bytes"].as_u64() != Some(65_536)
        || contract["profile_max_bytes"].as_u64() != Some(65_536)
        || contract["timeout_min_ms"].as_u64() != Some(1_000)
        || contract["timeout_max_ms"].as_u64() != Some(300_000)
    {
        return Err(io::Error::other("M7 ABI limits differ from the checked-in contract").into());
    }
    let expected = contract["public_methods"]
        .as_array()
        .ok_or_else(|| io::Error::other("M7 public_methods fixture is missing"))?
        .iter()
        .map(|item| {
            item.as_str()
                .ok_or_else(|| io::Error::other("M7 method name is not a string"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if expected.as_slice() != public_mobile_operations() {
        return Err(io::Error::other("M7 public mobile method inventory mismatch").into());
    }

    let manifest_path = directory.join("version_manifest.json");
    let manifest_text = fs::read_to_string(&manifest_path)?;
    let manifest: Value = serde_json::from_str(&manifest_text)?;
    let manifest_source = manifest_text.as_str();
    let validated =
        crate::validate_manifest_for_verifier(manifest_source).map_err(io::Error::other)?;
    if manifest["schema_version"].as_u64() != Some(1)
        || manifest["core_version"].as_str() != Some("0.1.0")
        || validated["valid"].as_bool() != Some(true)
    {
        return Err(io::Error::other("M7 update manifest fixture failed validation").into());
    }
    let assets = manifest["assets"]
        .as_array()
        .ok_or_else(|| io::Error::other("M7 assets fixture is missing"))?;
    if !assets
        .iter()
        .any(|asset| asset["platform"].as_str() == Some("android"))
        || !assets
            .iter()
            .any(|asset| asset["platform"].as_str() == Some("ios"))
    {
        return Err(io::Error::other("M7 update manifest must cover Android and iOS").into());
    }

    println!(
        "M7 verification passed: ABI contract, mobile API inventory and synthetic update-manifest validation."
    );
    Ok(())
}
