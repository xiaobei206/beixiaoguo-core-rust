//! Stable error categories and safe error formatting.

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};

use serde::{Deserialize, Serialize};

/// Stable machine-readable error category from the Go Core contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ErrorCode {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "invalid_argument")]
    InvalidArgument,
    #[serde(rename = "transport")]
    Transport,
    #[serde(rename = "redirect_rejected")]
    RedirectRejected,
    #[serde(rename = "timeout")]
    Timeout,
    #[serde(rename = "canceled")]
    Canceled,
    #[serde(rename = "profile_store_unavailable")]
    ProfileStoreUnavailable,
    #[serde(rename = "profile_not_found")]
    ProfileNotFound,
    #[serde(rename = "profile_store")]
    ProfileStore,
    #[serde(rename = "profile_invalid")]
    ProfileInvalid,
    #[serde(rename = "profile_too_large")]
    ProfileTooLarge,
    #[serde(rename = "response_too_large")]
    ResponseTooLarge,
    #[serde(rename = "request_budget_exceeded")]
    RequestBudgetExceeded,
    #[serde(rename = "concurrency_limit")]
    ConcurrencyLimit,
    #[serde(rename = "signer_unavailable")]
    SignerUnavailable,
    #[serde(rename = "signature_invalid")]
    SignatureInvalid,
    #[serde(rename = "protocol_unavailable")]
    ProtocolUnavailable,
    #[serde(rename = "protocol")]
    Protocol,
    #[serde(rename = "device_registration")]
    DeviceRegistration,
    #[serde(rename = "device_activation")]
    DeviceActivation,
    #[serde(rename = "device_rejected")]
    DeviceRejected,
    #[serde(rename = "http_status")]
    HttpStatus,
    #[serde(rename = "content_unavailable")]
    ContentUnavailable,
}

impl ErrorCode {
    /// Complete M1 vocabulary, in the pinned Go declaration order.
    pub const ALL: [Self; 23] = [
        Self::Unknown,
        Self::InvalidArgument,
        Self::Transport,
        Self::RedirectRejected,
        Self::Timeout,
        Self::Canceled,
        Self::ProfileStoreUnavailable,
        Self::ProfileNotFound,
        Self::ProfileStore,
        Self::ProfileInvalid,
        Self::ProfileTooLarge,
        Self::ResponseTooLarge,
        Self::RequestBudgetExceeded,
        Self::ConcurrencyLimit,
        Self::SignerUnavailable,
        Self::SignatureInvalid,
        Self::ProtocolUnavailable,
        Self::Protocol,
        Self::DeviceRegistration,
        Self::DeviceActivation,
        Self::DeviceRejected,
        Self::HttpStatus,
        Self::ContentUnavailable,
    ];

    /// Returns the stable wire identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::InvalidArgument => "invalid_argument",
            Self::Transport => "transport",
            Self::RedirectRejected => "redirect_rejected",
            Self::Timeout => "timeout",
            Self::Canceled => "canceled",
            Self::ProfileStoreUnavailable => "profile_store_unavailable",
            Self::ProfileNotFound => "profile_not_found",
            Self::ProfileStore => "profile_store",
            Self::ProfileInvalid => "profile_invalid",
            Self::ProfileTooLarge => "profile_too_large",
            Self::ResponseTooLarge => "response_too_large",
            Self::RequestBudgetExceeded => "request_budget_exceeded",
            Self::ConcurrencyLimit => "concurrency_limit",
            Self::SignerUnavailable => "signer_unavailable",
            Self::SignatureInvalid => "signature_invalid",
            Self::ProtocolUnavailable => "protocol_unavailable",
            Self::Protocol => "protocol",
            Self::DeviceRegistration => "device_registration",
            Self::DeviceActivation => "device_activation",
            Self::DeviceRejected => "device_rejected",
            Self::HttpStatus => "http_status",
            Self::ContentUnavailable => "content_unavailable",
        }
    }
}

/// A Core error with a safe display string and an optional source chain.
///
/// The wrapped source is available to programmatic error inspection but is
/// deliberately omitted from Display and Debug output to avoid leaking URLs,
/// credentials, signature bodies, or key material.
pub struct CoreError {
    code: ErrorCode,
    op: String,
    source: Option<Box<dyn Error + Send + Sync + 'static>>,
}

impl CoreError {
    /// Creates a source-free Core error.
    pub fn new(code: ErrorCode, op: impl Into<String>) -> Self {
        Self {
            code,
            op: op.into(),
            source: None,
        }
    }

    /// Creates a Core error that preserves a source without displaying it.
    pub fn with_source<E>(code: ErrorCode, op: impl Into<String>, source: E) -> Self
    where
        E: Error + Send + Sync + 'static,
    {
        Self {
            code,
            op: op.into(),
            source: Some(Box::new(source)),
        }
    }

    /// Returns the stable category.
    pub fn code(&self) -> ErrorCode {
        self.code
    }

    /// Returns the operation identifier.
    pub fn op(&self) -> &str {
        &self.op
    }
}

impl Debug for CoreError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CoreError")
            .field("code", &self.code)
            .field("op", &self.op)
            .finish()
    }
}

impl Display for CoreError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        if self.op.is_empty() {
            write!(formatter, "beixiaoguo: {}", self.code.as_str())
        } else {
            write!(formatter, "beixiaoguo: {}: {}", self.op, self.code.as_str())
        }
    }
}

impl Error for CoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn Error + 'static))
    }
}

/// Finds the first Core error in a standard Rust error source chain.
pub fn error_code_of(error: &(dyn Error + 'static)) -> ErrorCode {
    let mut current = Some(error);
    while let Some(candidate) = current {
        if let Some(core_error) = candidate.downcast_ref::<CoreError>() {
            return core_error.code();
        }
        current = candidate.source();
    }
    ErrorCode::Unknown
}

#[cfg(test)]
mod tests {
    use super::{CoreError, ErrorCode, error_code_of};

    #[test]
    fn source_is_preserved_but_never_formatted() {
        let error = CoreError::with_source(
            ErrorCode::Transport,
            "catalog.search",
            std::io::Error::other("https://synthetic.invalid/?token=do-not-log"),
        );
        let display = error.to_string();
        let debug = format!("{error:?}");
        assert_eq!(error_code_of(&error), ErrorCode::Transport);
        assert!(!display.contains("synthetic.invalid"));
        assert!(!debug.contains("do-not-log"));
    }

    #[test]
    fn unknown_is_used_for_non_core_errors() {
        let error = std::io::Error::other("synthetic");
        assert_eq!(error_code_of(&error), ErrorCode::Unknown);
    }
}
