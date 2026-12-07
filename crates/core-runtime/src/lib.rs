//! Bounded process-local runtime facade.
//!
//! The runtime is explicit and inert at construction: it starts no worker,
//! listener, timer or network request. Hosts opt into RPC serving and schedule
//! prefetch work themselves. All operation cancellation and request budgets
//! are scoped to one lease and cannot be reset by nested calls.

#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use core_model::{CoreConfig, CoreError, ErrorCode, ResolvedConfig};
use core_protocol::{
    CancellationToken, CatalogSeriesBatchPlan, CatalogSeriesBatchRequestBudget, HttpClient,
    HttpRequest, HttpResponse, RedirectPolicy, RequestBudget, RoundTripper, SignatureBackend,
    SigningInput, TransportLimits, V103Signer,
};

pub use core_media as media;
pub use core_playback as playback;
pub use core_protocol as protocol;

const MAX_RUNTIME_CONCURRENCY: usize = 256;
const MAX_CACHE_ENTRIES: usize = 4096;
const MAX_CACHE_BYTES: usize = 64 * 1024 * 1024;
const MAX_CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_PREFETCH_ITEMS: usize = 256;
const MAX_PREFETCH_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_CACHE_KEY_BYTES: usize = 256;
const MAX_PREFETCH_KEY_BYTES: usize = 256;

/// Runtime resource bounds. Defaults are deliberately finite and create no
/// background activity. Cache entries contain caller-selected metadata/data;
/// callers must never place credentials or DRM key material in this cache.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeLimits {
    pub max_concurrent_operations: usize,
    pub max_cache_entries: usize,
    pub max_cache_bytes: usize,
    pub cache_ttl: Duration,
    pub max_prefetch_items: usize,
    pub max_prefetch_bytes: u64,
}

impl Default for RuntimeLimits {
    fn default() -> Self {
        Self {
            max_concurrent_operations: 4,
            max_cache_entries: 256,
            max_cache_bytes: 8 * 1024 * 1024,
            cache_ttl: Duration::from_secs(10 * 60),
            max_prefetch_items: 32,
            max_prefetch_bytes: 64 * 1024 * 1024,
        }
    }
}

impl RuntimeLimits {
    pub fn validate(&self) -> Result<(), RuntimeError> {
        if self.max_concurrent_operations == 0
            || self.max_concurrent_operations > MAX_RUNTIME_CONCURRENCY
            || self.max_cache_entries == 0
            || self.max_cache_entries > MAX_CACHE_ENTRIES
            || self.max_cache_bytes == 0
            || self.max_cache_bytes > MAX_CACHE_BYTES
            || self.cache_ttl.is_zero()
            || self.cache_ttl > MAX_CACHE_TTL
            || self.max_prefetch_items == 0
            || self.max_prefetch_items > MAX_PREFETCH_ITEMS
            || self.max_prefetch_bytes == 0
            || self.max_prefetch_bytes > MAX_PREFETCH_BYTES
        {
            return Err(RuntimeError::InvalidLimits);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeError {
    Closed,
    Saturated,
    InvalidLimits,
    InvalidKey,
    ValueTooLarge,
    PrefetchQueueFull,
    PrefetchItemTooLarge,
    PrefetchNotFound,
}

impl Display for RuntimeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Closed => "runtime is closed",
            Self::Saturated => "runtime concurrency limit reached",
            Self::InvalidLimits => "runtime limits are invalid",
            Self::InvalidKey => "runtime key is invalid",
            Self::ValueTooLarge => "runtime cache value exceeds its bound",
            Self::PrefetchQueueFull => "prefetch queue is full",
            Self::PrefetchItemTooLarge => "prefetch estimate exceeds its bound",
            Self::PrefetchNotFound => "prefetch item is not in flight",
        };
        formatter.write_str(message)
    }
}

impl Error for RuntimeError {}

impl RuntimeError {
    fn into_core_error(self, operation: &'static str) -> CoreError {
        let code = match self {
            Self::Closed => ErrorCode::Canceled,
            Self::Saturated => ErrorCode::ConcurrencyLimit,
            Self::InvalidLimits
            | Self::InvalidKey
            | Self::ValueTooLarge
            | Self::PrefetchQueueFull
            | Self::PrefetchItemTooLarge
            | Self::PrefetchNotFound => ErrorCode::InvalidArgument,
        };
        CoreError::new(code, operation)
    }
}

/// Cancellation and the one operation-wide network budget shared by nested
/// runtime, protocol, playback and fallback calls.
#[derive(Clone)]
pub struct OperationContext {
    cancellation: core_protocol::CancellationToken,
    request_budget: Arc<RequestBudget>,
}

