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
            ("GET", "/reading/bookapi/video_tab/video_model/v1/")
            | ("POST", "/novel/player/video_model/v1/")
            | ("POST", "/novel/player/multi_video_model/v1/")
            | ("POST", "/novel/player/multi_video_model/player/v1/") => {
                Some(SigningFamily::PlaybackV5)
            }
            ("GET", "/reading/bookapi/search/suggest/v1/") => Some(SigningFamily::MobileSignV3),
            (
                "GET",
                "/reading/bookapi/search/tab/v"
                | "/reading/bookapi/search/cue/v1/"
                | "/reading/bookapi/plan/v1/"
                | "/reading/bookapi/bookmall/cell/change/v1/"
                | "/reading/bookapi/bookmall/tab/v1/"
                | "/reading/user/subscribe/list/v1/"
                | "/reading/bookapi/new_category/front/v1/"
                | "/reading/bookapi/new_category/landing/v1/"
                | "/reading/user/profile/get/v1/",
            ) => Some(SigningFamily::Legacy),
            ("POST", "/novel/player/album_detail/v1/")
            | ("POST", "/reading/distribution/category/landpage/v1/") => {
                Some(SigningFamily::Legacy)
            }
            _ => None,
        }
    }

    /// Resolves the Go Core's endpoint-scoped signing family from the complete
    /// method and URL. Shared POST routes select Legacy or Playback V5 based
    /// on whether the caller supplied a ts candidate.
    pub fn family_for_request(method: &str, url: &str) -> Option<SigningFamily> {
        let (path, query) = split_url_path_query(url)?;
        let method = method.to_ascii_uppercase();

        if method == "POST"
            && (path == "/novel/player/video_detail/v1/"
                || path == "/novel/player/multi_video_detail/player/v1")
        {
            return Some(if query_has_key(query, "ts") {
                SigningFamily::Legacy
            } else {
                SigningFamily::PlaybackV5
            });
        }

        if method == "GET" && path == "/reading/bookapi/bookmall/cell/change/v1/" {
            let short_rank = query_has_pair(query, "cell_id", "7470092475068071998")
                && !query_has_key(query, "ts");
            return Some(if short_rank {
                SigningFamily::PlaybackV5
            } else {
                SigningFamily::Legacy
            });
        }

        if method == "POST" && is_person_works_path(path) {
            return Some(SigningFamily::Legacy);
        }
        if method == "POST" && is_danmaku_path(path) {
            return Some(SigningFamily::PlaybackV5);
        }

        Self::family_for(&method, path)
    }
    pub fn sign(
        &self,
        input: &SigningInput,
        cancel: &CancellationToken,
    ) -> Result<Signature, CoreError> {
        if cancel.is_cancelled() {
            return Err(CoreError::new(ErrorCode::Canceled, "signer.sign"));
        }
        let routed_family = Self::family_for_request(&input.method, &input.url)
            .ok_or_else(|| CoreError::new(ErrorCode::SignatureInvalid, "signer.route"))?;
        if routed_family != input.family {
            return Err(CoreError::new(ErrorCode::SignatureInvalid, "signer.family"));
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

fn split_url_path_query(url: &str) -> Option<(&str, &str)> {
    let (_, remainder) = url.split_once("://")?;
    let path_offset = remainder.find('/')?;
    let path_and_query = &remainder[path_offset..];
    let (path, query) = path_and_query
        .split_once('?')
        .unwrap_or((path_and_query, ""));
    if path.is_empty() || path.contains('#') || url.contains('#') {
        return None;
    }
    Some((path, query))
}

fn query_has_key(query: &str, expected: &str) -> bool {
    query.split('&').any(|part| {
        let (key, _) = part.split_once('=').unwrap_or((part, ""));
        key == expected
    })
}

fn query_has_pair(query: &str, expected_key: &str, expected_value: &str) -> bool {
    query.split('&').any(|part| {
        let Some((key, value)) = part.split_once('=') else {
            return false;
        };
        key == expected_key && value == expected_value
    })
}

fn is_person_works_path(path: &str) -> bool {
    const PREFIX: &str = "/novel/commentapi/user/profile/";
    const SUFFIX: &str = "/v1";
    let Some(id) = path
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX))
    else {
        return false;
    };
    !id.is_empty() && id.len() <= 128 && id.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_danmaku_path(path: &str) -> bool {
    if path.starts_with("/reading/danmaku/") || path.starts_with("/novel/danmaku/") {
        return true;
    }

    // Go Core classifies the V103 comment-list endpoint as PlaybackV5
    // despite its commentapi path family. Accept only a numeric content ID
    // and the exact versioned route to avoid broad prefix matches.
    const PREFIX: &str = "/novel/commentapi/comment/list/";
    const SUFFIX: &str = "/v1/";
    let Some(id) = path
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX))
    else {
        return false;
    };
    !id.is_empty() && id.len() <= 128 && id.bytes().all(|byte| byte.is_ascii_digit())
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
    struct NoopBackend;

    impl SignatureBackend for NoopBackend {
        fn sign(
            &self,
            input: &SigningInput,
            _cancel: &CancellationToken,
        ) -> Result<Signature, CoreError> {
            Ok(Signature {
                url: input.url.clone(),
                headers: Vec::new(),
            })
        }
    }

    #[test]
    fn maps_go_v103_endpoint_signing_families() {
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "GET",
                "https://api.example.invalid/reading/bookapi/search/suggest/v1/?q=a"
            ),
            Some(SigningFamily::MobileSignV3)
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "GET",
                "https://api.example.invalid/reading/bookapi/search/cue/v1/?ts=1&_rticket=1000"
            ),
            Some(SigningFamily::Legacy)
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "GET",
                "https://api.example.invalid/reading/bookapi/bookmall/cell/change/v1/?cell_id=7470092475068071998&_rticket=2000"
            ),
            Some(SigningFamily::PlaybackV5)
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "GET",
                "https://api.example.invalid/reading/bookapi/bookmall/cell/change/v1/?cell_id=7470092475068071998&ts=1&_rticket=1000"
            ),
            Some(SigningFamily::Legacy)
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "POST",
                "https://api.example.invalid/novel/player/video_detail/v1/?_rticket=2000"
            ),
            Some(SigningFamily::PlaybackV5)
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "POST",
                "https://api.example.invalid/novel/player/video_detail/v1/?ts=1&_rticket=1000"
            ),
            Some(SigningFamily::Legacy)
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "POST",
                "https://api.example.invalid/novel/commentapi/user/profile/12345/v1?ts=1&_rticket=1000"
            ),
            Some(SigningFamily::Legacy)
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "POST",
                "https://api.example.invalid/novel/commentapi/comment/list/12345678/v1/?_rticket=2000"
            ),
            Some(SigningFamily::PlaybackV5)
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "POST",
                "https://api.example.invalid/novel/commentapi/comment/list/not-a-number/v1/?_rticket=2000"
            ),
            None
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "GET",
                "https://api.example.invalid/novel/commentapi/comment/list/12345678/v1/?_rticket=2000"
            ),
            None
        );
        assert_eq!(
            V103Signer::<NoopBackend>::family_for_request(
                "POST",
                "https://api.example.invalid/not-allowlisted/?_rticket=2000"
            ),
            None
        );
    }
}
