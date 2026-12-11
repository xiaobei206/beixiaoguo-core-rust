//! Opt-in loopback media proxy backed by bounded host HTTP Range requests.
//!
//! The listener is loopback-only, follows no redirects, stores no media on disk,
//! and returns its bearer capability only to the native caller that starts it.

use std::io::{self, Read, Seek, SeekFrom};
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use core_media::mp4_cenc_stream::CencMp4Reader;
use core_runtime::protocol::{
    CancellationToken, HttpRequest, HttpResponse, RoundTripper, TransportLimits,
};
use core_runtime::{OperationContext, Runtime, RuntimeLimits};
use rpc_http::{MediaHandle, MediaSource, RpcError, RpcServer, RpcServerOptions};
use zeroize::Zeroizing;

const MEDIA_ID: &str = "stream";
const MAX_URL_BYTES: usize = 8192;
const MAX_MEDIA_BYTES: u64 = 64 * 1024 * 1024 * 1024;
const RANGE_CHUNK_BYTES: usize = 64 * 1024;
const MAX_HEAD_BODY_BYTES: usize = 4096;
const MAX_TIMEOUT_MS: u64 = 300_000;

#[derive(Debug)]
pub(crate) enum MediaProxyError {
    InvalidUrl,
    AlreadyRunning,
    CencKeyMismatch,
    Startup,
}
impl MediaProxyError {
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::InvalidUrl => "invalid_argument",
            Self::AlreadyRunning => "already_running",
            Self::CencKeyMismatch => "cenc_key_mismatch",
            Self::Startup => "media_proxy_start_failed",
        }
    }
    pub(crate) fn message(&self) -> &'static str {
        match self {
            Self::InvalidUrl => {
                "Media proxy requires a valid HTTPS URL without user-info or a fragment."
            }
            Self::AlreadyRunning => "A media proxy is already active for this client.",
            Self::CencKeyMismatch => {
                "The requested media URL does not match the protected playback selection."
            }
            Self::Startup => "The media proxy could not be started.",
        }
    }
}

pub(crate) struct MediaProxyInfo {
    pub(crate) url: String,
    pub(crate) capability: String,
}

#[derive(Default)]
pub(crate) struct MediaProxyManager {
    session: Mutex<Option<ProxySession>>,
    pending_cenc_key: Mutex<Option<PendingCencKey>>,
}

struct PendingCencKey {
    source_urls: Vec<String>,
    key: Zeroizing<[u8; 16]>,
}
struct ProxySession {
    stop: Arc<AtomicBool>,
    runtime: Runtime,
    worker: Option<JoinHandle<Result<(), RpcError>>>,
}

impl MediaProxyManager {
    /// Arms one short-lived CENC key for the exact selected playback URL(s).
    /// The key never crosses the JSON or native ABI boundary.
    pub(crate) fn prepare_cenc_key(
        &self,
        source_urls: Vec<String>,
        key: Zeroizing<[u8; 16]>,
    ) -> bool {
        let mut accepted = source_urls
            .into_iter()
            .filter(|url| valid_upstream_https_url(url))
            .collect::<Vec<_>>();
        accepted.sort();
        accepted.dedup();
        if accepted.is_empty() {
            self.clear_pending_cenc_key();
            return false;
        }
        *lock_unpoison(&self.pending_cenc_key) = Some(PendingCencKey {
            source_urls: accepted,
            key,
        });
        true
    }

    pub(crate) fn clear_pending_cenc_key(&self) {
        let _ = lock_unpoison(&self.pending_cenc_key).take();
    }

    fn take_pending_cenc_key(
        &self,
        upstream_url: &str,
    ) -> Result<Option<Zeroizing<[u8; 16]>>, MediaProxyError> {
        let Some(pending) = lock_unpoison(&self.pending_cenc_key).take() else {
            return Ok(None);
        };
        if pending.source_urls.iter().any(|url| url == upstream_url) {
            Ok(Some(pending.key))
        } else {
            Err(MediaProxyError::CencKeyMismatch)
        }
    }