impl OperationContext {
    pub fn cancel(&self) {
        self.cancellation.cancel();
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    pub fn cancellation_token(&self) -> &core_protocol::CancellationToken {
        &self.cancellation
    }

    pub fn request_budget(&self) -> &RequestBudget {
        &self.request_budget
    }
}

struct LifecycleState {
    closed: bool,
    next_id: u64,
    active: HashMap<u64, core_protocol::CancellationToken>,
}

struct CacheEntry {
    value: Vec<u8>,
    expires_at: Instant,
    last_access: u64,
}

struct BoundedCache {
    entries: HashMap<String, CacheEntry>,
    total_bytes: usize,
    next_access: u64,
    max_entries: usize,
    max_bytes: usize,
    ttl: Duration,
}

impl BoundedCache {
    fn new(limits: &RuntimeLimits) -> Self {
        Self {
            entries: HashMap::new(),
            total_bytes: 0,
            next_access: 1,
            max_entries: limits.max_cache_entries,
            max_bytes: limits.max_cache_bytes,
            ttl: limits.cache_ttl,
        }
    }

    fn expire(&mut self, now: Instant) {
        let expired = self
            .entries
            .iter()
            .filter_map(|(key, entry)| (entry.expires_at <= now).then_some(key.clone()))
            .collect::<Vec<_>>();
        for key in expired {
            self.remove(&key);
        }
    }

    fn remove(&mut self, key: &str) -> bool {
        if let Some(entry) = self.entries.remove(key) {
            self.total_bytes = self.total_bytes.saturating_sub(entry.value.len());
            true
        } else {
            false
        }
    }

    fn get(&mut self, key: &str) -> Option<Vec<u8>> {
        let now = Instant::now();
        self.expire(now);
        let access = self.next_access;
        self.next_access = self.next_access.saturating_add(1);
        self.entries.get_mut(key).map(|entry| {
            entry.last_access = access;
            entry.value.clone()
        })
    }

    fn insert(&mut self, key: String, value: Vec<u8>) -> Result<(), RuntimeError> {
        if key.is_empty() || key.len() > MAX_CACHE_KEY_BYTES {
            return Err(RuntimeError::InvalidKey);
        }
        if value.len() > self.max_bytes {
            return Err(RuntimeError::ValueTooLarge);
        }
        let now = Instant::now();
        self.expire(now);
        self.remove(&key);
        while self.entries.len() >= self.max_entries
            || self.total_bytes.saturating_add(value.len()) > self.max_bytes
        {
            let oldest = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_access)
                .map(|(key, _)| key.clone());
            match oldest {
                Some(key) => {
                    self.remove(&key);
                }
                None => return Err(RuntimeError::ValueTooLarge),
            }
        }
        let expires_at = now.checked_add(self.ttl).unwrap_or(now);
        let last_access = self.next_access;
        self.next_access = self.next_access.saturating_add(1);
        self.total_bytes = self.total_bytes.saturating_add(value.len());
        self.entries.insert(
            key,
            CacheEntry {
                value,
                expires_at,
                last_access,
            },
        );
        Ok(())
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.total_bytes = 0;
    }

