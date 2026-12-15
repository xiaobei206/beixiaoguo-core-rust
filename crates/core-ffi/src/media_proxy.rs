//! Opt-in loopback media proxy backed by bounded host HTTP Range requests.
//!
//! The listener is loopback-only, follows no redirects, stores no media on disk,
//! and returns its bearer capability only to the native caller that starts it.

use std::collections::{HashMap, VecDeque};
use std::io::{self, Read, Seek, SeekFrom};
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use core_media::mp4_cenc_stream::{CencMp4Index, CencMp4Reader};
use core_runtime::protocol::{
    CancellationToken, HttpRequest, HttpResponse, RoundTripper, TransportLimits,
};
use core_runtime::{OperationContext, Runtime, RuntimeLimits};
use rpc_http::{MediaHandle, MediaMetadata, MediaSource, RpcError, RpcServer, RpcServerOptions};
use serde_json::{Value, json};
use zeroize::Zeroizing;

const MEDIA_ID: &str = "stream";
const MAX_URL_BYTES: usize = 8192;
const MAX_MEDIA_BYTES: u64 = 64 * 1024 * 1024 * 1024;
const RANGE_CHUNK_BYTES: usize = 64 * 1024;
const MAX_HEAD_BODY_BYTES: usize = 4096;
const MAX_TIMEOUT_MS: u64 = 300_000;
const MAX_CACHED_CENC_KEYS: usize = 32;
const MAX_METADATA_RANGE_CACHE_BYTES: usize = 2 * 1024 * 1024;
const MAX_METADATA_RANGE_CACHE_END: u64 = 2 * 1024 * 1024;

#[derive(Default)]
struct RangeCache {
    entries: HashMap<(u64, u64), Vec<u8>>,
    order: VecDeque<(u64, u64)>,
    bytes: usize,
    hits: u64,
    partial_hits: u64,
    misses: u64,
    covered_bytes: u64,
}

impl RangeCache {
    /// Copies all cached bytes that overlap the requested interval. Missing bytes
    /// are marked false so the caller can fetch only the uncovered gaps.
    fn get_overlapping(&mut self, start: u64, end: u64) -> (Vec<u8>, Vec<bool>) {
        let length =
            usize::try_from(end.saturating_sub(start).saturating_add(1)).unwrap_or_default();
        let mut output = vec![0u8; length];
        let mut covered = vec![false; length];
        let keys = self.order.iter().copied().collect::<Vec<_>>();
        let mut touched = Vec::new();

        for key in keys {
            if key.0 > end || key.1 < start {
                continue;
            }
            let Some(value) = self.entries.get(&key) else {
                continue;
            };
            let overlap_start = key.0.max(start);
            let overlap_end = key.1.min(end);
            for absolute in overlap_start..=overlap_end {
                let Some(target) = usize::try_from(absolute - start).ok() else {
                    continue;
                };
                let Some(source) = usize::try_from(absolute - key.0).ok() else {
                    continue;
                };
                if target < covered.len() && source < value.len() && !covered[target] {
                    output[target] = value[source];
                    covered[target] = true;
                }
            }
            touched.push(key);
        }

        for key in touched {
            self.order.retain(|candidate| *candidate != key);
            self.order.push_back(key);
        }

        let covered_count = covered.iter().filter(|item| **item).count();
        self.covered_bytes = self.covered_bytes.saturating_add(covered_count as u64);
        if covered_count == length {
            self.hits = self.hits.saturating_add(1);
        } else if covered_count > 0 {
            self.partial_hits = self.partial_hits.saturating_add(1);
        } else {
            self.misses = self.misses.saturating_add(1);
        }
        (output, covered)
    }

    fn insert(&mut self, start: u64, end: u64, value: Vec<u8>) {
        let expected = end.saturating_sub(start).saturating_add(1);
        if start > end
            || end >= MAX_METADATA_RANGE_CACHE_END
            || expected != value.len() as u64
            || value.len() > RANGE_CHUNK_BYTES
            || value.len() > MAX_METADATA_RANGE_CACHE_BYTES
        {
            return;
        }
        let key = (start, end);
        if let Some(old) = self.entries.remove(&key) {
            self.bytes = self.bytes.saturating_sub(old.len());
            self.order.retain(|candidate| *candidate != key);
        }
        while self.bytes.saturating_add(value.len()) > MAX_METADATA_RANGE_CACHE_BYTES {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(old) = self.entries.remove(&oldest) {
                self.bytes = self.bytes.saturating_sub(old.len());
            }
        }
        self.bytes = self.bytes.saturating_add(value.len());
        self.entries.insert(key, value);
        self.order.push_back(key);
    }
}

