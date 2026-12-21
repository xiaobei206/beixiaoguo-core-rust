//! Native Tokio + Reqwest transport for synchronous Core HTTP exchanges.
//!
//! This adapter removes the production dependency on platform HTTP callbacks for
//! ordinary API exchanges. It intentionally preserves the existing synchronous
//! RoundTripper contract; media streaming will use a separate async body pipeline.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{Duration, Instant};

use core_model::{CoreError, ErrorCode};
use core_protocol::{CancellationToken, HttpRequest, HttpResponse, RoundTripper, TransportLimits};
use futures_util::StreamExt;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::redirect::Policy;
use tokio::runtime::Runtime as TokioRuntime;

use crate::ManagedRoundTripper;

static SHARED_RUNTIME: OnceLock<Arc<TokioRuntime>> = OnceLock::new();

#[derive(Clone, Debug)]
pub struct NativeHttpConfig {
    pub connect_timeout: Duration,
    pub pool_idle_timeout: Duration,
    pub pool_max_idle_per_host: usize,
    pub tcp_keepalive: Duration,
    pub proxy_url: Option<String>,
}

impl Default for NativeHttpConfig {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(5),
            pool_idle_timeout: Duration::from_secs(60),
            pool_max_idle_per_host: 16,
            tcp_keepalive: Duration::from_secs(30),
            proxy_url: None,
        }
    }
}

pub struct NativeHttpTransport {
    runtime: Arc<TokioRuntime>,
    config: NativeHttpConfig,
    client: RwLock<reqwest::Client>,
    closed: AtomicBool,
    close_token: CancellationToken,
}

impl NativeHttpTransport {
    pub fn new(config: NativeHttpConfig) -> Result<Self, CoreError> {
        let runtime = shared_runtime()?;
        let client = build_reqwest_client(&config)?;
        Ok(Self {
            runtime,
            config,
            client: RwLock::new(client),
            closed: AtomicBool::new(false),
            close_token: CancellationToken::default(),
        })
    }

    pub fn client(&self) -> Result<reqwest::Client, CoreError> {
        if self.closed.load(Ordering::Acquire) {
            return Err(CoreError::new(ErrorCode::Canceled, "native_http.closed"));
        }
        let guard = match self.client.read() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        Ok(guard.clone())
    }

    /// Rebuild the client so subsequent requests use a fresh connection pool.
    /// Requests already in flight are cooperatively cancelled only by their own
    /// operation token or by closing this transport.
    pub fn reset_pool(&self) -> Result<(), CoreError> {
        if self.closed.load(Ordering::Acquire) {
            return Err(CoreError::new(ErrorCode::Canceled, "native_http.closed"));
        }
        let fresh = build_reqwest_client(&self.config)?;
        let mut guard = match self.client.write() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if self.closed.load(Ordering::Acquire) {
            return Err(CoreError::new(ErrorCode::Canceled, "native_http.closed"));
        }
        *guard = fresh;
        Ok(())
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }

    fn run_sync<F>(&self, future: F) -> F::Output
    where
        F: std::future::Future + Send,
        F::Output: Send,
    {
        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| self.runtime.block_on(future))
        } else {
            self.runtime.block_on(future)
        }
    }
}

fn shared_runtime() -> Result<Arc<TokioRuntime>, CoreError> {
    if let Some(runtime) = SHARED_RUNTIME.get() {
        return Ok(Arc::clone(runtime));
    }

    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(3)
            .enable_all()
            .thread_name("bxg-tokio")
            .build()
            .map_err(|_| CoreError::new(ErrorCode::Transport, "native_http.runtime"))?,
    );

    match SHARED_RUNTIME.set(Arc::clone(&runtime)) {
        Ok(()) => Ok(runtime),
        Err(_) => SHARED_RUNTIME
            .get()
            .cloned()
            .ok_or_else(|| CoreError::new(ErrorCode::Transport, "native_http.runtime_race")),
    }
}

fn build_reqwest_client(config: &NativeHttpConfig) -> Result<reqwest::Client, CoreError> {
    let mut builder = reqwest::Client::builder()
        .redirect(Policy::none())
        .connect_timeout(config.connect_timeout)
        .pool_idle_timeout(config.pool_idle_timeout)
        .pool_max_idle_per_host(config.pool_max_idle_per_host)
        .tcp_nodelay(true)
        .tcp_keepalive(config.tcp_keepalive)
        .http2_adaptive_window(true)
        .gzip(true)
        .brotli(true);

    if let Some(proxy_url) = config
        .proxy_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let proxy = reqwest::Proxy::all(proxy_url)
            .map_err(|_| CoreError::new(ErrorCode::InvalidArgument, "native_http.proxy_url"))?;
        builder = builder.proxy(proxy);
    } else {
        // Let Android VPN, system routes and the active network decide egress;
        // do not silently pick up desktop HTTP_PROXY environment variables.
        builder = builder.no_proxy();
    }

    builder
        .build()
        .map_err(|_| CoreError::new(ErrorCode::Transport, "native_http.build"))
}