    pub(crate) fn start(
        &self,
        upstream_url: &str,
        host: Arc<super::host::CallbackHost>,
        timeout_ms: Arc<AtomicU64>,
    ) -> Result<MediaProxyInfo, MediaProxyError> {
        if !valid_upstream_https_url(upstream_url) {
            return Err(MediaProxyError::InvalidUrl);
        }
        let mut state = lock_unpoison(&self.session);
        if let Some(session) = state.as_ref() {
            if session
                .worker
                .as_ref()
                .is_none_or(|worker| !worker.is_finished())
            {
                return Err(MediaProxyError::AlreadyRunning);
            }
        }
        if let Some(stale) = state.take() {
            stale.stop.store(true, Ordering::Release);
            stale.runtime.cancel_all();
            if let Some(worker) = stale.worker {
                let _ = worker.join();
            }
        }

        // A prepared key is one-shot and URL-bound. A mismatched start consumes
        // and zeroizes it rather than leaving stale sensitive material armed.
        let cenc_key = self.take_pending_cenc_key(upstream_url)?;

        let address: SocketAddr = "127.0.0.1:0"
            .parse()
            .map_err(|_| MediaProxyError::Startup)?;
        let server = Arc::new(
            RpcServer::bind(address, RpcServerOptions::default())
                .map_err(|_| MediaProxyError::Startup)?,
        );
        let local_address = server.local_addr().map_err(|_| MediaProxyError::Startup)?;
        let capability = server.capability_for_native_host();
        let local_url = format!("http://{local_address}/v1/media/{MEDIA_ID}");
        let runtime =
            Runtime::new(RuntimeLimits::default(), 8).map_err(|_| MediaProxyError::Startup)?;
        let stop = Arc::new(AtomicBool::new(false));
        let worker_server = Arc::clone(&server);
        let worker_runtime = runtime.clone();
        let worker_stop = Arc::clone(&stop);
        let source: Arc<dyn MediaSource> = Arc::new(HostMediaSource {
            transport: Arc::new(super::host::CallbackRoundTripper::new(
                Some(host),
                Arc::clone(&timeout_ms),
            )),
            upstream_url: upstream_url.to_owned(),
            timeout_ms,
            cenc_key,
        });
        let worker = thread::Builder::new()
            .name("bxg-media-proxy".to_owned())
            .spawn(move || worker_server.serve_until(worker_runtime, source, &worker_stop))
            .map_err(|_| MediaProxyError::Startup)?;
        *state = Some(ProxySession {
            stop,
            runtime,
            worker: Some(worker),
        });
        Ok(MediaProxyInfo {
            url: local_url,
            capability,
        })
    }

    /// Requests prompt stop and never waits on a host callback that has not drained.
    pub(crate) fn stop(&self) -> bool {
        let session = lock_unpoison(&self.session).take();
        self.clear_pending_cenc_key();
        let Some(session) = session else {
            return false;
        };
        session.stop.store(true, Ordering::Release);
        session.runtime.cancel_all();
        if let Some(worker) = session.worker {
            if worker.is_finished() {
                let _ = worker.join();
            }
            // Dropping a live JoinHandle detaches it; a blocked foreign callback
            // cannot violate the outer client's close deadline.
        }
        true
    }

    pub(crate) fn is_active(&self) -> bool {
        let mut state = lock_unpoison(&self.session);
        let finished = state
            .as_ref()
            .and_then(|session| session.worker.as_ref())
            .is_some_and(JoinHandle::is_finished);
        if finished {
            if let Some(session) = state.take() {
                session.stop.store(true, Ordering::Release);
                session.runtime.cancel_all();
                if let Some(worker) = session.worker {
                    let _ = worker.join();
                }
            }
            false
        } else {
            state.is_some()
        }
    }
}

fn lock_unpoison<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    match lock.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

struct HostMediaSource {
    transport: Arc<super::host::CallbackRoundTripper>,
    upstream_url: String,
    timeout_ms: Arc<AtomicU64>,
    cenc_key: Option<Zeroizing<[u8; 16]>>,
}

