//! Bounded HTTP exchange contracts. Adapters own incremental socket reads,
//! TLS/DNS, and must stop reading once the supplied response cap is reached.

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

use core_model::{CoreError, ErrorCode};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    /// None and Some(empty) are deliberately distinct.
    pub body: Option<Vec<u8>>,
    pub signed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub final_url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RedirectPolicy {
    Deny,
    SameOriginReadOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransportLimits {
    pub request_timeout_ms: u64,
    pub max_response_body_bytes: usize,
    pub max_request_body_bytes: usize,
    pub max_concurrent_requests: usize,
    pub max_redirects: usize,
}

impl Default for TransportLimits {
    fn default() -> Self {
        Self {
            request_timeout_ms: 15_000,
            max_response_body_bytes: 8 * 1024 * 1024,
            max_request_body_bytes: 1024 * 1024,
            max_concurrent_requests: 4,
            max_redirects: 10,
        }
    }
}

#[derive(Clone, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

pub struct RequestBudget {
    limit: usize,
    used: AtomicUsize,
}

impl RequestBudget {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            used: AtomicUsize::new(0),
        }
    }

    pub fn used(&self) -> usize {
        self.used.load(Ordering::Acquire)
    }

    fn consume(&self) -> Result<(), CoreError> {
        loop {
            let current = self.used.load(Ordering::Acquire);
            if current >= self.limit {
                return Err(CoreError::new(
                    ErrorCode::RequestBudgetExceeded,
                    "transport.budget",
                ));
            }
            if self
                .used
                .compare_exchange(current, current + 1, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return Ok(());
            }
        }
    }
}

/// A RoundTripper performs exactly one exchange and never follows redirects.
/// Implementations MUST honor cancellation/deadline and enforce the supplied
/// body limits incrementally, before buffering the complete response. The returned
/// `final_url` must be the request URL because this boundary never follows redirects.
pub trait RoundTripper: Send + Sync {
    fn round_trip(
        &self,
        request: &HttpRequest,
        cancel: &CancellationToken,
        deadline: Instant,
        limits: TransportLimits,
    ) -> Result<HttpResponse, CoreError>;
}

pub struct HttpClient<T: RoundTripper> {
    transport: Arc<T>,
    limits: TransportLimits,
    active: AtomicUsize,
}

impl<T: RoundTripper> HttpClient<T> {
    pub fn new(transport: Arc<T>, limits: TransportLimits) -> Result<Self, CoreError> {
        if limits.request_timeout_ms == 0
            || limits.max_response_body_bytes == 0
            || limits.max_request_body_bytes == 0
            || limits.max_concurrent_requests == 0
        {
            return Err(CoreError::new(ErrorCode::InvalidArgument, "transport.new"));
        }
        Ok(Self {
            transport,
            limits,
            active: AtomicUsize::new(0),
        })
    }

    pub fn limits(&self) -> TransportLimits {
        self.limits
    }