    fn stats(&mut self) -> CacheStats {
        self.expire(Instant::now());
        CacheStats {
            entries: self.entries.len(),
            bytes: self.total_bytes,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CacheStats {
    pub entries: usize,
    pub bytes: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrefetchRequest {
    pub key: String,
    pub estimated_bytes: u64,
    pub priority: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrefetchEnqueue {
    Queued,
    AlreadyOutstanding,
}

#[derive(Clone, Debug)]
struct QueuedPrefetch {
    request: PrefetchRequest,
    sequence: u64,
}

#[derive(Default)]
struct InFlightPrefetch {
    estimated_bytes: u64,
    cancellation: CancellationToken,
}

#[derive(Default)]
struct PrefetchState {
    queued: Vec<QueuedPrefetch>,
    in_flight: HashMap<String, InFlightPrefetch>,
    outstanding_keys: HashSet<String>,
    reserved_bytes: u64,
    next_sequence: u64,
}

struct PrefetchScheduler {
    state: Mutex<PrefetchState>,
    max_items: usize,
    max_bytes: u64,
}

impl PrefetchScheduler {
    fn new(limits: &RuntimeLimits) -> Self {
        Self {
            state: Mutex::new(PrefetchState {
                next_sequence: 1,
                ..PrefetchState::default()
            }),
            max_items: limits.max_prefetch_items,
            max_bytes: limits.max_prefetch_bytes,
        }
    }

    fn enqueue(&self, request: PrefetchRequest) -> Result<PrefetchEnqueue, RuntimeError> {
        if request.key.is_empty() || request.key.len() > MAX_PREFETCH_KEY_BYTES {
            return Err(RuntimeError::InvalidKey);
        }
        if request.estimated_bytes == 0 || request.estimated_bytes > self.max_bytes {
            return Err(RuntimeError::PrefetchItemTooLarge);
        }
        let mut state = lock_unpoison(&self.state);
        if state.outstanding_keys.contains(&request.key) {
            return Ok(PrefetchEnqueue::AlreadyOutstanding);
        }
        if state.queued.len().saturating_add(state.in_flight.len()) >= self.max_items {
            return Err(RuntimeError::PrefetchQueueFull);
        }
        if state.reserved_bytes.saturating_add(request.estimated_bytes) > self.max_bytes {
            return Err(RuntimeError::PrefetchQueueFull);
        }
        let sequence = state.next_sequence;
        state.next_sequence = state.next_sequence.saturating_add(1);
        state.reserved_bytes = state.reserved_bytes.saturating_add(request.estimated_bytes);
        state.outstanding_keys.insert(request.key.clone());
        state.queued.push(QueuedPrefetch { request, sequence });
        Ok(PrefetchEnqueue::Queued)
    }

    fn take_next(&self) -> Option<PrefetchWork> {
        let mut state = lock_unpoison(&self.state);
        let next = state
            .queued
            .iter()
            .enumerate()
            .max_by(|(_, left), (_, right)| {
                left.request
                    .priority
                    .cmp(&right.request.priority)
                    .then_with(|| right.sequence.cmp(&left.sequence))
            })
            .map(|(index, _)| index)?;
        let queued = state.queued.remove(next);
        let cancellation = CancellationToken::default();
        state.in_flight.insert(
            queued.request.key.clone(),
            InFlightPrefetch {
                estimated_bytes: queued.request.estimated_bytes,
                cancellation: cancellation.clone(),
            },
        );
        Some(PrefetchWork {
            request: queued.request,
            cancellation,
        })
    }

    fn complete(&self, key: &str) -> bool {
        let mut state = lock_unpoison(&self.state);
        let reserved = state.in_flight.remove(key);
        if let Some(in_flight) = reserved {
            state.reserved_bytes = state
                .reserved_bytes
                .saturating_sub(in_flight.estimated_bytes);
            state.outstanding_keys.remove(key);
            true
        } else {
            false
        }
    }

    fn cancel_all(&self) -> usize {
        let mut state = lock_unpoison(&self.state);
        let count = state.queued.len().saturating_add(state.in_flight.len());
        for in_flight in state.in_flight.values() {
            in_flight.cancellation.cancel();
        }
        state.queued.clear();
        state.in_flight.clear();
        state.outstanding_keys.clear();
        state.reserved_bytes = 0;
        count
    }

    fn stats(&self) -> PrefetchStats {
        let state = lock_unpoison(&self.state);
        PrefetchStats {
            queued: state.queued.len(),
            in_flight: state.in_flight.len(),
            reserved_bytes: state.reserved_bytes,
        }
    }
}

/// A claimed prefetch item and the cancellation signal owned by its runtime.
/// Hosts should check the token during the request and before publishing results.
pub struct PrefetchWork {
    request: PrefetchRequest,
    cancellation: CancellationToken,
}

impl PrefetchWork {
    pub fn request(&self) -> &PrefetchRequest {
        &self.request
    }

    pub fn cancellation_token(&self) -> &CancellationToken {
        &self.cancellation
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PrefetchStats {
    pub queued: usize,
    pub in_flight: usize,
    pub reserved_bytes: u64,
}

struct RuntimeInner {
    lifecycle: Mutex<LifecycleState>,
    idle: Condvar,
    cache: Mutex<BoundedCache>,
    prefetch: PrefetchScheduler,
    max_concurrent_operations: usize,
    request_budget_limit: usize,
}

#[derive(Clone)]
pub struct Runtime {
    inner: Arc<RuntimeInner>,
}

impl Runtime {
    pub fn new(limits: RuntimeLimits, request_budget_limit: usize) -> Result<Self, RuntimeError> {
        limits.validate()?;
        if request_budget_limit == 0 {
            return Err(RuntimeError::InvalidLimits);
        }
        Ok(Self {
            inner: Arc::new(RuntimeInner {
                lifecycle: Mutex::new(LifecycleState {
                    closed: false,
                    next_id: 1,
                    active: HashMap::new(),
                }),
                idle: Condvar::new(),
                cache: Mutex::new(BoundedCache::new(&limits)),
                prefetch: PrefetchScheduler::new(&limits),
                max_concurrent_operations: limits.max_concurrent_operations,
                request_budget_limit,
            }),
        })
    }

    pub fn begin_operation(&self) -> Result<OperationLease, RuntimeError> {
        let mut state = lock_unpoison(&self.inner.lifecycle);
        if state.closed {
            return Err(RuntimeError::Closed);
        }
        if state.active.len() >= self.inner.max_concurrent_operations {
            return Err(RuntimeError::Saturated);
        }
        let id = state.next_id;
        state.next_id = state
            .next_id
            .checked_add(1)
            .ok_or(RuntimeError::InvalidLimits)?;
        let token = core_protocol::CancellationToken::default();
        state.active.insert(id, token.clone());
        let context = OperationContext {
            cancellation: token,
            request_budget: Arc::new(RequestBudget::new(self.inner.request_budget_limit)),
        };
        Ok(OperationLease {
            inner: Arc::clone(&self.inner),
            id,
            context,
        })
    }

    /// Cancels every current operation without closing the runtime.
    pub fn cancel_all(&self) -> usize {
        let state = lock_unpoison(&self.inner.lifecycle);
        let count = state.active.len();
        for token in state.active.values() {
            token.cancel();
        }
        count
    }

    /// Closes the runtime, cancels active operations and waits at most grace
    /// for their leases to drop. A false return means work is still unwinding.
    pub fn close(&self, grace: Duration) -> bool {
        let deadline = Instant::now().checked_add(grace);
        let mut state = lock_unpoison(&self.inner.lifecycle);
        state.closed = true;
        for token in state.active.values() {
            token.cancel();
        }
        drop(state);

        // Cancellation and memory cleanup do not wait for active operations to
        // finish. The runtime is already closed, so no new work can be claimed.
        self.inner.prefetch.cancel_all();
        lock_unpoison(&self.inner.cache).clear();

        let mut state = lock_unpoison(&self.inner.lifecycle);
        while !state.active.is_empty() {
            let remaining = match deadline {
                Some(deadline) => deadline.saturating_duration_since(Instant::now()),
                None => Duration::ZERO,
            };
            if remaining.is_zero() {
                return false;
            }
            let waited = self.inner.idle.wait_timeout(state, remaining);
            state = match waited {
                Ok((guard, _)) => guard,
                Err(poisoned) => poisoned.into_inner().0,
            };
        }
        true
    }

    pub fn is_closed(&self) -> bool {
        lock_unpoison(&self.inner.lifecycle).closed
    }

    pub fn active_operations(&self) -> usize {
        lock_unpoison(&self.inner.lifecycle).active.len()
    }

    pub fn cache_get(&self, key: &str) -> Option<Vec<u8>> {
        let lifecycle = lock_unpoison(&self.inner.lifecycle);
        if lifecycle.closed {
            return None;
        }
        lock_unpoison(&self.inner.cache).get(key)
    }

    pub fn cache_insert(&self, key: String, value: Vec<u8>) -> Result<(), RuntimeError> {
        let lifecycle = lock_unpoison(&self.inner.lifecycle);
        if lifecycle.closed {
            return Err(RuntimeError::Closed);
        }
        lock_unpoison(&self.inner.cache).insert(key, value)
    }

    pub fn cache_remove(&self, key: &str) -> bool {
        lock_unpoison(&self.inner.cache).remove(key)
    }

    pub fn cache_stats(&self) -> CacheStats {
        lock_unpoison(&self.inner.cache).stats()
    }

    pub fn enqueue_prefetch(
        &self,
        request: PrefetchRequest,
    ) -> Result<PrefetchEnqueue, RuntimeError> {
        let lifecycle = lock_unpoison(&self.inner.lifecycle);
        if lifecycle.closed {
            return Err(RuntimeError::Closed);
        }
        self.inner.prefetch.enqueue(request)
    }

    /// Claims the highest-priority queued item. The caller owns the work and
    /// must call complete_prefetch on success, failure or cancellation.
    pub fn take_next_prefetch(&self) -> Option<PrefetchWork> {
        let lifecycle = lock_unpoison(&self.inner.lifecycle);
        if lifecycle.closed {
            return None;
        }
        self.inner.prefetch.take_next()
    }

    pub fn complete_prefetch(&self, key: &str) -> bool {
        self.inner.prefetch.complete(key)
    }

    pub fn cancel_prefetch(&self) -> usize {
        self.inner.prefetch.cancel_all()
    }

    pub fn prefetch_stats(&self) -> PrefetchStats {
        self.inner.prefetch.stats()
    }

    pub fn stats(&self) -> RuntimeStats {
        let lifecycle = lock_unpoison(&self.inner.lifecycle);
        let cache = lock_unpoison(&self.inner.cache).stats();
        let prefetch = self.inner.prefetch.stats();
        RuntimeStats {
            closed: lifecycle.closed,
            active_operations: lifecycle.active.len(),
            max_concurrent_operations: self.inner.max_concurrent_operations,
            cache,
            prefetch,
        }
    }
}

/// An operation lease owns one slot until Drop. Its context may be cloned by
/// nested protocol calls, but the lease itself cannot be cloned or reset.
pub struct OperationLease {
    inner: Arc<RuntimeInner>,
    id: u64,
    context: OperationContext,
}

impl OperationLease {
    pub fn context(&self) -> OperationContext {
        self.context.clone()
    }
}

impl Drop for OperationLease {
    fn drop(&mut self) {
        self.context.cancellation.cancel();
        let mut state = lock_unpoison(&self.inner.lifecycle);
        state.active.remove(&self.id);
        if state.active.is_empty() {
            self.inner.idle.notify_all();
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeStats {
    pub closed: bool,
    pub active_operations: usize,
    pub max_concurrent_operations: usize,
    pub cache: CacheStats,
    pub prefetch: PrefetchStats,
}

fn lock_unpoison<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Adapter lifecycle contract. Implementations must make close idempotent,
/// stop admitting new socket work and actively close pooled/in-flight I/O so
/// cancellation can unwind operations promptly.
pub trait ManagedRoundTripper: RoundTripper {
    fn close(&self);
}

/// A multi-request operation scope. Every HTTP exchange made through this
/// value shares one cancellation token and one non-resettable RequestBudget.
pub struct CoreOperation<'a, T: ManagedRoundTripper> {
    http: &'a HttpClient<T>,
    lease: OperationLease,
}

impl<'runtime, T: ManagedRoundTripper> CoreOperation<'runtime, T> {
    /// Starts the sole request-budget owner for one Catalog SeriesBatch call.
    /// Reuse it for device preflight, every chunk and both fallback layers.
    pub fn begin_catalog_series_batch<'operation>(
        &'operation self,
        plan: &CatalogSeriesBatchPlan,
    ) -> Result<CatalogSeriesBatchOperation<'operation, 'runtime, T>, CoreError> {
        let request_budget = plan.request_budget_tracker()?;
        Ok(CatalogSeriesBatchOperation {
            operation: self,
            request_budget,
            completed_chunks: vec![false; plan.chunks.len()],
            preflight_complete: false,
            host_fallback_attempted: false,
        })
    }

    pub fn context(&self) -> OperationContext {
        self.lease.context()
    }

    pub fn cancel(&self) {
        self.lease.context().cancel();
    }

    pub fn execute(
        &self,
        request: &HttpRequest,
        redirect_policy: RedirectPolicy,
    ) -> Result<HttpResponse, CoreError> {
        let context = self.lease.context();
        self.http.execute(
            request,
            context.cancellation_token(),
            context.request_budget(),
            redirect_policy,
        )
    }

    pub fn execute_signed<B: SignatureBackend>(
        &self,
        signer: &V103Signer<B>,
        input: &SigningInput,
    ) -> Result<HttpResponse, CoreError> {
        let context = self.lease.context();
        core_protocol::signing::execute_signed(
            self.http,
            signer,
            input,
            context.cancellation_token(),
            context.request_budget(),
        )
    }
}

/// A network phase in one SeriesBatch operation. Every attempted exchange,
/// including retries and fallbacks, consumes the same SeriesBatch budget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CatalogSeriesBatchPhase {
    DevicePreflight,
    BatchChunk(usize),
    HostFallback,
    LegacyFallback,
}

/// Operation-owned SeriesBatch executor. Its non-cloneable budget is private
/// and it borrows the parent CoreOperation's transport/cancellation scope.
pub struct CatalogSeriesBatchOperation<'operation, 'runtime, T: ManagedRoundTripper> {
    operation: &'operation CoreOperation<'runtime, T>,
    request_budget: CatalogSeriesBatchRequestBudget,
    completed_chunks: Vec<bool>,
    preflight_complete: bool,
    host_fallback_attempted: bool,
}

impl<T: ManagedRoundTripper> CatalogSeriesBatchOperation<'_, '_, T> {
    pub fn request_budget_used(&self) -> usize {
        self.request_budget.used()
    }

    pub fn request_budget_remaining(&self) -> usize {
        self.request_budget.remaining()
    }

    fn consume_phase(&mut self, phase: CatalogSeriesBatchPhase) -> Result<(), CoreError> {
        match phase {
            CatalogSeriesBatchPhase::DevicePreflight => {
                if self.preflight_complete {
                    return Err(CoreError::new(
                        ErrorCode::InvalidArgument,
                        "runtime.series_batch.preflight_repeated",
                    ));
                }
            }
            CatalogSeriesBatchPhase::BatchChunk(index) => {
                let Some(completed) = self.completed_chunks.get(index) else {
                    return Err(CoreError::new(
                        ErrorCode::InvalidArgument,
                        "runtime.series_batch.chunk_index",
                    ));
                };
                if !self.preflight_complete || *completed {
                    return Err(CoreError::new(
                        ErrorCode::InvalidArgument,
                        "runtime.series_batch.chunk_state",
                    ));
                }
            }
            CatalogSeriesBatchPhase::HostFallback => {
                if !self.preflight_complete {
                    return Err(CoreError::new(
                        ErrorCode::InvalidArgument,
                        "runtime.series_batch.fallback_before_preflight",
                    ));
                }
            }
            CatalogSeriesBatchPhase::LegacyFallback => {
                if !self.host_fallback_attempted {
                    return Err(CoreError::new(
                        ErrorCode::InvalidArgument,
                        "runtime.series_batch.legacy_before_host_fallback",
                    ));
                }
            }
        }
        self.request_budget.try_consume_request()?;
        if matches!(phase, CatalogSeriesBatchPhase::HostFallback) {
            self.host_fallback_attempted = true;
        }
        Ok(())
    }

    fn mark_phase_succeeded(&mut self, phase: CatalogSeriesBatchPhase) {
        match phase {
            CatalogSeriesBatchPhase::DevicePreflight => self.preflight_complete = true,
            CatalogSeriesBatchPhase::BatchChunk(index) => {
                if let Some(completed) = self.completed_chunks.get_mut(index) {
                    *completed = true;
                }
            }
            CatalogSeriesBatchPhase::HostFallback | CatalogSeriesBatchPhase::LegacyFallback => {}
        }
    }

    /// Consume the batch budget before calling the RoundTripper. Failed
    /// exchanges still count as attempts; exhausted phases never send.
    pub fn execute(
        &mut self,
        phase: CatalogSeriesBatchPhase,
        request: &HttpRequest,
        redirect_policy: RedirectPolicy,
    ) -> Result<HttpResponse, CoreError> {
        self.consume_phase(phase)?;
        let response = self.operation.execute(request, redirect_policy)?;
        self.mark_phase_succeeded(phase);
        Ok(response)
    }

    /// Signed exchanges share the same phase counter and parent operation budget.
    pub fn execute_signed<B: SignatureBackend>(
        &mut self,
        phase: CatalogSeriesBatchPhase,
        signer: &V103Signer<B>,
        input: &SigningInput,
    ) -> Result<HttpResponse, CoreError> {
        self.consume_phase(phase)?;
        let response = self.operation.execute_signed(signer, input)?;
        self.mark_phase_succeeded(phase);
        Ok(response)
    }
}

/// Core facade joining bounded transport, adapter shutdown and operation
/// lifetime. No network adapter, worker or RPC listener is created implicitly.
pub struct CoreRuntime<T: ManagedRoundTripper> {
    runtime: Runtime,
    http: HttpClient<T>,
    transport: Arc<T>,
    resolved_config: ResolvedConfig,
}

impl<T: ManagedRoundTripper> CoreRuntime<T> {
    pub fn new(
        transport: Arc<T>,
        config: CoreConfig,
        runtime_limits: RuntimeLimits,
    ) -> Result<Self, CoreError> {
        let resolved = config.resolve()?;
        let timeout = resolved.request_timeout_ms;
        let response_bytes = usize::try_from(resolved.max_response_body_bytes)
            .map_err(|_| CoreError::new(ErrorCode::InvalidArgument, "runtime.config.response"))?;
        let request_bytes = usize::try_from(resolved.max_request_body_bytes)
            .map_err(|_| CoreError::new(ErrorCode::InvalidArgument, "runtime.config.request"))?;
        let concurrent = usize::try_from(resolved.max_concurrent_requests)
            .map_err(|_| CoreError::new(ErrorCode::InvalidArgument, "runtime.config.concurrent"))?;
        let budget = usize::try_from(resolved.request_budget)
            .map_err(|_| CoreError::new(ErrorCode::InvalidArgument, "runtime.config.budget"))?;
        let limits = TransportLimits {
            request_timeout_ms: timeout,
            max_response_body_bytes: response_bytes,
            max_request_body_bytes: request_bytes,
            max_concurrent_requests: concurrent,
            ..TransportLimits::default()
        };
        let http = HttpClient::new(Arc::clone(&transport), limits)?;
        let runtime = Runtime::new(runtime_limits, budget)
            .map_err(|error| error.into_core_error("runtime.new"))?;
        Ok(Self {
            runtime,
            http,
            transport,
            resolved_config: resolved,
        })
    }

    pub fn runtime(&self) -> &Runtime {
        &self.runtime
    }

    pub fn resolved_config(&self) -> ResolvedConfig {
        self.resolved_config
    }

    pub fn begin_operation(&self) -> Result<CoreOperation<'_, T>, CoreError> {
        let lease = self
            .runtime
            .begin_operation()
            .map_err(|error| error.into_core_error("runtime.begin_operation"))?;
        Ok(CoreOperation {
            http: &self.http,
            lease,
        })
    }

    /// Convenience for a single-exchange operation. Multi-request callers
    /// should hold one CoreOperation so all exchanges share the same budget.
    pub fn execute(
        &self,
        request: &HttpRequest,
        redirect_policy: RedirectPolicy,
    ) -> Result<HttpResponse, CoreError> {
        self.begin_operation()?.execute(request, redirect_policy)
    }

    pub fn execute_signed<B: SignatureBackend>(
        &self,
        signer: &V103Signer<B>,
        input: &SigningInput,
    ) -> Result<HttpResponse, CoreError> {
        self.begin_operation()?.execute_signed(signer, input)
    }

    pub fn close(&self, grace: Duration) -> bool {
        // First reject new operations and signal cancellation. Then actively
        // close the transport to unblock reads/writes before waiting for leases.
        let _ = self.runtime.close(Duration::ZERO);
        self.transport.close();
        self.runtime.close(grace)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CatalogSeriesBatchPhase, PrefetchEnqueue, PrefetchRequest, Runtime, RuntimeError,
        RuntimeLimits,
    };
    use core_protocol::V103CatalogProtocol;
    use std::time::Duration;

    #[test]
    fn operation_slots_are_bounded_and_close_cancels_before_waiting()
    -> Result<(), Box<dyn std::error::Error>> {
        let limits = RuntimeLimits {
            max_concurrent_operations: 1,
            ..RuntimeLimits::default()
        };
        let runtime = Runtime::new(limits, 8)?;
        runtime.cache_insert("shutdown-cache".to_owned(), b"data".to_vec())?;
        runtime.enqueue_prefetch(PrefetchRequest {
            key: "shutdown-prefetch".to_owned(),
            estimated_bytes: 4,
            priority: 1,
        })?;
        let lease = runtime.begin_operation()?;
        let context = lease.context();
        assert!(matches!(
            runtime.begin_operation(),
            Err(RuntimeError::Saturated)
        ));
        assert!(!context.is_cancelled());
        assert!(!runtime.close(Duration::ZERO));
        assert!(context.is_cancelled());
        assert_eq!(runtime.cache_stats().entries, 0);
        assert_eq!(runtime.prefetch_stats().queued, 0);
        drop(lease);
        assert!(context.is_cancelled());
        assert!(runtime.close(Duration::from_millis(20)));
        assert_eq!(runtime.cache_stats().entries, 0);
        assert_eq!(runtime.prefetch_stats().queued, 0);
        assert!(matches!(
            runtime.begin_operation(),
            Err(RuntimeError::Closed)
        ));
        Ok(())
    }

    #[test]
    fn cache_evicts_oldest_and_rejects_oversized_values() -> Result<(), Box<dyn std::error::Error>>
    {
        let limits = RuntimeLimits {
            max_cache_entries: 2,
            max_cache_bytes: 4,
            ..RuntimeLimits::default()
        };
        let runtime = Runtime::new(limits, 8)?;
        runtime.cache_insert("a".to_owned(), b"aa".to_vec())?;
        runtime.cache_insert("b".to_owned(), b"bb".to_vec())?;
        assert_eq!(runtime.cache_get("a"), Some(b"aa".to_vec()));
        runtime.cache_insert("c".to_owned(), b"cc".to_vec())?;
        assert_eq!(runtime.cache_get("b"), None);
        assert_eq!(runtime.cache_get("a"), Some(b"aa".to_vec()));
        assert!(matches!(
            runtime.cache_insert("large".to_owned(), b"12345".to_vec()),
            Err(RuntimeError::ValueTooLarge)
        ));
        assert_eq!(runtime.cache_stats().bytes, 4);
        Ok(())
    }

    #[test]
    fn prefetch_queue_is_bounded_deduplicated_and_priority_ordered()
    -> Result<(), Box<dyn std::error::Error>> {
        let limits = RuntimeLimits {
            max_prefetch_items: 2,
            max_prefetch_bytes: 10,
            ..RuntimeLimits::default()
        };
        let runtime = Runtime::new(limits, 8)?;
        assert_eq!(
            runtime.enqueue_prefetch(PrefetchRequest {
                key: "first".to_owned(),
                estimated_bytes: 5,
                priority: 1,
            })?,
            PrefetchEnqueue::Queued
        );
        assert_eq!(
            runtime.enqueue_prefetch(PrefetchRequest {
                key: "first".to_owned(),
                estimated_bytes: 5,
                priority: 1,
            })?,
            PrefetchEnqueue::AlreadyOutstanding
        );
        runtime.enqueue_prefetch(PrefetchRequest {
            key: "urgent".to_owned(),
            estimated_bytes: 5,
            priority: 9,
        })?;
        assert!(matches!(
            runtime.enqueue_prefetch(PrefetchRequest {
                key: "overflow".to_owned(),
                estimated_bytes: 1,
                priority: 0,
            }),
            Err(RuntimeError::PrefetchQueueFull)
        ));
        let next = runtime.take_next_prefetch();
        let work = next.ok_or_else(|| std::io::Error::other("prefetch item missing"))?;
        assert_eq!(work.request().key, "urgent");
        assert!(runtime.complete_prefetch("urgent"));
        assert!(!runtime.complete_prefetch("first"));
        assert_eq!(runtime.cancel_prefetch(), 1);
        assert_eq!(runtime.prefetch_stats().reserved_bytes, 0);
        Ok(())
    }

    #[test]
    fn cancel_prefetch_cancels_in_flight_host_work() -> Result<(), Box<dyn std::error::Error>> {
        let runtime = Runtime::new(RuntimeLimits::default(), 8)?;
        runtime.enqueue_prefetch(PrefetchRequest {
            key: "cancel-me".to_owned(),
            estimated_bytes: 1024,
            priority: 1,
        })?;
        let work = runtime
            .take_next_prefetch()
            .ok_or_else(|| std::io::Error::other("prefetch item missing"))?;
        let cancellation = work.cancellation_token().clone();
        assert!(!cancellation.is_cancelled());
        assert_eq!(runtime.cancel_prefetch(), 1);
        assert!(cancellation.is_cancelled());
        assert_eq!(runtime.prefetch_stats().reserved_bytes, 0);
        Ok(())
    }

    struct FakeTransport {
        calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
        closed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl core_protocol::RoundTripper for FakeTransport {
        fn round_trip(
            &self,
            request: &core_protocol::HttpRequest,
            cancel: &core_protocol::CancellationToken,
            _deadline: std::time::Instant,
            _limits: core_protocol::TransportLimits,
        ) -> Result<core_protocol::HttpResponse, core_model::CoreError> {
            if cancel.is_cancelled() || self.closed.load(std::sync::atomic::Ordering::Acquire) {
                return Err(core_model::CoreError::new(
                    core_model::ErrorCode::Canceled,
                    "fake.cancelled",
                ));
            }
            if request.signed
                && !request.headers.iter().any(|(name, value)| {
                    name.eq_ignore_ascii_case("x-synthetic-signature") && value == "fixture"
                })
            {
                return Err(core_model::CoreError::new(
                    core_model::ErrorCode::SignatureInvalid,
                    "fake.signature_missing",
                ));
            }
            self.calls.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            Ok(core_protocol::HttpResponse {
                status: 200,
                final_url: request.url.clone(),
                headers: Vec::new(),
                body: b"synthetic".to_vec(),
            })
        }
    }

    impl super::ManagedRoundTripper for FakeTransport {
        fn close(&self) {
            self.closed
                .store(true, std::sync::atomic::Ordering::Release);
        }
    }

    struct FakeSignatureBackend {
        calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl core_protocol::SignatureBackend for FakeSignatureBackend {
        fn sign(
            &self,
            input: &core_protocol::SigningInput,
            cancel: &core_protocol::CancellationToken,
        ) -> Result<core_protocol::Signature, core_model::CoreError> {
            if cancel.is_cancelled() {
                return Err(core_model::CoreError::new(
                    core_model::ErrorCode::Canceled,
                    "fake.signer.cancelled",
                ));
            }
            self.calls.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            Ok(core_protocol::Signature {
                url: input.url.clone(),
                headers: vec![("x-synthetic-signature".to_owned(), "fixture".to_owned())],
            })
        }
    }

    #[test]
    fn core_facade_uses_the_bounded_transport_without_constructor_io()
    -> Result<(), Box<dyn std::error::Error>> {
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let closed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let transport = std::sync::Arc::new(FakeTransport {
            calls: std::sync::Arc::clone(&calls),
            closed: std::sync::Arc::clone(&closed),
        });
        let client = super::CoreRuntime::new(
            std::sync::Arc::clone(&transport),
            core_model::CoreConfig {
                request_budget: 1,
                ..core_model::CoreConfig::default()
            },
            RuntimeLimits::default(),
        )?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::Acquire), 0);
        assert_eq!(client.runtime().active_operations(), 0);
        let request = core_protocol::HttpRequest {
            method: "GET".to_owned(),
            url: "https://synthetic.invalid/resource".to_owned(),
            headers: Vec::new(),
            body: None,
            signed: false,
        };
        let signer_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let signer = core_protocol::V103Signer::new(FakeSignatureBackend {
            calls: std::sync::Arc::clone(&signer_calls),
        });
        let signed_input = core_protocol::SigningInput {
            method: "GET".to_owned(),
            url: "https://api.example.invalid/reading/bookapi/search/suggest/v1/?q=x&ts=1700000000&_rticket=1700000000123".to_owned(),
            body: None,
            profile: core_model::DeviceProfile {
                device_id: "12345".to_owned(),
                ..core_model::DeviceProfile::default()
            },
            family: core_protocol::SigningFamily::MobileSignV3,
        };
        let operation = client.begin_operation()?;
        assert_eq!(client.runtime().active_operations(), 1);
        let response = operation.execute_signed(&signer, &signed_input)?;
        assert_eq!(response.status, 200);
        assert_eq!(response.body, b"synthetic");
        assert_eq!(signer_calls.load(std::sync::atomic::Ordering::Acquire), 1);
        assert!(
            operation
                .execute(&request, core_protocol::RedirectPolicy::Deny)
                .is_err()
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::Acquire), 1);
        drop(operation);
        assert_eq!(client.runtime().active_operations(), 0);
        assert!(client.close(Duration::from_millis(10)));
        assert!(closed.load(std::sync::atomic::Ordering::Acquire));
        assert!(
            client
                .execute(&request, core_protocol::RedirectPolicy::Deny)
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn m6_series_batch_budget_is_shared_by_preflight_chunks_and_fallbacks()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        let protocol = V103CatalogProtocol::default();
        let ids = (1..=11)
            .map(|index| format!("71000000000002{index:02}"))
            .collect::<Vec<_>>();
        let mut plan = protocol.resolve_series_batch_plan(&ids, 0)?;
        assert_eq!(plan.chunks.len(), 2);
        plan.request_budget = 4;

        let calls = Arc::new(AtomicUsize::new(0));
        let transport = Arc::new(FakeTransport {
            calls: Arc::clone(&calls),
            closed: Arc::new(AtomicBool::new(false)),
        });
        let runtime = super::CoreRuntime::new(
            transport,
            core_model::CoreConfig {
                request_budget: 8,
                ..core_model::CoreConfig::default()
            },
            RuntimeLimits::default(),
        )?;
        let operation = runtime.begin_operation()?;
        let mut batch = operation.begin_catalog_series_batch(&plan)?;
        let request = core_protocol::HttpRequest {
            method: "GET".to_owned(),
            url: "https://synthetic.invalid/series-batch-phase".to_owned(),
            headers: Vec::new(),
            body: None,
            signed: false,
        };

        batch.execute(
            CatalogSeriesBatchPhase::DevicePreflight,
            &request,
            core_protocol::RedirectPolicy::Deny,
        )?;
        batch.execute(
            CatalogSeriesBatchPhase::BatchChunk(0),
            &request,
            core_protocol::RedirectPolicy::Deny,
        )?;
        batch.execute(
            CatalogSeriesBatchPhase::BatchChunk(1),
            &request,
            core_protocol::RedirectPolicy::Deny,
        )?;
        batch.execute(
            CatalogSeriesBatchPhase::HostFallback,
            &request,
            core_protocol::RedirectPolicy::Deny,
        )?;

        assert_eq!(batch.request_budget_used(), 4);
        assert_eq!(batch.request_budget_remaining(), 0);
        assert_eq!(calls.load(Ordering::Acquire), 4);
        assert!(
            batch
                .execute(
                    CatalogSeriesBatchPhase::LegacyFallback,
                    &request,
                    core_protocol::RedirectPolicy::Deny,
                )
                .is_err()
        );
        assert_eq!(
            calls.load(Ordering::Acquire),
            4,
            "exhausted legacy fallback must not reach the transport"
        );
        Ok(())
    }
}
