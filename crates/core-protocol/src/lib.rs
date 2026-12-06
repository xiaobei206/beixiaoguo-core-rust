//! Platform-neutral M2 protocol contracts.
//! Formatting is checked by the repository's pinned stable Rust CI toolchain.
//!
//! Cryptographic wire encoders and concrete socket adapters are injected at
//! explicit boundaries. This crate never stores account credentials or
//! implements hidden network access.

#![forbid(unsafe_code)]

pub mod device;
pub mod signing;
pub mod transport;
pub mod verify;

pub use device::{DeviceProtocol, ProfileStore, RegistrationResult, V103DeviceProtocol};
pub use signing::{Signature, SignatureBackend, SigningFamily, SigningInput, V103Signer};
pub use transport::{
    CancellationToken, HttpClient, HttpRequest, HttpResponse, RedirectPolicy, RequestBudget,
    RoundTripper, TransportLimits,
};