    pub fn execute(
        &self,
        request: &HttpRequest,
        cancel: &CancellationToken,
        budget: &RequestBudget,
        redirect_policy: RedirectPolicy,
    ) -> Result<HttpResponse, CoreError> {
        if cancel.is_cancelled() {
            return Err(CoreError::new(ErrorCode::Canceled, "transport.execute"));
        }
        if request.url.is_empty() || request.method.is_empty() {
            return Err(CoreError::new(
                ErrorCode::InvalidArgument,
                "transport.execute",
            ));
        }
        if request
            .body
            .as_ref()
            .is_some_and(|body| body.len() > self.limits.max_request_body_bytes)
        {
            return Err(CoreError::new(
                ErrorCode::InvalidArgument,
                "transport.request_body",
            ));
        }

        let deadline = Instant::now() + Duration::from_millis(self.limits.request_timeout_ms);
        let mut current = request.clone();
        let mut redirects = 0usize;

        loop {
            if cancel.is_cancelled() {
                return Err(CoreError::new(ErrorCode::Canceled, "transport.execute"));
            }
            if Instant::now() >= deadline {
                return Err(CoreError::new(ErrorCode::Timeout, "transport.deadline"));
            }
            budget.consume()?;

            // The active slot covers exactly one in-flight exchange, matching
            // the Go client's MaxConcurrentRequests behavior.
            let response = {
                let active = self.active.fetch_add(1, Ordering::AcqRel);
                if active >= self.limits.max_concurrent_requests {
                    self.active.fetch_sub(1, Ordering::AcqRel);
                    return Err(CoreError::new(
                        ErrorCode::ConcurrencyLimit,
                        "transport.concurrent",
                    ));
                }
                let _slot = InFlight(&self.active);
                self.transport
                    .round_trip(&current, cancel, deadline, self.limits)?
            };

            if cancel.is_cancelled() {
                return Err(CoreError::new(ErrorCode::Canceled, "transport.response"));
            }
            if Instant::now() > deadline {
                return Err(CoreError::new(ErrorCode::Timeout, "transport.response"));
            }
            if response.body.len() > self.limits.max_response_body_bytes {
                return Err(CoreError::new(
                    ErrorCode::ResponseTooLarge,
                    "transport.response",
                ));
            }
            if !response.final_url.is_empty() && response.final_url != current.url {
                return Err(CoreError::new(
                    ErrorCode::RedirectRejected,
                    "transport.adapter_followed_redirect",
                ));
            }

            if !is_redirect_status(response.status) {
                return Ok(HttpResponse {
                    final_url: current.url,
                    ..response
                });
            }

            let method_is_read_only = current.method.eq_ignore_ascii_case("GET")
                || current.method.eq_ignore_ascii_case("HEAD");
            if current.signed
                || !method_is_read_only
                || redirect_policy != RedirectPolicy::SameOriginReadOnly
                || redirects >= self.limits.max_redirects
            {
                return Err(CoreError::new(
                    ErrorCode::RedirectRejected,
                    "transport.redirect_policy",
                ));
            }

            let location = response
                .headers
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case("location"))
                .map(|(_, value)| value.as_str())
                .ok_or_else(|| {
                    CoreError::new(ErrorCode::RedirectRejected, "transport.redirect_location")
                })?;
            let target = resolve_redirect(&current.url, location).ok_or_else(|| {
                CoreError::new(ErrorCode::RedirectRejected, "transport.redirect_target")
            })?;
            if !same_origin(&current.url, &target) {
                return Err(CoreError::new(
                    ErrorCode::RedirectRejected,
                    "transport.cross_origin_redirect",
                ));
            }
            current.url = target;
            redirects += 1;
        }
    }
}

struct InFlight<'a>(&'a AtomicUsize);

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

fn is_redirect_status(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

fn url_origin_and_path(value: &str) -> Option<(String, String)> {
    let (scheme, rest) = value.split_once("://")?;
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty()
        || authority.contains('@')
        || authority.bytes().any(|b| b.is_ascii_control())
    {
        return None;
    }
    let suffix = &rest[authority_end..];
    let path = if suffix.is_empty() || suffix.starts_with('?') || suffix.starts_with('#') {
        format!("/{}", suffix)
    } else if suffix.starts_with('/') {
        suffix.to_owned()
    } else {
        return None;
    };
    Some((
        format!("{}://{}", scheme.to_ascii_lowercase(), authority),
        path,
    ))
}

fn canonical_origin(value: &str) -> Option<String> {
    let (scheme, rest) = value.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }

    let scheme = scheme.to_ascii_lowercase();
    let default_port = match scheme.as_str() {
        "http" => "80",
        "https" => "443",
        _ => return None,
    };

    let (host, port) = if authority.starts_with('[') {
        let close = authority.find(']')?;
        let host = &authority[..=close];
        let remainder = &authority[close + 1..];
        if remainder.is_empty() {
            (host, default_port)
        } else {
            (host, remainder.strip_prefix(':')?)
        }
    } else if let Some((host, port)) = authority.rsplit_once(':') {
        if host.contains(':') || port.is_empty() {
            return None;
        }
        (host, port)
    } else {
        (authority, default_port)
    };

    if host.is_empty() || port.bytes().any(|byte| !byte.is_ascii_digit()) {
        return None;
    }
    Some(format!("{scheme}://{}:{port}", host.to_ascii_lowercase()))
}

fn same_origin(left: &str, right: &str) -> bool {
    canonical_origin(left).is_some() && canonical_origin(left) == canonical_origin(right)
}

