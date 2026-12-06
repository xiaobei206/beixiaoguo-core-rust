//! Endpoint-scoped signing contracts; algorithms remain injected backends.

use core_model::{CoreError, DeviceProfile, ErrorCode};

use crate::transport::{
    CancellationToken, HttpClient, HttpRequest, HttpResponse, RedirectPolicy, RequestBudget,
    RoundTripper,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SigningFamily {
    Legacy,
    MobileSignV3,
    PlaybackV5,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SigningInput {
    pub method: String,
    pub url: String,
    /// Preserves nil vs empty, matching Go []byte request bodies.
    pub body: Option<Vec<u8>>,
    pub profile: DeviceProfile,
    pub family: SigningFamily,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Signature {
    pub url: String,
    pub headers: Vec<(String, String)>,
}

pub trait SignatureBackend: Send + Sync {
    fn sign(
        &self,
        input: &SigningInput,
        cancel: &CancellationToken,
    ) -> Result<Signature, CoreError>;
}

pub struct V103Signer<B: SignatureBackend> {
    backend: B,
}

impl<B: SignatureBackend> V103Signer<B> {
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    pub fn family_for(method: &str, path: &str) -> Option<SigningFamily> {
        match (method, path) {
            ("GET", "/reading/bookapi/search/tab/v")
            | ("GET", "/reading/bookapi/search/suggest/v")
            | ("GET", "/reading/bookapi/search/cue/v")
            | ("GET", "/reading/bookapi/rank/cell/v") => Some(SigningFamily::Legacy),
            ("GET", "/reading/bookapi/search/suggest/v3") => Some(SigningFamily::MobileSignV3),
            ("POST", "/novel/player/video_detail/v1/")
            | ("POST", "/novel/player/multi_video_detail/player/v1")
            | ("POST", "/novel/player/video_model/v1/")
            | ("POST", "/novel/player/multi_video_model/v1/")
            | ("POST", "/novel/player/multi_video_model/player/v1/") => {
                Some(SigningFamily::PlaybackV5)
            }
            _ => None,
        }
    }

    pub fn sign(
        &self,
        input: &SigningInput,
        cancel: &CancellationToken,
    ) -> Result<Signature, CoreError> {
        if cancel.is_cancelled() {
            return Err(CoreError::new(ErrorCode::Canceled, "signer.sign"));
        }
        validate_timestamp_query(input.family, &input.url)?;
        self.backend.sign(input, cancel)
    }
}

/// Legacy and SignV3 requests end in ts then _rticket; PlaybackV5 has one
/// positive _rticket and forbids ts. Query parameter order is not rewritten.
pub fn validate_timestamp_query(family: SigningFamily, url: &str) -> Result<(), CoreError> {
    let query = url.split_once('?').map(|(_, query)| query).unwrap_or("");
    let pairs: Vec<(&str, &str)> = query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .collect();
    let invalid = || CoreError::new(ErrorCode::SignatureInvalid, "signer.timestamp");
    match family {
        SigningFamily::Legacy | SigningFamily::MobileSignV3 => {
            if pairs.len() < 2
                || pairs[pairs.len() - 2].0 != "ts"
                || pairs[pairs.len() - 1].0 != "_rticket"
            {
                return Err(invalid());
            }
            let ts = pairs[pairs.len() - 2]
                .1
                .parse::<u64>()
                .ok()
                .filter(|n| *n > 0);
            let ticket = pairs[pairs.len() - 1]
                .1
                .parse::<u64>()
                .ok()
                .filter(|n| *n > 0);
            if ts.is_none() || ticket.is_none() || ticket.unwrap_or(0) / 1000 != ts.unwrap_or(1) {
                return Err(invalid());
            }
        }
        SigningFamily::PlaybackV5 => {
            let mut tickets = pairs.iter().filter(|(key, _)| *key == "_rticket");
            let ticket = tickets
                .next()
                .and_then(|(_, value)| value.parse::<u64>().ok());
            if ticket.is_none()
                || ticket == Some(0)
                || tickets.next().is_some()
                || pairs.iter().any(|(key, _)| *key == "ts")
            {
                return Err(invalid());
            }
        }
    }
    Ok(())
}

pub fn execute_signed<T: RoundTripper, B: SignatureBackend>(
    client: &HttpClient<T>,
    signer: &V103Signer<B>,
    input: &SigningInput,
    cancel: &CancellationToken,
    budget: &RequestBudget,
) -> Result<HttpResponse, CoreError> {
    let signature = signer.sign(input, cancel)?;
    if !same_target(&input.url, &signature.url) {
        return Err(CoreError::new(ErrorCode::SignatureInvalid, "signer.target"));
    }
    for (name, value) in &signature.headers {
        let key = name.to_ascii_lowercase();
        if value.trim().is_empty()
            || key.contains(['\r', '\n'])
            || matches!(
                key.as_str(),
                "authorization"
                    | "proxy-authorization"
                    | "cookie"
                    | "set-cookie"
                    | "host"
                    | "content-length"
                    | "transfer-encoding"
                    | "connection"
            )
        {
            return Err(CoreError::new(ErrorCode::SignatureInvalid, "signer.header"));
        }
    }
    let request = HttpRequest {
        method: input.method.clone(),
        url: signature.url,
        headers: signature.headers,
        body: input.body.clone(),
        signed: true,
    };
    client.execute(&request, cancel, budget, RedirectPolicy::Deny)
}

fn same_target(original: &str, signed: &str) -> bool {
    fn target(value: &str) -> Option<(String, String)> {
        let (scheme, rest) = value.split_once("://")?;
        let (authority, path_query) = rest.split_once('/').unwrap_or((rest, ""));
        let path = path_query.split('?').next().unwrap_or("");
        Some((
            format!(
                "{}://{}",
                scheme.to_ascii_lowercase(),
                authority.to_ascii_lowercase()
            ),
            format!("/{}", path),
        ))
    }
    target(original).is_some() && target(original) == target(signed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_minimal_legacy_timestamp_pair() {
        assert!(
            validate_timestamp_query(
                SigningFamily::Legacy,
                "https://api.example.invalid/a?ts=1796292672&_rticket=1796292672345"
            )
            .is_ok()
        );
    }

    #[test]
    fn rejects_inconsistent_duplicate_and_playback_ts() {
        assert!(
            validate_timestamp_query(
                SigningFamily::Legacy,
                "https://api.example.invalid/a?ts=1&_rticket=2000"
            )
            .is_err()
        );
        assert!(
            validate_timestamp_query(
                SigningFamily::PlaybackV5,
                "https://api.example.invalid/a?ts=2&_rticket=2000"
            )
            .is_err()
        );
        assert!(
            validate_timestamp_query(
                SigningFamily::PlaybackV5,
                "https://api.example.invalid/a?_rticket=2000&_rticket=3000"
            )
            .is_err()
        );
    }
}