impl HostMediaSource {
    fn exchange(
        &self,
        method: &str,
        range: Option<(u64, u64)>,
        context: &OperationContext,
        max_body: usize,
    ) -> Result<HttpResponse, RpcError> {
        let cancellation = context.cancellation_token();
        if cancellation.is_cancelled() {
            return Err(RpcError::Cancelled);
        }
        let mut headers = vec![("Accept-Encoding".to_owned(), "identity".to_owned())];
        if let Some((start, end)) = range {
            headers.push(("Range".to_owned(), format!("bytes={start}-{end}")));
        }
        let request = HttpRequest {
            method: method.to_owned(),
            url: self.upstream_url.clone(),
            headers,
            body: None,
            signed: false,
        };
        let timeout_ms = self
            .timeout_ms
            .load(Ordering::Acquire)
            .clamp(1, MAX_TIMEOUT_MS);
        let limits = TransportLimits {
            request_timeout_ms: timeout_ms,
            max_response_body_bytes: max_body.max(1),
            max_request_body_bytes: 1024,
            max_concurrent_requests: 1,
            max_redirects: 0,
        };
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let response = self
            .transport
            .round_trip(&request, cancellation, deadline, limits)
            .map_err(|_| RpcError::Io(io::Error::other("upstream media exchange failed")))?;
        if cancellation.is_cancelled() {
            return Err(RpcError::Cancelled);
        }
        if response.final_url != request.url || response.body.len() > max_body {
            return Err(RpcError::InvalidRequest);
        }
        Ok(response)
    }
}

impl MediaSource for HostMediaSource {
    fn open(&self, media_id: &str, context: &OperationContext) -> Result<MediaHandle, RpcError> {
        if media_id != MEDIA_ID {
            return Err(RpcError::NotFound);
        }
        let response = self.exchange("HEAD", None, context, MAX_HEAD_BODY_BYTES)?;
        let (length, content_type) = if response.status == 200 && response.body.is_empty() {
            let length = single_header(&response.headers, "content-length")?
                .and_then(|value| value.trim().parse::<u64>().ok())
                .ok_or(RpcError::InvalidRequest)?;
            let content_type = media_content_type(&response.headers)?;
            (length, content_type)
        } else if matches!(response.status, 405 | 501) {
            let probe = self.exchange("GET", Some((0, 0)), context, 1)?;
            let (start, end, length) =
                parse_content_range(single_header(&probe.headers, "content-range")?)?;
            if probe.status != 206 || start != 0 || end != 0 || probe.body.len() != 1 {
                return Err(RpcError::InvalidRequest);
            }
            (length, media_content_type(&probe.headers)?)
        } else {
            return Err(RpcError::InvalidRequest);
        };
        if length == 0 || length > MAX_MEDIA_BYTES {
            return Err(RpcError::InvalidRequest);
        }
        let range_reader = HostRangeReader {
            transport: Arc::clone(&self.transport),
            upstream_url: self.upstream_url.clone(),
            timeout_ms: Arc::clone(&self.timeout_ms),
            cancellation: context.cancellation_token().clone(),
            length,
            position: 0,
        };
        let reader = match self.cenc_key.as_ref() {
            Some(key) => ProxyMediaReader::Cenc(Box::new(
                CencMp4Reader::new(range_reader, &**key).map_err(|_| RpcError::InvalidRequest)?,
            )),
            None => ProxyMediaReader::Range(range_reader),
        };
        Ok(MediaHandle {
            reader: Box::new(reader),
            length,
            content_type,
        })
    }
}

enum ProxyMediaReader<R> {
    Range(R),
    Cenc(Box<CencMp4Reader<R>>),
}

impl<R: Read + Seek> Read for ProxyMediaReader<R> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Range(reader) => reader.read(output),
            Self::Cenc(reader) => reader.read(output),
        }
    }
}

impl<R: Read + Seek> Seek for ProxyMediaReader<R> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        match self {
            Self::Range(reader) => reader.seek(from),
            Self::Cenc(reader) => reader.seek(from),
        }
    }
}

struct HostRangeReader {
    transport: Arc<super::host::CallbackRoundTripper>,
    upstream_url: String,
    timeout_ms: Arc<AtomicU64>,
    cancellation: CancellationToken,
    length: u64,
    position: u64,
}