fn resolve_redirect(current: &str, location: &str) -> Option<String> {
    let location = location.trim();
    if location.is_empty() || location.bytes().any(|byte| byte.is_ascii_control()) {
        return None;
    }
    let (origin, current_path) = url_origin_and_path(current)?;
    if location.starts_with("https://") || location.starts_with("http://") {
        return Some(location.to_owned());
    }
    if let Some(network_path) = location.strip_prefix("//") {
        let scheme = current.split_once("://")?.0;
        return Some(format!("{scheme}://{network_path}"));
    }
    if location.starts_with('#') {
        return None;
    }
    if location.starts_with('/') {
        return Some(format!("{origin}{location}"));
    }
    if location.starts_with('?') {
        let base = current_path.split('?').next().unwrap_or("/");
        return Some(format!("{origin}{base}{location}"));
    }

    let base_path = current_path.split('?').next().unwrap_or("/");
    let directory = base_path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
    let combined = format!("{directory}/{location}");
    let mut segments: Vec<&str> = Vec::new();
    let (path, query) = combined.split_once('?').unwrap_or((&combined, ""));
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            value => segments.push(value),
        }
    }
    let mut normalized = format!("/{}", segments.join("/"));
    if path.ends_with('/') && !normalized.ends_with('/') {
        normalized.push('/');
    }
    if !query.is_empty() {
        normalized.push('?');
        normalized.push_str(query);
    }
    Some(format!("{origin}{normalized}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    struct Fake(AtomicUsize, HttpResponse);

    impl RoundTripper for Fake {
        fn round_trip(
            &self,
            _request: &HttpRequest,
            _cancel: &CancellationToken,
            _deadline: Instant,
            _limits: TransportLimits,
        ) -> Result<HttpResponse, CoreError> {
            self.0.fetch_add(1, Ordering::AcqRel);
            Ok(self.1.clone())
        }
    }

    fn request(method: &str, signed: bool) -> HttpRequest {
        HttpRequest {
            method: method.to_owned(),
            url: "https://api.example.invalid/v1".to_owned(),
            headers: Vec::new(),
            body: None,
            signed,
        }
    }

    fn response(final_url: &str) -> HttpResponse {
        HttpResponse {
            status: 200,
            final_url: final_url.to_owned(),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    #[test]
    fn defaults_match_go_core_resource_contract() {
        let limits = TransportLimits::default();
        assert_eq!(limits.request_timeout_ms, 15_000);
        assert_eq!(limits.max_response_body_bytes, 8 * 1024 * 1024);
        assert_eq!(limits.max_request_body_bytes, 1024 * 1024);
        assert_eq!(limits.max_concurrent_requests, 4);
        assert_eq!(limits.max_redirects, 10);
    }

    #[test]
    fn signed_and_state_changing_redirects_are_rejected() {
        let fake = Arc::new(Fake(
            AtomicUsize::new(0),
            response("https://api.example.invalid/next"),
        ));
        let client = HttpClient::new(fake, TransportLimits::default());
        assert!(client.is_ok());
        if let Ok(client) = client {
            let cancel = CancellationToken::default();
            let budget = RequestBudget::new(4);
            assert!(
                client
                    .execute(
                        &request("GET", true),
                        &cancel,
                        &budget,
                        RedirectPolicy::SameOriginReadOnly
                    )
                    .is_err()
            );
            assert!(
                client
                    .execute(
                        &request("POST", false),
                        &cancel,
                        &budget,
                        RedirectPolicy::SameOriginReadOnly
                    )
                    .is_err()
            );
        }
    }

    #[test]
    fn request_budget_and_cancellation_are_enforced_before_io() {
        let fake = Arc::new(Fake(
            AtomicUsize::new(0),
            response("https://api.example.invalid/v1"),
        ));
        let calls = Arc::clone(&fake);
        let client = HttpClient::new(fake, TransportLimits::default());
        assert!(client.is_ok());
        if let Ok(client) = client {
            let cancel = CancellationToken::default();
            cancel.cancel();
            let budget = RequestBudget::new(0);
            assert!(
                client
                    .execute(
                        &request("GET", false),
                        &cancel,
                        &budget,
                        RedirectPolicy::Deny
                    )
                    .is_err()
            );
            assert_eq!(calls.0.load(Ordering::Acquire), 0);
        }
    }

    struct SequenceFake {
        responses: std::sync::Mutex<Vec<HttpResponse>>,
        urls: std::sync::Mutex<Vec<String>>,
    }

    impl RoundTripper for SequenceFake {
        fn round_trip(
            &self,
            request: &HttpRequest,
            _cancel: &CancellationToken,
            _deadline: Instant,
            _limits: TransportLimits,
        ) -> Result<HttpResponse, CoreError> {
            self.urls
                .lock()
                .map_err(|_| CoreError::new(ErrorCode::Transport, "test.urls"))?
                .push(request.url.clone());
            let mut responses = self
                .responses
                .lock()
                .map_err(|_| CoreError::new(ErrorCode::Transport, "test.responses"))?;
            if responses.is_empty() {
                return Err(CoreError::new(ErrorCode::Transport, "test.no_response"));
            }
            Ok(responses.remove(0))
        }
    }

    fn redirect(location: &str, request_url: &str) -> HttpResponse {
        HttpResponse {
            status: 302,
            final_url: request_url.to_owned(),
            headers: vec![("Location".to_owned(), location.to_owned())],
            body: Vec::new(),
        }
    }

    #[test]
    fn follows_only_same_origin_unsigned_read_only_redirects_and_charges_each_exchange()
    -> Result<(), Box<dyn std::error::Error>> {
        let fake = Arc::new(SequenceFake {
            responses: std::sync::Mutex::new(vec![
                redirect("/next", "https://api.example.invalid/v1"),
                HttpResponse {
                    status: 200,
                    final_url: "https://api.example.invalid/next".to_owned(),
                    headers: Vec::new(),
                    body: b"ok".to_vec(),
                },
            ]),
            urls: std::sync::Mutex::new(Vec::new()),
        });
        let observed = Arc::clone(&fake);
        let client = HttpClient::new(fake, TransportLimits::default())?;
        let cancel = CancellationToken::default();
        let budget = RequestBudget::new(2);
        let response = client.execute(
            &request("GET", false),
            &cancel,
            &budget,
            RedirectPolicy::SameOriginReadOnly,
        )?;
        assert_eq!(response.status, 200);
        assert_eq!(response.final_url, "https://api.example.invalid/next");
        assert_eq!(budget.used(), 2);
        assert_eq!(
            *observed
                .urls
                .lock()
                .map_err(|_| CoreError::new(ErrorCode::Transport, "test.urls"))?,
            vec![
                "https://api.example.invalid/v1".to_owned(),
                "https://api.example.invalid/next".to_owned(),
            ]
        );
        Ok(())
    }

    #[test]
    fn rejects_cross_origin_signed_and_state_changing_redirects()
    -> Result<(), Box<dyn std::error::Error>> {
        for (method, signed, policy, location) in [
            (
                "GET",
                false,
                RedirectPolicy::SameOriginReadOnly,
                "https://other.invalid/",
            ),
            ("GET", true, RedirectPolicy::SameOriginReadOnly, "/next"),
            ("POST", false, RedirectPolicy::SameOriginReadOnly, "/next"),
            ("GET", false, RedirectPolicy::Deny, "/next"),
        ] {
            let fake = Arc::new(SequenceFake {
                responses: std::sync::Mutex::new(vec![redirect(
                    location,
                    "https://api.example.invalid/v1",
                )]),
                urls: std::sync::Mutex::new(Vec::new()),
            });
            let client = HttpClient::new(fake, TransportLimits::default())?;
            let error = client.execute(
                &request(method, signed),
                &CancellationToken::default(),
                &RequestBudget::new(4),
                policy,
            );
            assert!(error.is_err());
        }
        Ok(())
    }

    #[test]
    fn body_size_limits_and_redirect_budget_are_enforced() -> Result<(), Box<dyn std::error::Error>>
    {
        let response_fake = Arc::new(Fake(
            AtomicUsize::new(0),
            HttpResponse {
                status: 200,
                final_url: "https://api.example.invalid/v1".to_owned(),
                headers: Vec::new(),
                body: vec![0; 5],
            },
        ));
        let small_response = TransportLimits {
            max_response_body_bytes: 4,
            ..TransportLimits::default()
        };
        let client = HttpClient::new(Arc::clone(&response_fake), small_response)?;
        assert!(
            client
                .execute(
                    &request("GET", false),
                    &CancellationToken::default(),
                    &RequestBudget::new(2),
                    RedirectPolicy::Deny,
                )
                .is_err()
        );

        let oversized_request = HttpRequest {
            body: Some(vec![0; 5]),
            ..request("POST", false)
        };
        let small_request = TransportLimits {
            max_request_body_bytes: 4,
            ..TransportLimits::default()
        };
        let client = HttpClient::new(Arc::clone(&response_fake), small_request)?;
        assert!(
            client
                .execute(
                    &oversized_request,
                    &CancellationToken::default(),
                    &RequestBudget::new(2),
                    RedirectPolicy::Deny,
                )
                .is_err()
        );

        let fake = Arc::new(SequenceFake {
            responses: std::sync::Mutex::new(vec![redirect(
                "/next",
                "https://api.example.invalid/v1",
            )]),
            urls: std::sync::Mutex::new(Vec::new()),
        });
        let no_redirects = TransportLimits {
            max_redirects: 0,
            ..TransportLimits::default()
        };
        let client = HttpClient::new(fake, no_redirects)?;
        assert!(
            client
                .execute(
                    &request("GET", false),
                    &CancellationToken::default(),
                    &RequestBudget::new(2),
                    RedirectPolicy::SameOriginReadOnly,
                )
                .is_err()
        );
        Ok(())
    }
}