#[derive(Clone, Debug, Default)]
struct ProxyDiagnosticState {
    stage: String,
    last_error: String,
    source_length: u64,
    content_type: String,
    cenc_key_registered: bool,
    cenc_index_ready: bool,
    sample_count: usize,
    subsample_count: usize,
    clear_bytes: u64,
    encrypted_bytes: u64,
    max_sample_size: u64,
    max_subsamples_per_sample: usize,
    metadata_patch_count: usize,
    first_sample_offset: Option<u64>,
    first_sample_size: Option<u64>,
    last_range_start: Option<u64>,
    last_range_end: Option<u64>,
}

#[derive(Debug)]
pub(crate) enum MediaProxyError {
    InvalidUrl,
    AlreadyRunning,
    Startup,
}
impl MediaProxyError {
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::InvalidUrl => "invalid_argument",
            Self::AlreadyRunning => "already_running",
            Self::Startup => "media_proxy_start_failed",
        }
    }
    pub(crate) fn message(&self) -> &'static str {
        match self {
            Self::InvalidUrl => {
                "Media proxy requires a valid HTTPS URL without user-info or a fragment."
            }
            Self::AlreadyRunning => "A media proxy is already active for this client.",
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
    cenc_keys: Mutex<VecDeque<CencKeyEntry>>,
    diagnostics: Arc<Mutex<ProxyDiagnosticState>>,
    range_cache: Arc<Mutex<RangeCache>>,
}

struct CencKeyEntry {
    url: String,
    key: Zeroizing<[u8; 16]>,
}
struct ProxySession {
    stop: Arc<AtomicBool>,
    runtime: Runtime,
    worker: Option<JoinHandle<Result<(), RpcError>>>,
}

impl MediaProxyManager {
    /// Registers CENC keys against validated URLs without replacing unrelated streams.
    /// The cache is bounded and never exposes key material outside this native component.
    pub(crate) fn register_cenc_key(
        &self,
        source_urls: Vec<String>,
        key: Zeroizing<[u8; 16]>,
    ) -> usize {
        let mut accepted = source_urls
            .into_iter()
            .filter(|url| valid_upstream_https_url(url))
            .collect::<Vec<_>>();
        accepted.sort();
        accepted.dedup();
        if accepted.is_empty() {
            return 0;
        }
        let mut cache = lock_unpoison(&self.cenc_keys);
        for url in &accepted {
            if let Some(pos) = cache.iter().position(|entry| entry.url == *url) {
                cache.remove(pos);
            }
            cache.push_back(CencKeyEntry {
                url: url.clone(),
                key: key.clone(),
            });
            while cache.len() > MAX_CACHED_CENC_KEYS {
                cache.pop_front();
            }
        }
        accepted.len()
    }

    /// Clears all retained CENC keys during client shutdown.
    pub(crate) fn clear_all_cenc_keys(&self) {
        lock_unpoison(&self.cenc_keys).clear();
    }

    fn resolve_cenc_key(&self, upstream_url: &str) -> Option<Zeroizing<[u8; 16]>> {
        let mut cache = lock_unpoison(&self.cenc_keys);
        let pos = cache.iter().position(|entry| entry.url == upstream_url)?;
        let entry = cache.remove(pos)?;
        let key = entry.key.clone();
        cache.push_back(entry);
        Some(key)
    }