impl HostRangeReader {
    fn fetch(&self, start: u64, end: u64) -> io::Result<Vec<u8>> {
        if self.cancellation.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "media request cancelled",
            ));
        }
        if start > end || end >= self.length || end - start + 1 > RANGE_CHUNK_BYTES as u64 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "media range is invalid",
            ));
        }
        let expected = usize::try_from(end - start + 1)
            .map_err(|_| io::Error::other("media range length is invalid"))?;
        let request = HttpRequest {
            method: "GET".to_owned(),
            url: self.upstream_url.clone(),
            headers: vec![
                ("Accept-Encoding".to_owned(), "identity".to_owned()),
                ("Range".to_owned(), format!("bytes={start}-{end}")),
            ],
            body: None,
            signed: false,
        };
        let timeout_ms = self
            .timeout_ms
            .load(Ordering::Acquire)
            .clamp(1, MAX_TIMEOUT_MS);
        let limits = TransportLimits {
            request_timeout_ms: timeout_ms,
            max_response_body_bytes: expected.max(1),
            max_request_body_bytes: 1024,
            max_concurrent_requests: 1,
            max_redirects: 0,
        };
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let response = self
            .transport
            .round_trip(&request, &self.cancellation, deadline, limits)
            .map_err(|_| io::Error::other("upstream media range failed"))?;
        if self.cancellation.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "media request cancelled",
            ));
        }
        if response.final_url != request.url || response.body.len() != expected {
            return Err(io::Error::other(
                "upstream media range length or redirect mismatch",
            ));
        }
        match response.status {
            206 => {
                let actual = parse_content_range(
                    single_header(&response.headers, "content-range")
                        .map_err(|_| io::Error::other("invalid upstream Content-Range"))?,
                )
                .map_err(|_| io::Error::other("invalid upstream Content-Range"))?;
                if actual != (start, end, self.length) {
                    return Err(io::Error::other("upstream Content-Range mismatch"));
                }
            }
            200 if start == 0
                && end + 1 == self.length
                && response.body.len() as u64 == self.length => {}
            _ => return Err(io::Error::other("upstream did not honor byte range")),
        }
        if let Some(declared) = single_header(&response.headers, "content-length")
            .map_err(|_| io::Error::other("invalid upstream Content-Length"))?
        {
            if declared.trim().parse::<usize>().ok() != Some(expected) {
                return Err(io::Error::other("upstream Content-Length mismatch"));
            }
        }
        Ok(response.body)
    }
}

impl Read for HostRangeReader {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() || self.position >= self.length {
            return Ok(0);
        }
        let available = usize::try_from(self.length - self.position).unwrap_or(usize::MAX);
        let count = output.len().min(RANGE_CHUNK_BYTES).min(available);
        let end = self
            .position
            .checked_add(count as u64)
            .and_then(|next| next.checked_sub(1))
            .ok_or_else(|| io::Error::other("media range overflow"))?;
        let bytes = self.fetch(self.position, end)?;
        output[..bytes.len()].copy_from_slice(&bytes);
        self.position = self
            .position
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| io::Error::other("media position overflow"))?;
        Ok(bytes.len())
    }
}

impl Seek for HostRangeReader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let target = match from {
            SeekFrom::Start(value) => i128::from(value),
            SeekFrom::Current(delta) => i128::from(self.position) + i128::from(delta),
            SeekFrom::End(delta) => i128::from(self.length) + i128::from(delta),
        };
        if target < 0 || target > i128::from(self.length) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "media seek out of bounds",
            ));
        }
        self.position = u64::try_from(target)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "media seek out of bounds"))?;
        Ok(self.position)
    }
}

fn single_header<'a>(
    headers: &'a [(String, String)],
    name: &str,
) -> Result<Option<&'a str>, RpcError> {
    let mut found = None;
    for (header_name, value) in headers {
        if header_name.eq_ignore_ascii_case(name) {
            if found.is_some() {
                return Err(RpcError::InvalidRequest);
            }
            found = Some(value.as_str());
        }
    }
    Ok(found)
}

fn media_content_type(headers: &[(String, String)]) -> Result<String, RpcError> {
    Ok(single_header(headers, "content-type")?
        .filter(|value| {
            !value.is_empty() && value.len() <= 256 && !value.chars().any(char::is_control)
        })
        .unwrap_or("application/octet-stream")
        .to_owned())
}

fn parse_content_range(value: Option<&str>) -> Result<(u64, u64, u64), RpcError> {
    let value = value.ok_or(RpcError::InvalidRequest)?.trim();
    let bounds = value
        .strip_prefix("bytes ")
        .ok_or(RpcError::InvalidRequest)?;
    let (range, total) = bounds.split_once('/').ok_or(RpcError::InvalidRequest)?;
    let (start, end) = range.split_once('-').ok_or(RpcError::InvalidRequest)?;
    let start = start.parse::<u64>().map_err(|_| RpcError::InvalidRequest)?;
    let end = end.parse::<u64>().map_err(|_| RpcError::InvalidRequest)?;
    let total = total.parse::<u64>().map_err(|_| RpcError::InvalidRequest)?;
    if start > end || end >= total {
        return Err(RpcError::InvalidRequest);
    }
    Ok((start, end, total))
}

