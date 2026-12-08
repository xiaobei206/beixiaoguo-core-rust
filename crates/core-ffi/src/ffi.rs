//! The only unsafe module in core-ffi. Callers must pass valid readable input
//! slices, and may release only strings returned by this ABI with bxg_free_string.

#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::CString;
use std::os::raw::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::slice;

use serde_json::Value;

use crate::host::{BXG_HOST_CALLBACKS_ABI_VERSION, BxgHostCallbacks};
use crate::{
    input_limit, invoke_call, invoke_close, invoke_create, invoke_create_with_host,
    invoke_panic_response, invoke_response,
};

unsafe fn read_input(pointer: *const u8, length: usize, label: &str) -> Result<String, String> {
    if length > input_limit() {
        return Err(format!(
            "{label} exceeds the {limit}-byte limit.",
            limit = input_limit()
        ));
    }
    if length == 0 {
        return Ok(String::new());
    }
    if pointer.is_null() {
        return Err(format!("{label} pointer is null for a non-empty input."));
    }
    let bytes = unsafe { slice::from_raw_parts(pointer, length) };
    let text = std::str::from_utf8(bytes).map_err(|_| format!("{label} is not valid UTF-8."))?;
    Ok(text.to_owned())
}

fn into_c_string(text: String) -> *mut c_char {
    match CString::new(text) {
        Ok(value) => value.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

fn guarded<F>(operation: F) -> *mut c_char
where
    F: FnOnce() -> Result<Value, crate::ApiError>,
{
    match catch_unwind(AssertUnwindSafe(|| {
        into_c_string(invoke_response(operation()))
    })) {
        Ok(response) => response,
        Err(_) => into_c_string(invoke_panic_response()),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bxg_abi_version() -> u32 {
    crate::abi_version()
}

/// # Safety
/// Each non-empty pointer must refer to a readable UTF-8 byte slice of the
/// given length for the duration of this call. Empty inputs may use null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bxg_client_create_json(
    device_json: *const u8,
    device_json_len: usize,
    profile_json: *const u8,
    profile_json_len: usize,
) -> *mut c_char {
    guarded(|| {
        let device = unsafe { read_input(device_json, device_json_len, "deviceJSON") }
            .map_err(|message| crate::ApiError::new("invalid_argument", &message))?;
        let profile = unsafe { read_input(profile_json, profile_json_len, "profileJSON") }
            .map_err(|message| crate::ApiError::new("invalid_argument", &message))?;
        invoke_create(&device, &profile)
    })
}

/// # Safety
/// Device/profile inputs follow the same contract as `bxg_client_create_json`.
/// `callbacks` must point to an initialized, correctly aligned `BxgHostCallbacks`
/// value readable for this call. Its opaque context must remain alive and thread-safe
/// until the client's close callback returns.
fn close_unaccepted_host_context(callbacks: &BxgHostCallbacks) {
    if callbacks.abi_version == BXG_HOST_CALLBACKS_ABI_VERSION
        && callbacks.struct_size >= std::mem::size_of::<BxgHostCallbacks>()
        && callbacks.exchange.is_some()
        && callbacks.sign.is_some()
    {
        if let Some(close) = callbacks.close {
            unsafe { close(callbacks.context) };
        }
    }
}

/// Creates a client with platform-owned HTTP, signing, and registration callbacks.
///
/// # Safety
/// `callbacks` must point to a readable, fully initialized callback table,
/// and each non-null input pointer must be readable for its corresponding length.
/// If the callback table has the supported ABI version/size and required `exchange`
/// and `sign` functions, its context ownership transfers to Core for this create
/// attempt. Core invokes `close` exactly once on rejected input or after client
/// shutdown. A structurally invalid callback table remains caller-owned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bxg_client_create_json_with_host(
    device_json: *const u8,
    device_json_len: usize,
    profile_json: *const u8,
    profile_json_len: usize,
    callbacks: *const BxgHostCallbacks,
) -> *mut c_char {
    guarded(|| {
        if callbacks.is_null() {
            return Err(crate::ApiError::new(
                "invalid_argument",
                "Host callbacks pointer must not be null.",
            ));
        }
        // SAFETY: the caller guarantees that callbacks points to an initialized value.
        let callbacks = unsafe { std::ptr::read(callbacks) };
        let device = match unsafe { read_input(device_json, device_json_len, "deviceJSON") } {
            Ok(value) => value,
            Err(message) => {
                close_unaccepted_host_context(&callbacks);
                return Err(crate::ApiError::new("invalid_argument", &message));
            }
        };
        let profile = match unsafe { read_input(profile_json, profile_json_len, "profileJSON") } {
            Ok(value) => value,
            Err(message) => {
                close_unaccepted_host_context(&callbacks);
                return Err(crate::ApiError::new("invalid_argument", &message));
            }
        };
        invoke_create_with_host(&device, &profile, callbacks)
    })
}

/// # Safety
/// Operation and arguments must be readable UTF-8 byte slices for the supplied
/// lengths. Empty inputs may use null. The client handle must be the integer
/// returned in a successful create response.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bxg_client_call_json(
    handle: u64,
    operation: *const u8,
    operation_len: usize,
    arguments_json: *const u8,
    arguments_json_len: usize,
) -> *mut c_char {
    guarded(|| {
        let operation = unsafe { read_input(operation, operation_len, "operation") }
            .map_err(|message| crate::ApiError::new("invalid_argument", &message))?;
        let arguments = unsafe { read_input(arguments_json, arguments_json_len, "argumentsJSON") }
            .map_err(|message| crate::ApiError::new("invalid_argument", &message))?;
        invoke_call(handle, &operation, &arguments)
    })
}

/// # Safety
/// The handle must be a value previously returned by a successful create call.
/// A successful or timed-out close consumes the handle and it must not be reused.
#[unsafe(no_mangle)]
pub extern "C" fn bxg_client_close(handle: u64, grace_ms: u32) -> *mut c_char {
    guarded(|| invoke_close(handle, grace_ms))
}

/// # Safety
/// The pointer must be null or a string previously returned by this library's
/// create/call/close functions, and it may be released only once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bxg_free_string(value: *mut c_char) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !value.is_null() {
            unsafe {
                drop(CString::from_raw(value));
            }
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::{
        bxg_client_call_json, bxg_client_close, bxg_client_create_json, bxg_free_string, guarded,
    };
    use serde_json::Value;
    use std::ffi::CStr;

    #[test]
    fn c_abi_create_call_close_and_allocator_contract() -> Result<(), Box<dyn std::error::Error>> {
        let device = br#"{"brand":"Synthetic","model":"Model-X","os_version":"17","os_api":35,"build":"BUILD.123","resolution":"2400*1080","dpi":420,"channel":"demo"}"#;
        let created =
            unsafe { bxg_client_create_json(device.as_ptr(), device.len(), std::ptr::null(), 0) };
        assert!(!created.is_null());
        let created_text = unsafe { CStr::from_ptr(created) }.to_str()?;
        let created_json: Value = serde_json::from_str(created_text)?;
        assert_eq!(created_json["ok"].as_bool(), Some(true));
        let handle = created_json["result"]["handle"]
            .as_u64()
            .ok_or("created handle is missing")?;
        unsafe { bxg_free_string(created) };

        let operation = b"ProfileJSON";
        let arguments = b"{}";
        let profile_response = unsafe {
            bxg_client_call_json(
                handle,
                operation.as_ptr(),
                operation.len(),
                arguments.as_ptr(),
                arguments.len(),
            )
        };
        assert!(!profile_response.is_null());
        let profile_text = unsafe { CStr::from_ptr(profile_response) }.to_str()?;
        let profile_envelope: Value = serde_json::from_str(profile_text)?;
        assert_eq!(profile_envelope["ok"].as_bool(), Some(true));
        let profile_json = profile_envelope["result"]
            .as_str()
            .ok_or("profile result is not a string")?;
        let profile: Value = serde_json::from_str(profile_json)?;
        assert_eq!(profile["schema_version"].as_u64(), Some(1));
        unsafe { bxg_free_string(profile_response) };

        let closed = bxg_client_close(handle, 100);
        assert!(!closed.is_null());
        let closed_text = unsafe { CStr::from_ptr(closed) }.to_str()?;
        let closed_json: Value = serde_json::from_str(closed_text)?;
        assert_eq!(closed_json["ok"].as_bool(), Some(true));
        unsafe { bxg_free_string(closed) };
        Ok(())
    }

    #[test]
    fn guarded_abi_panic_returns_owned_error_envelope()
    -> Result<(), Box<dyn std::error::Error>> {
        let response = guarded(|| -> Result<Value, crate::ApiError> {
            panic!("synthetic M7 panic-boundary regression");
        });
        assert!(!response.is_null());
        let text = unsafe { CStr::from_ptr(response) }.to_str()?.to_owned();
        unsafe { bxg_free_string(response) };
        let envelope: Value = serde_json::from_str(&text)?;
        assert_eq!(envelope["ok"].as_bool(), Some(false));
        assert_eq!(envelope["error"]["code"].as_str(), Some("panic"));
        Ok(())
    }

    #[test]
    fn c_abi_contains_invalid_utf8_instead_of_unwinding() -> Result<(), Box<dyn std::error::Error>>
    {
        let invalid = [0xff_u8];
        let response =
            unsafe { bxg_client_create_json(invalid.as_ptr(), invalid.len(), std::ptr::null(), 0) };
        assert!(!response.is_null());
        let text = unsafe { CStr::from_ptr(response) }.to_str()?;
        let envelope: Value = serde_json::from_str(text)?;
        assert_eq!(envelope["ok"].as_bool(), Some(false));
        assert_eq!(envelope["error"]["code"].as_str(), Some("invalid_argument"));
        unsafe { bxg_free_string(response) };
        Ok(())
    }
}