    pub(crate) fn has_cenc_key_for_url(&self, upstream_url: &str) -> bool {
        lock_unpoison(&self.cenc_keys)
            .iter()
            .any(|entry| entry.url == upstream_url)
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

        // Keep the key URL-bound to this playback's primary + backup URLs so a stop/restart
        // can retry the backup without silently feeding ciphertext through the raw reader.
        let cenc_key = self.resolve_cenc_key(upstream_url);
        *lock_unpoison(&self.diagnostics) = ProxyDiagnosticState {
            stage: "proxy_start".to_owned(),
            cenc_key_registered: cenc_key.is_some(),
            ..ProxyDiagnosticState::default()
        };
        *lock_unpoison(&self.range_cache) = RangeCache::default();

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
            init_lock: Mutex::new(()),
            cached: Mutex::new(None),
            diagnostics: Arc::clone(&self.diagnostics),
            range_cache: Arc::clone(&self.range_cache),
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

    pub(crate) fn diagnostics_json(&self) -> Value {
        let diagnostic = lock_unpoison(&self.diagnostics).clone();
        let cache = lock_unpoison(&self.range_cache);
        json!({
            "stage": diagnostic.stage,
            "last_error": diagnostic.last_error,
            "source_length_bytes": diagnostic.source_length,
            "content_type": diagnostic.content_type,
            "cenc_key_registered": diagnostic.cenc_key_registered,
            "cenc_index_ready": diagnostic.cenc_index_ready,
            "sample_count": diagnostic.sample_count,
            "subsample_count": diagnostic.subsample_count,
            "clear_bytes": diagnostic.clear_bytes,
            "encrypted_bytes": diagnostic.encrypted_bytes,
            "max_sample_size": diagnostic.max_sample_size,
            "max_subsamples_per_sample": diagnostic.max_subsamples_per_sample,
            "metadata_patch_count": diagnostic.metadata_patch_count,
            "first_sample_offset": diagnostic.first_sample_offset,
            "first_sample_size": diagnostic.first_sample_size,
            "last_range_start": diagnostic.last_range_start,
            "last_range_end": diagnostic.last_range_end,
            "range_cache": {
                "hits": cache.hits,
                "partial_hits": cache.partial_hits,
                "misses": cache.misses,
                "covered_bytes": cache.covered_bytes,
                "cached_bytes": cache.bytes,
                "entry_count": cache.entries.len(),
                "limit_bytes": MAX_METADATA_RANGE_CACHE_BYTES
            }
        })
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

#[derive(Clone)]
struct CachedMediaMetadata {
    resolved_url: String,
    length: u64,
    content_type: String,
    cenc_index: Option<Arc<CencMp4Index>>,
    index_probed: bool,
}

struct HostMediaSource {
    transport: Arc<super::host::CallbackRoundTripper>,
    upstream_url: String,
    timeout_ms: Arc<AtomicU64>,
    cenc_key: Option<Zeroizing<[u8; 16]>>,
    init_lock: Mutex<()>,
    cached: Mutex<Option<CachedMediaMetadata>>,
    diagnostics: Arc<Mutex<ProxyDiagnosticState>>,
    range_cache: Arc<Mutex<RangeCache>>,
}

fn is_mp4_media(metadata: &CachedMediaMetadata) -> bool {
    let content_type = metadata.content_type.split(';').next().unwrap_or("").trim();
    content_type.eq_ignore_ascii_case("video/mp4")
        || content_type.eq_ignore_ascii_case("application/mp4")
        || metadata
            .resolved_url
            .split('?')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .ends_with(".mp4")
}

impl HostMediaSource {
    fn probe_metadata(&self, context: &OperationContext) -> Result<CachedMediaMetadata, RpcError> {
        if let Some(existing) = lock_unpoison(&self.cached).clone() {
            return Ok(existing);
        }
        let _init = lock_unpoison(&self.init_lock);
        if let Some(existing) = lock_unpoison(&self.cached).clone() {
            return Ok(existing);
        }
        let cancellation = context.cancellation_token();
        let head = exchange_following_https_redirects(
            &self.transport,
            &self.upstream_url,
            "HEAD",
            None,
            cancellation,
            &self.timeout_ms,
            MAX_HEAD_BODY_BYTES,
        );
        let probed = match head {
            Ok((response, resolved_url)) if response.status == 200 && response.body.is_empty() => {
                match single_header(&response.headers, "content-length")?
                    .and_then(|value| value.trim().parse::<u64>().ok())
                {
                    Some(length) if length > 0 && length <= MAX_MEDIA_BYTES => {
                        Some((resolved_url, length, media_content_type(&response.headers)?))
                    }
                    _ => None,
                }
            }
            Err(RpcError::Cancelled) => return Err(RpcError::Cancelled),
            _ => None,
        };
        let (resolved_url, length, content_type) = match probed {
            Some(value) => value,
            None => {
                // Signed CDNs may reject HEAD or omit Content-Length.
                let (response, resolved_url) = exchange_following_https_redirects(
                    &self.transport,
                    &self.upstream_url,
                    "GET",
                    Some((0, 0)),
                    cancellation,
                    &self.timeout_ms,
                    1,
                )?;
                let content_type = media_content_type(&response.headers)?;
                let length = if response.status == 206 {
                    let (start, end, total) =
                        parse_content_range(single_header(&response.headers, "content-range")?)?;
                    if start != 0 || end != 0 || response.body.len() != 1 {
                        return Err(RpcError::InvalidRequest);
                    }
                    total
                } else if response.status == 200 && response.body.len() == 1 {
                    let declared = single_header(&response.headers, "content-length")?
                        .and_then(|value| value.trim().parse::<u64>().ok());
                    if declared != Some(1) {
                        return Err(RpcError::InvalidRequest);
                    }
                    1
                } else {
                    return Err(RpcError::InvalidRequest);
                };
                (resolved_url, length, content_type)
            }
        };
        if length == 0 || length > MAX_MEDIA_BYTES {
            return Err(RpcError::InvalidRequest);
        }
        let result = CachedMediaMetadata {
            resolved_url,
            length,
            content_type,
            cenc_index: None,
            index_probed: false,
        };
        {
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "metadata_ready".to_owned();
            diagnostic.source_length = result.length;
            diagnostic.content_type = result.content_type.clone();
            diagnostic.last_error.clear();
        }
        *lock_unpoison(&self.cached) = Some(result.clone());
        Ok(result)
    }

    fn probe_and_index(&self, context: &OperationContext) -> Result<CachedMediaMetadata, RpcError> {
        let mut metadata = self.probe_metadata(context)?;
        if metadata.cenc_index.is_some() || metadata.index_probed {
            return Ok(metadata);
        }
        let has_cenc_key = self.cenc_key.is_some();
        let _init = lock_unpoison(&self.init_lock);
        metadata = lock_unpoison(&self.cached)
            .clone()
            .ok_or(RpcError::InvalidRequest)?;
        if metadata.cenc_index.is_some() || metadata.index_probed {
            return Ok(metadata);
        }
        if !has_cenc_key && !is_mp4_media(&metadata) {
            metadata.index_probed = true;
            *lock_unpoison(&self.cached) = Some(metadata.clone());
            return Ok(metadata);
        }

        {
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = if has_cenc_key {
                "cenc_index_start"
            } else {
                "clear_mp4_index_start"
            }
            .to_owned();
            diagnostic.cenc_key_registered = has_cenc_key;
            diagnostic.source_length = metadata.length;
            diagnostic.content_type = metadata.content_type.clone();
            diagnostic.last_error.clear();
        }
        let probe_reader = HostRangeReader {
            transport: Arc::clone(&self.transport),
            upstream_url: metadata.resolved_url.clone(),
            timeout_ms: Arc::clone(&self.timeout_ms),
            cancellation: context.cancellation_token().clone(),
            length: metadata.length,
            position: 0,
            range_cache: Arc::clone(&self.range_cache),
            diagnostics: Arc::clone(&self.diagnostics),
        };
        let built = if has_cenc_key {
            CencMp4Index::build(probe_reader)
        } else {
            CencMp4Index::build_for_media(probe_reader)
        };
        let index = match built {
            Ok(index) => Arc::new(index),
            Err(error) if !has_cenc_key => {
                let mut diagnostic = lock_unpoison(&self.diagnostics);
                diagnostic.stage = "mp4_index_failed_without_key".to_owned();
                diagnostic.last_error = format!("mp4_index_failed_without_key: {error}");
                return Err(RpcError::InvalidRequest);
            }
            Err(error) => {
                let mut diagnostic = lock_unpoison(&self.diagnostics);
                diagnostic.stage = "cenc_index_failed".to_owned();
                diagnostic.last_error = error.to_string();
                return Err(RpcError::InvalidRequest);
            }
        };
        if index.len() != metadata.length {
            if has_cenc_key {
                let mut diagnostic = lock_unpoison(&self.diagnostics);
                diagnostic.stage = "cenc_index_length_mismatch".to_owned();
                diagnostic.last_error = format!(
                    "index_length={} metadata_length={}",
                    index.len(),
                    metadata.length
                );
                return Err(RpcError::InvalidRequest);
            }
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "mp4_index_length_mismatch".to_owned();
            diagnostic.last_error = format!(
                "index_length={} metadata_length={}",
                index.len(),
                metadata.length
            );
            return Err(RpcError::InvalidRequest);
        }
        if !has_cenc_key && (index.has_encrypted_samples() || index.has_protected_tracks()) {
            let summary = index.diagnostic_summary();
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "protected_media_missing_key".to_owned();
            diagnostic.last_error = "protected_mp4_detected_without_registered_cenc_key".to_owned();
            diagnostic.sample_count = summary.sample_count;
            diagnostic.subsample_count = summary.subsample_count;
            diagnostic.clear_bytes = summary.clear_bytes;
            diagnostic.encrypted_bytes = summary.encrypted_bytes;
            diagnostic.max_sample_size = summary.max_sample_size;
            diagnostic.max_subsamples_per_sample = summary.max_subsamples_per_sample;
            diagnostic.metadata_patch_count = summary.metadata_patch_count;
            diagnostic.first_sample_offset = summary.first_sample_offset;
            diagnostic.first_sample_size = summary.first_sample_size;
            return Err(RpcError::InvalidRequest);
        }
        let summary = index.diagnostic_summary();
        {
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "cenc_index_ready".to_owned();
            diagnostic.cenc_index_ready = true;
            diagnostic.sample_count = summary.sample_count;
            diagnostic.subsample_count = summary.subsample_count;
            diagnostic.clear_bytes = summary.clear_bytes;
            diagnostic.encrypted_bytes = summary.encrypted_bytes;
            diagnostic.max_sample_size = summary.max_sample_size;
            diagnostic.max_subsamples_per_sample = summary.max_subsamples_per_sample;
            diagnostic.metadata_patch_count = summary.metadata_patch_count;
            diagnostic.first_sample_offset = summary.first_sample_offset;
            diagnostic.first_sample_size = summary.first_sample_size;
        }
        metadata.cenc_index = Some(index);
        metadata.index_probed = true;
        *lock_unpoison(&self.cached) = Some(metadata.clone());
        Ok(metadata)
    }
}

impl MediaSource for HostMediaSource {
    fn metadata(
        &self,
        media_id: &str,
        context: &OperationContext,
    ) -> Result<MediaMetadata, RpcError> {
        if media_id != MEDIA_ID {
            return Err(RpcError::NotFound);
        }
        let metadata = self.probe_metadata(context)?;
        Ok(MediaMetadata {
            length: metadata.length,
            content_type: metadata.content_type,
        })
    }

    fn open(&self, media_id: &str, context: &OperationContext) -> Result<MediaHandle, RpcError> {
        if media_id != MEDIA_ID {
            return Err(RpcError::NotFound);
        }
        let metadata = self.probe_and_index(context)?;
        {
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "stream_open".to_owned();
            diagnostic.source_length = metadata.length;
            diagnostic.content_type = metadata.content_type.clone();
        }
        let range_reader = HostRangeReader {
            transport: Arc::clone(&self.transport),
            upstream_url: metadata.resolved_url.clone(),
            timeout_ms: Arc::clone(&self.timeout_ms),
            cancellation: context.cancellation_token().clone(),
            length: metadata.length,
            position: 0,
            range_cache: Arc::clone(&self.range_cache),
            diagnostics: Arc::clone(&self.diagnostics),
        };
        let is_mp4 = is_mp4_media(&metadata);
        let (reader, content_type) = match (self.cenc_key.as_ref(), metadata.cenc_index) {
            (Some(key), Some(index)) => {
                let content_type = if metadata.content_type == "application/octet-stream" {
                    "video/mp4".to_owned()
                } else {
                    metadata.content_type.clone()
                };
                (
                    ProxyMediaReader::Cenc(Box::new(CencMp4Reader::from_index(
                        range_reader,
                        index,
                        key,
                    ))),
                    content_type,
                )
            }
            (None, Some(index)) => {
                let content_type = if metadata.content_type == "application/octet-stream" {
                    "video/mp4".to_owned()
                } else {
                    metadata.content_type.clone()
                };
                let reader = CencMp4Reader::from_clear_index(range_reader, index)
                    .map_err(|_| RpcError::InvalidRequest)?;
                (ProxyMediaReader::Cenc(Box::new(reader)), content_type)
            }
            (None, None) if is_mp4 => {
                let mut diagnostic = lock_unpoison(&self.diagnostics);
                diagnostic.stage = "mp4_index_missing".to_owned();
                diagnostic.last_error =
                    "refusing_raw_mp4_stream_without_a_validated_index".to_owned();
                return Err(RpcError::InvalidRequest);
            }
            (None, None) => (
                ProxyMediaReader::Range(range_reader),
                metadata.content_type.clone(),
            ),
            _ => return Err(RpcError::InvalidRequest),
        };
        Ok(MediaHandle {
            reader: Box::new(reader),
            length: metadata.length,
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

fn exchange_following_https_redirects(
    transport: &super::host::CallbackRoundTripper,
    initial_url: &str,
    method: &str,
    range: Option<(u64, u64)>,
    cancellation: &CancellationToken,
    timeout_ms_atomic: &AtomicU64,
    max_body: usize,
) -> Result<(HttpResponse, String), RpcError> {
    let mut current_url = initial_url.to_owned();
    for hop in 0..=5 {
        if cancellation.is_cancelled() {
            return Err(RpcError::Cancelled);
        }
        let mut headers = vec![("Accept-Encoding".to_owned(), "identity".to_owned())];
        if let Some((start, end)) = range {
            headers.push(("Range".to_owned(), format!("bytes={start}-{end}")));
        }
        let request = HttpRequest {
            method: method.to_owned(),
            url: current_url.clone(),
            headers,
            body: None,
            signed: false,
        };
        let timeout_ms = timeout_ms_atomic
            .load(Ordering::Acquire)
            .clamp(1, MAX_TIMEOUT_MS);
        let limits = TransportLimits {
            request_timeout_ms: timeout_ms,
            max_response_body_bytes: max_body.max(MAX_HEAD_BODY_BYTES),
            max_request_body_bytes: 1024,
            max_concurrent_requests: 1,
            max_redirects: 0,
        };
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let response = transport
            .round_trip(&request, cancellation, deadline, limits)
            .map_err(|_| RpcError::Io(io::Error::other("upstream media exchange failed")))?;
        if cancellation.is_cancelled() {
            return Err(RpcError::Cancelled);
        }
        if response.final_url != request.url {
            return Err(RpcError::InvalidRequest);
        }
        if matches!(response.status, 301 | 302 | 303 | 307 | 308) {
            if hop == 5 {
                return Err(RpcError::InvalidRequest);
            }
            let location =
                single_header(&response.headers, "location")?.ok_or(RpcError::InvalidRequest)?;
            current_url =
                resolve_https_redirect(&current_url, location).ok_or(RpcError::InvalidRequest)?;
            continue;
        }
        if response.body.len() > max_body {
            return Err(RpcError::InvalidRequest);
        }
        return Ok((response, current_url));
    }
    Err(RpcError::InvalidRequest)
}

fn resolve_https_redirect(current_url: &str, location: &str) -> Option<String> {
    if location.is_empty()
        || location.len() > MAX_URL_BYTES
        || location
            .bytes()
            .any(|byte| byte <= 0x20 || byte == 0x7f || byte == b'\\' || byte == b'#')
    {
        return None;
    }

    let resolved = if location.starts_with("https://") {
        location.to_owned()
    } else if let Some(rest) = location.strip_prefix("//") {
        format!("https://{rest}")
    } else {
        // A colon in the first relative-path segment denotes a URI scheme, not a
        // relative filename. Never reinterpret http:, ftp:, javascript:, etc.
        let first_segment = location.split(['/', '?']).next().unwrap_or("");
        if first_segment.contains(':') {
            return None;
        }
        let rest = current_url.strip_prefix("https://")?;
        let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        let suffix = &rest[authority_end..];
        if location.starts_with('/') {
            format!("https://{authority}{location}")
        } else if location.starts_with('?') {
            let path = suffix.split('?').next().unwrap_or("");
            format!("https://{authority}{path}{location}")
        } else {
            let path = suffix.split('?').next().unwrap_or("");
            let directory = path
                .rsplit_once('/')
                .map(|(base, _)| format!("{base}/"))
                .unwrap_or_else(|| "/".to_owned());
            format!("https://{authority}{directory}{location}")
        }
    };
    let normalized = normalize_https_url_path(&resolved)?;
    valid_upstream_https_url(&normalized).then_some(normalized)
}

fn normalize_https_url_path(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let authority_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let suffix = &rest[authority_end..];
    if suffix.is_empty() || suffix.starts_with('?') {
        return Some(url.to_owned());
    }
    let (path, query) = suffix
        .split_once('?')
        .map_or((suffix, ""), |(path, query)| (path, query));
    if !path.starts_with('/') {
        return None;
    }

    let trailing_slash = path.ends_with('/') || path.ends_with("/.") || path.ends_with("/..");
    let mut segments: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            value => segments.push(value),
        }
    }
    let mut normalized_path = format!("/{}", segments.join("/"));
    if trailing_slash && !normalized_path.ends_with('/') {
        normalized_path.push('/');
    }
    if !query.is_empty() {
        Some(format!("https://{authority}{normalized_path}?{query}"))
    } else {
        Some(format!("https://{authority}{normalized_path}"))
    }
}

struct HostRangeReader {
    transport: Arc<super::host::CallbackRoundTripper>,
    upstream_url: String,
    timeout_ms: Arc<AtomicU64>,
    cancellation: CancellationToken,
    length: u64,
    position: u64,
    range_cache: Arc<Mutex<RangeCache>>,
    diagnostics: Arc<Mutex<ProxyDiagnosticState>>,
}

impl HostRangeReader {
    fn fetch(&self, start: u64, end: u64) -> io::Result<Vec<u8>> {
        if start > end || end >= self.length || end - start + 1 > RANGE_CHUNK_BYTES as u64 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "media range is invalid",
            ));
        }
        if self.cancellation.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "media request cancelled",
            ));
        }

