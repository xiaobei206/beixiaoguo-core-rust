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
        budget.consume()?;

        let active = self.active.fetch_add(1, Ordering::AcqRel);
        if active >= self.limits.max_concurrent_requests {
            self.active.fetch_sub(1, Ordering::AcqRel);
            return Err(CoreError::new(
                ErrorCode::ConcurrencyLimit,
                "transport.concurrent",
            ));
        }
        let _slot = InFlight(&self.active);
        let deadline = Instant::now() + Duration::from_millis(self.limits.request_timeout_ms);
        let response = self
            .transport
            .round_trip(request, cancel, deadline, self.limits)?;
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

        let redirected = !response.final_url.is_empty() && response.final_url != request.url;
        if redirected {
            let method = request.method.eq_ignore_ascii_case("GET")
                || request.method.eq_ignore_ascii_case("HEAD");
            let permitted = !request.signed
                && redirect_policy == RedirectPolicy::SameOriginReadOnly
                && method
                && same_origin(&request.url, &response.final_url);
            if !permitted {
                return Err(CoreError::new(
                    ErrorCode::RedirectRejected,
                    "transport.redirect",
                ));
            }
        }
        Ok(response)
    }
}

struct InFlight<'a>(&'a AtomicUsize);

impl Drop for InFlight<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

fn same_origin(left: &str, right: &str) -> bool {
    fn origin(value: &str) -> Option<String> {
        let (scheme, rest) = value.split_once("://")?;
        let authority = rest.split(['/', '?', '#']).next()?;
        if authority.is_empty() || authority.contains('@') {
            return None;
        }
        Some(format!(
            "{}://{}",
            scheme.to_ascii_lowercase(),
            authority.to_ascii_lowercase()
        ))
    }
    origin(left).is_some() && origin(left) == origin(right)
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
}