impl RoundTripper for NativeHttpTransport {
    fn round_trip(
        &self,
        request: &HttpRequest,
        cancel: &CancellationToken,
        deadline: Instant,
        limits: TransportLimits,
    ) -> Result<HttpResponse, CoreError> {
        if cancel.is_cancelled() || self.closed.load(Ordering::Acquire) {
            return Err(CoreError::new(ErrorCode::Canceled, "native_http.execute"));
        }

        let client = self.client()?;
        let method = reqwest::Method::from_bytes(request.method.as_bytes())
            .map_err(|_| CoreError::new(ErrorCode::InvalidArgument, "native_http.method"))?;

        let mut headers = HeaderMap::with_capacity(request.headers.len());
        for (name, value) in &request.headers {
            let header_name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| {
                CoreError::new(ErrorCode::InvalidArgument, "native_http.header_name")
            })?;
            let header_value = HeaderValue::from_str(value).map_err(|_| {
                CoreError::new(ErrorCode::InvalidArgument, "native_http.header_value")
            })?;
            headers.append(header_name, header_value);
        }

        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(CoreError::new(ErrorCode::Timeout, "native_http.deadline"));
        }
        let timeout = remaining.min(Duration::from_millis(limits.request_timeout_ms));
        let url = request.url.clone();
        let body_bytes = request.body.clone();
        let max_body = limits.max_response_body_bytes;
        let request_cancel = cancel.clone();
        let close_cancel = self.close_token.clone();

        self.run_sync(async move {
            let mut builder = client
                .request(method, &url)
                .headers(headers)
                .timeout(timeout);
            if let Some(body) = body_bytes {
                builder = builder.body(body);
            }
            let response = tokio::select! {
                result = builder.send() => result.map_err(map_reqwest_error)?,
                _ = wait_cancelled(&request_cancel) => {
                    return Err(CoreError::new(ErrorCode::Canceled, "native_http.send"));
                }
                _ = wait_cancelled(&close_cancel) => {
                    return Err(CoreError::new(ErrorCode::Canceled, "native_http.close"));
                }
            };

            let status = response.status().as_u16();
            let mut response_headers = Vec::with_capacity(response.headers().len());
            for (name, value) in response.headers() {
                if let Ok(value_text) = value.to_str() {
                    response_headers.push((name.as_str().to_owned(), value_text.to_owned()));
                }
            }

            let mut body = Vec::new();
            let mut stream = response.bytes_stream();
            loop {
                tokio::select! {
                    next = stream.next() => match next {
                        Some(Ok(chunk)) => {
                            if body.len().saturating_add(chunk.len()) > max_body {
                                return Err(CoreError::new(
                                    ErrorCode::ResponseTooLarge,
                                    "native_http.body_limit",
                                ));
                            }
                            body.extend_from_slice(&chunk);
                        }
                        Some(Err(error)) => return Err(map_reqwest_error(error)),
                        None => break,
                    },
                    _ = wait_cancelled(&request_cancel) => {
                        return Err(CoreError::new(ErrorCode::Canceled, "native_http.body"));
                    }
                    _ = wait_cancelled(&close_cancel) => {
                        return Err(CoreError::new(ErrorCode::Canceled, "native_http.close_body"));
                    }
                }
            }

            Ok(HttpResponse {
                status,
                final_url: url,
                headers: response_headers,
                body,
            })
        })
    }
}

impl ManagedRoundTripper for NativeHttpTransport {
    fn close(&self) {
        self.closed.store(true, Ordering::Release);
        self.close_token.cancel();
    }
}

async fn wait_cancelled(token: &CancellationToken) {
    while !token.is_cancelled() {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

fn map_reqwest_error(error: reqwest::Error) -> CoreError {
    if error.is_timeout() {
        CoreError::with_source(ErrorCode::Timeout, "native_http.timeout", error)
    } else {
        CoreError::with_source(ErrorCode::Transport, "native_http.transport", error)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{NativeHttpConfig, NativeHttpTransport};
    use core_protocol::{CancellationToken, HttpRequest, RoundTripper, TransportLimits};
    use crate::ManagedRoundTripper;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    #[test]
    fn native_http_round_trips_through_a_local_http_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0_u8; 4096];
            let _ = stream.read(&mut request).unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                .unwrap();
        });

        let transport = NativeHttpTransport::new(NativeHttpConfig::default()).unwrap();
        let request = HttpRequest {
            method: "GET".to_owned(),
            url: format!("http://{address}/native-http-test"),
            headers: Vec::new(),
            body: None,
            signed: false,
        };
        let response = transport
            .round_trip(
                &request,
                &CancellationToken::default(),
                Instant::now() + Duration::from_secs(3),
                TransportLimits::default(),
            )
            .unwrap();

        assert_eq!(response.status, 200);
        assert_eq!(response.final_url, request.url);
        assert_eq!(response.body, b"ok");
        server.join().unwrap();
        transport.close();
        assert!(transport.is_closed());
    }

    #[test]
    fn native_http_rejects_calls_after_close() {
        let transport = NativeHttpTransport::new(NativeHttpConfig::default()).unwrap();
        transport.close();
        let request = HttpRequest {
            method: "GET".to_owned(),
            url: "http://127.0.0.1:1/closed".to_owned(),
            headers: Vec::new(),
            body: None,
            signed: false,
        };
        let result = transport.round_trip(
            &request,
            &CancellationToken::default(),
            Instant::now() + Duration::from_secs(1),
            TransportLimits::default(),
        );
        assert!(result.is_err());
    }
}