        if end >= MAX_METADATA_RANGE_CACHE_END {
            return self.fetch_uncached(start, end);
        }

        let (mut output, covered) = lock_unpoison(&self.range_cache).get_overlapping(start, end);
        if covered.iter().all(|value| *value) {
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "range_cache_hit".to_owned();
            diagnostic.last_range_start = Some(start);
            diagnostic.last_range_end = Some(end);
            return Ok(output);
        }

        let mut offset = 0usize;
        while offset < covered.len() {
            if covered[offset] {
                offset += 1;
                continue;
            }
            let gap_start_offset = offset;
            while offset < covered.len() && !covered[offset] {
                offset += 1;
            }
            let gap_end_offset = offset - 1;
            let gap_start = start + gap_start_offset as u64;
            let gap_end = start + gap_end_offset as u64;
            let gap = self.fetch_uncached(gap_start, gap_end)?;
            let destination = &mut output[gap_start_offset..=gap_end_offset];
            destination.copy_from_slice(&gap);
            lock_unpoison(&self.range_cache).insert(gap_start, gap_end, gap);
        }
        Ok(output)
    }

    fn fetch_uncached(&self, start: u64, end: u64) -> io::Result<Vec<u8>> {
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
        {
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "fetch_range".to_owned();
            diagnostic.last_range_start = Some(start);
            diagnostic.last_range_end = Some(end);
        }
        let (response, _resolved_url) = exchange_following_https_redirects(
            &self.transport,
            &self.upstream_url,
            "GET",
            Some((start, end)),
            &self.cancellation,
            &self.timeout_ms,
            expected,
        )
        .map_err(|error| {
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "upstream_range_failed".to_owned();
            diagnostic.last_error = format!("upstream_range_failed: {error}");
            io::Error::other("upstream media range failed")
        })?;
        if self.cancellation.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "media request cancelled",
            ));
        }
        if response.body.len() != expected {
            lock_unpoison(&self.diagnostics).last_error =
                "upstream media range length mismatch".to_owned();
            return Err(io::Error::other("upstream media range length mismatch"));
        }
        match response.status {
            206 => {
                let actual = parse_content_range(
                    single_header(&response.headers, "content-range")
                        .map_err(|_| io::Error::other("invalid upstream Content-Range"))?,
                )
                .map_err(|_| io::Error::other("invalid upstream Content-Range"))?;
                if actual != (start, end, self.length) {
                    lock_unpoison(&self.diagnostics).last_error =
                        "upstream Content-Range mismatch".to_owned();
                    return Err(io::Error::other("upstream Content-Range mismatch"));
                }
            }
            200 if start == 0
                && end + 1 == self.length
                && response.body.len() as u64 == self.length => {}
            _ => {
                lock_unpoison(&self.diagnostics).last_error =
                    "upstream did not honor byte range".to_owned();
                return Err(io::Error::other("upstream did not honor byte range"));
            }
        }
        if let Some(declared) = single_header(&response.headers, "content-length")
            .map_err(|_| io::Error::other("invalid upstream Content-Length"))?
        {
            if declared.trim().parse::<usize>().ok() != Some(expected) {
                lock_unpoison(&self.diagnostics).last_error =
                    "upstream Content-Length mismatch".to_owned();
                return Err(io::Error::other("upstream Content-Length mismatch"));
            }
        }
        {
            let mut diagnostic = lock_unpoison(&self.diagnostics);
            diagnostic.stage = "range_received".to_owned();
            diagnostic.clear_bytes = diagnostic
                .clear_bytes
                .saturating_add(response.body.len() as u64);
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
    use super::{MediaProxyManager, parse_content_range, valid_upstream_https_url};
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
    fn cenc_key_cache_supports_multi_quality_backup_and_plaintext() {
        let manager = MediaProxyManager::default();
        assert_eq!(
            manager.register_cenc_key(
                vec![
                    "https://media.example.invalid/ep1_1080.mp4?token=one".to_owned(),
                    "https://media.example.invalid/ep1_1080_bak.mp4?token=two".to_owned(),
                ],
                Zeroizing::new([0x5a; 16]),
            ),
            2
        );
        assert_eq!(
            manager.register_cenc_key(
                vec!["https://media.example.invalid/ep1_720.mp4?token=three".to_owned()],
                Zeroizing::new([0x33; 16]),
            ),
            1
        );
        assert_eq!(
            *manager
                .resolve_cenc_key("https://media.example.invalid/ep1_1080_bak.mp4?token=two")
                .unwrap(),
            [0x5a; 16]
        );
        assert_eq!(
            *manager
                .resolve_cenc_key("https://media.example.invalid/ep1_720.mp4?token=three")
                .unwrap(),
            [0x33; 16]
        );
        assert!(
            manager
                .resolve_cenc_key("https://media.example.invalid/plain.mp4")
                .is_none()
        );
        manager.clear_all_cenc_keys();
        assert!(
            manager
                .resolve_cenc_key("https://media.example.invalid/ep1_720.mp4?token=three")
                .is_none()
        );
    }

    #[test]
    fn resolves_only_valid_https_redirect_targets() {
        assert_eq!(
            super::resolve_https_redirect(
                "https://media.example.invalid/a/video.mp4?token=x",
                "../backup.mp4"
            ),
            Some("https://media.example.invalid/backup.mp4".to_owned())
        );
        assert_eq!(
            super::resolve_https_redirect(
                "https://media.example.invalid/a/video.mp4",
                "http://other.invalid/file"
            ),
            None
        );
        assert_eq!(
            super::resolve_https_redirect(
                "https://media.example.invalid/a/video.mp4",
                "https://user@other.invalid/file"
            ),
            None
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

#[cfg(test)]
mod range_cache_tests {
    use super::{MAX_METADATA_RANGE_CACHE_BYTES, RangeCache};

    #[test]
    fn overlapping_metadata_ranges_reuse_coverage_and_cache_remains_bounded() {
        let mut cache = RangeCache::default();
        let bytes = (0..64 * 1024).map(|n| (n % 251) as u8).collect::<Vec<_>>();
        cache.insert(28, 65_563, bytes.clone());
        assert_eq!(cache.bytes, bytes.len());

        let (partial, coverage) = cache.get_overlapping(0, 65_535);
        assert_eq!(partial.len(), 65_536);
        assert_eq!(coverage.iter().filter(|covered| **covered).count(), 65_508);
        assert!(coverage[..28].iter().all(|covered| !covered));
        assert!(coverage[28..].iter().all(|covered| *covered));
        assert_eq!(&partial[28..], &bytes[..65_508]);
        assert_eq!(cache.partial_hits, 1);

        cache.insert(0, 27, vec![0xA5; 28]);
        let (_, coverage) = cache.get_overlapping(0, 65_535);
        assert!(coverage.iter().all(|covered| *covered));
        assert_eq!(cache.hits, 1);

        for index in 1..100usize {
            let start = (index * 16 * 1024) as u64;
            let end = start + bytes.len() as u64 - 1;
            cache.insert(start, end, bytes.clone());
            assert!(cache.bytes <= MAX_METADATA_RANGE_CACHE_BYTES);
        }
        cache.insert(
            MAX_METADATA_RANGE_CACHE_BYTES as u64,
            (MAX_METADATA_RANGE_CACHE_BYTES + bytes.len() - 1) as u64,
            bytes,
        );
        assert!(cache.bytes <= MAX_METADATA_RANGE_CACHE_BYTES);
    }
}