fn valid_upstream_https_url(url: &str) -> bool {
    if url.len() < 9
        || url.len() > MAX_URL_BYTES
        || !url.starts_with("https://")
        || url
            .bytes()
            .any(|byte| byte <= 0x20 || byte == 0x7f || byte == b'\\' || byte == b'#')
    {
        return false;
    }
    let remainder = &url[8..];
    let authority_end = remainder.find(['/', '?']).unwrap_or(remainder.len());
    let authority = &remainder[..authority_end];
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let (host, port) = if let Some(close) = authority.find(']') {
        if !authority.starts_with('[') || authority[1..close].parse::<Ipv6Addr>().is_err() {
            return false;
        }
        let host = &authority[1..close];
        let suffix = &authority[close + 1..];
        if suffix.is_empty() {
            (host, None)
        } else if let Some(port) = suffix.strip_prefix(':') {
            (host, Some(port))
        } else {
            return false;
        }
    } else if authority.contains('[') || authority.contains(']') {
        return false;
    } else if let Some((host, port)) = authority.rsplit_once(':') {
        if port.is_empty() || !port.bytes().all(|byte| byte.is_ascii_digit()) {
            return false;
        }
        (host, Some(port))
    } else {
        (authority, None)
    };
    if host.is_empty()
        || port.is_some_and(|port| {
            port.parse::<u16>()
                .ok()
                .filter(|value| *value != 0)
                .is_none()
        })
    {
        return false;
    }
    if host.parse::<IpAddr>().is_ok() {
        return true;
    }
    host.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && label.as_bytes()[0].is_ascii_alphanumeric()
            && label.as_bytes()[label.len() - 1].is_ascii_alphanumeric()
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{
        MediaProxyError, MediaProxyManager, parse_content_range, valid_upstream_https_url,
    };
    use zeroize::Zeroizing;

    #[test]
    fn upstream_url_policy_rejects_credentials_fragments_and_non_https() {
        assert!(valid_upstream_https_url(
            "https://media.example.invalid/path.mp4?token=synthetic"
        ));
        assert!(valid_upstream_https_url("https://[2001:db8::1]:443/media"));
        for invalid in [
            "http://media.example.invalid/path.mp4",
            "***media.example.invalid/video",
            "https://user:pass@media.example.invalid/video",
            "https://media.example.invalid/video#fragment",
            "https://bad host/video",
            "https://media.example.invalid:0/video",
        ] {
            assert!(!valid_upstream_https_url(invalid), "{invalid}");
        }
    }

    #[test]
    fn prepared_cenc_key_is_one_shot_and_bound_to_the_selected_url() {
        let manager = MediaProxyManager::default();
        assert!(manager.prepare_cenc_key(
            vec!["https://media.example.invalid/a.mp4?token=one".to_owned()],
            Zeroizing::new([0x5a; 16]),
        ));
        let key = manager
            .take_pending_cenc_key("https://media.example.invalid/a.mp4?token=one")
            .unwrap()
            .unwrap();
        assert_eq!(*key, [0x5a; 16]);
        assert!(
            manager
                .take_pending_cenc_key("https://media.example.invalid/a.mp4?token=one")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn cenc_key_mismatch_consumes_the_key_instead_of_falling_back_to_raw_bytes() {
        let manager = MediaProxyManager::default();
        assert!(manager.prepare_cenc_key(
            vec!["https://media.example.invalid/selected.mp4".to_owned()],
            Zeroizing::new([0x33; 16]),
        ));
        assert!(matches!(
            manager.take_pending_cenc_key("https://media.example.invalid/other.mp4"),
            Err(MediaProxyError::CencKeyMismatch)
        ));
        assert!(
            manager
                .take_pending_cenc_key("https://media.example.invalid/selected.mp4")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn content_range_parser_checks_bounds() {
        assert_eq!(
            parse_content_range(Some("bytes 3-8/9")).ok(),
            Some((3, 8, 9))
        );
        assert!(parse_content_range(Some("bytes 9-10/10")).is_err());
        assert!(parse_content_range(Some("bytes 0-1/*")).is_err());
    }
}
