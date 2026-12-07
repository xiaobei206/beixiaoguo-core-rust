//! Concrete mobile operations composed from the typed Rust protocols.
//!
//! Host callbacks provide only raw HTTP exchange, request signing and registration-envelope
//! encoding. Parsing, ordering, lifecycle state transitions and response validation remain in Rust.

use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use core_model::{CatalogSearchOptions, CoreError, DeviceProfile, ErrorCode, GoTime};
use core_runtime::protocol::{
    DeviceProtocol, HttpRequest, HttpResponse, RedirectPolicy, V103CatalogProtocol,
    V103DeviceProtocol, V103Signer,
};
use core_runtime::{DeviceLifecycleAction, SeriesBatchDeviceLifecycleHost};
use serde::Serialize;
use serde_json::{Value, json};

use super::host::{CallbackHost, CallbackRegistrationEncoder, CallbackSignatureBackend};
use super::{ApiError, ApiResult, Client, api_error_from_core, lock_unpoison};

const SERIES_BATCH_REQUEST_BUDGET: i64 = 10;
const ACTIVE_CHECK_TTL_MS: u64 = 60_000;
const HEARTBEAT_INTERVAL_MS: i64 = 24 * 60 * 60 * 1000;

impl Client {
    pub(super) fn dispatch_typed(&self, operation: &str, args: &Value) -> Option<ApiResult<Value>> {
        match operation {
            "SearchCatalog" => Some(self.search_catalog(args)),
            "SearchCatalogWithOptions" => Some(self.search_catalog_with_options(args)),
            "SearchSuggestions" => Some(self.search_suggestions(args)),
            "SearchCues" => Some(self.search_cues()),
            "HotSearch" => Some(self.hot_search()),
            "SeriesBatch" => Some(self.series_batch(args)),
            "SeriesRecommendations" => Some(self.series_recommendations(args)),
            "SeriesSeasons" => Some(self.series_seasons(args)),
            "GetSeriesDetail" => Some(self.series_detail(args)),
            "CatalogAlbum" => Some(self.catalog_album(args)),
            "EnsureActiveDevice" => Some(self.ensure_active_device_operation()),
            _ => None,
        }
    }

    fn require_host(&self) -> ApiResult<std::sync::Arc<CallbackHost>> {
        self.host.clone().ok_or_else(|| {
            ApiError::new(
                "capability_unavailable",
                "Network operations require the host HTTP, signing and registration adapters.",
            )
        })
    }

    fn profile_snapshot(&self) -> ApiResult<DeviceProfile> {
        let profile = lock_unpoison(&self.profile)
            .as_ref()
            .cloned()
            .ok_or_else(|| {
                ApiError::new("profile_missing", "No in-memory profile is available.")
            })?;
        profile.validate().map_err(|_| {
            ApiError::new(
                "profile_invalid",
                "The in-memory device profile failed validation.",
            )
        })?;
        Ok(profile)
    }

    fn request_clock() -> ApiResult<(u64, u32)> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| {
            ApiError::new(
                "clock_invalid",
                "The system clock is earlier than the Unix epoch.",
            )
        })?;
        let timestamp_ms = u64::try_from(now.as_millis()).map_err(|_| {
            ApiError::new(
                "clock_invalid",
                "The system clock is outside the supported range.",
            )
        })?;
        if timestamp_ms == 0 {
            return Err(ApiError::new(
                "clock_invalid",
                "The system clock is invalid.",
            ));
        }
        let mut nonce = [0_u8; 4];
        getrandom::getrandom(&mut nonce).map_err(|_| {
            ApiError::new(
                "entropy_unavailable",
                "Request nonce entropy is unavailable.",
            )
        })?;
        Ok((timestamp_ms, u32::from_be_bytes(nonce)))
    }

    fn timestamp_ms() -> ApiResult<i64> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| {
            ApiError::new(
                "clock_invalid",
                "The system clock is earlier than the Unix epoch.",
            )
        })?;
        i64::try_from(now.as_millis()).map_err(|_| {
            ApiError::new(
                "clock_invalid",
                "The system clock is outside the supported range.",
            )
        })
    }

    fn required_string(args: &Value, name: &str) -> ApiResult<String> {
        args.get(name)
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .ok_or_else(|| {
                ApiError::new(
                    "invalid_argument",
                    &format!("Argument {name} must be a string."),
                )
            })
    }

    fn optional_string(args: &Value, name: &str) -> String {
        args.get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }

    fn data_json<T: Serialize>(value: &T) -> ApiResult<Value> {
        serde_json::to_string(value)
            .map(Value::String)
            .map_err(|_| {
                ApiError::new("serialization_error", "The result could not be serialized.")
            })
    }

    fn unsigned_request(&self, request: &HttpRequest) -> ApiResult<HttpResponse> {
        self.require_host()?;
        self.runtime
            .execute(request, RedirectPolicy::Deny)
            .map_err(api_error_from_core)
    }

    fn signed_request(
        &self,
        profile: &DeviceProfile,
        request: &HttpRequest,
    ) -> ApiResult<HttpResponse> {
        self.require_host()?;
        let family = V103Signer::<CallbackSignatureBackend>::family_for_request(
            &request.method,
            &request.url,
        )
        .ok_or_else(|| {
            ApiError::new("signature_invalid", "No signing family matches this route.")
        })?;
        let input = SigningInput {
            method: request.method.clone(),
            url: request.url.clone(),
            body: request.body.clone(),
            profile: profile.clone(),
            family,
        };
        let signer = V103Signer::new(CallbackSignatureBackend::new(self.host.clone()));
        self.runtime
            .execute_signed(&signer, &input)
            .map_err(api_error_from_core)
    }

    fn commit_response_profile(
        &self,
        profile: &mut DeviceProfile,
        response: &HttpResponse,
    ) -> ApiResult<()> {
        merge_allowlisted_guest_cookies(profile, &response.headers).map_err(api_error_from_core)?;
        profile.validate().map_err(api_error_from_core)?;
        *lock_unpoison(&self.profile) = Some(profile.clone());
        Ok(())
    }

    fn ensure_active_profile(&self, force: bool) -> ApiResult<DeviceProfile> {
        let host = self.require_host()?;
        let now_ms = Self::timestamp_ms()?;
        let now_ms_u = u64::try_from(now_ms)
            .map_err(|_| ApiError::new("clock_invalid", "The system clock is invalid."))?;
        let snapshot = self.profile_snapshot()?;
        let pair = (snapshot.device_id.clone(), snapshot.install_id.clone());
        let activated = lock_unpoison(&self.activated_identity).as_ref() == Some(&pair);
        let last_check = self.last_active_check_ms.load(Ordering::Acquire);
        if !force
            && !snapshot.device_id.is_empty()
            && !snapshot.install_id.is_empty()
            && activated
            && now_ms_u.saturating_sub(last_check) < ACTIVE_CHECK_TTL_MS
        {
            return Ok(snapshot);
        }

        let _lifecycle = lock_unpoison(&self.lifecycle_lock);
        let mut profile = self.profile_snapshot()?;
        let device_protocol = V103DeviceProtocol::with_default_origins(
            CallbackRegistrationEncoder::new(host.clone()),
        );
        let was_registered = !profile.device_id.is_empty() && !profile.install_id.is_empty();

        if !was_registered {
            let request = device_protocol
                .build_registration_request(&profile, now_ms)
                .map_err(api_error_from_core)?;
            let response = self.unsigned_request(&request)?;
            if !(200..300).contains(&response.status) {
                return Err(ApiError::new(
                    "http_status",
                    "Device registration returned a non-success status.",
                ));
            }
            let registration = device_protocol
                .parse_registration_response(&response)
                .map_err(api_error_from_core)?;
            profile.device_id = registration.device_id;
            profile.install_id = registration.install_id;
            profile.klink_egdi = registration.klink_egdi;
            profile.registered_at =
                GoTime::parse(super::format_utc_timestamp((now_ms / 1000) as u64))
                    .map_err(|_| ApiError::new("clock_invalid", "Registration time is invalid."))?;
            merge_allowlisted_guest_cookies(&mut profile, &response.headers)
                .map_err(api_error_from_core)?;
            profile.validate().map_err(api_error_from_core)?;
            *lock_unpoison(&self.profile) = Some(profile.clone());
        }

        let pair = (profile.device_id.clone(), profile.install_id.clone());
        let activated = lock_unpoison(&self.activated_identity).as_ref() == Some(&pair);
        if force || !activated {
            let activation_time = Self::timestamp_ms()?;
            let request = device_protocol
                .build_activation_request(&profile, activation_time)
                .map_err(api_error_from_core)?;
            let response = self.unsigned_request(&request)?;
            device_protocol
                .validate_activation_response(&response)
                .map_err(api_error_from_core)?;
            merge_allowlisted_guest_cookies(&mut profile, &response.headers)
                .map_err(api_error_from_core)?;
            profile.validate().map_err(api_error_from_core)?;
            *lock_unpoison(&self.profile) = Some(profile.clone());
            *lock_unpoison(&self.activated_identity) = Some(pair);
        }

        let heartbeat_due = force
            || (was_registered
                && (profile.last_device_heartbeat_at == 0
                    || now_ms.saturating_sub(profile.last_device_heartbeat_at)
                        >= HEARTBEAT_INTERVAL_MS));
        if heartbeat_due {
            let attempt_time = Self::timestamp_ms()?;
            profile.last_device_heartbeat_attempt_at = attempt_time;
            *lock_unpoison(&self.profile) = Some(profile.clone());
            let request = device_protocol
                .build_heartbeat_request(&profile, attempt_time)
                .map_err(api_error_from_core)?;
            if let Ok(response) = self.unsigned_request(&request) {
                if (200..300).contains(&response.status)
                    && !core_runtime::protocol::is_v103_device_rejection(
                        response.status,
                        &response.body,
                    )
                {
                    if let Ok(refreshed) = device_protocol.parse_registration_response(&response) {
                        if refreshed.device_id == profile.device_id
                            && refreshed.install_id == profile.install_id
                        {
                            if !refreshed.klink_egdi.is_empty() {
                                profile.klink_egdi = refreshed.klink_egdi;
                            }
                            profile.last_device_heartbeat_at = attempt_time;
                            profile.last_device_heartbeat_attempt_at = attempt_time;
                            if merge_allowlisted_guest_cookies(&mut profile, &response.headers)
                                .is_ok()
                                && profile.validate().is_ok()
                            {
                                *lock_unpoison(&self.profile) = Some(profile.clone());
                            }
                        }
                    }
                }
            }
        }

        self.last_active_check_ms.store(now_ms_u, Ordering::Release);
        Ok(profile)
    }

    fn ensure_active_device_operation(&self) -> ApiResult<Value> {
        let profile = self.ensure_active_profile(true)?;
        Self::data_json(&json!({
            "active": !profile.device_id.is_empty() && !profile.install_id.is_empty(),
            "registered": !profile.device_id.is_empty() && !profile.install_id.is_empty(),
        }))
    }

    fn run_catalog_request<T, FBuild, FParse>(
        &self,
        build: FBuild,
        parse: FParse,
    ) -> ApiResult<Value>
    where
        T: Serialize,
        FBuild: FnOnce(
            &V103CatalogProtocol,
            &DeviceProfile,
            u64,
            u32,
        ) -> Result<HttpRequest, CoreError>,
        FParse: FnOnce(&V103CatalogProtocol, u16, &[u8]) -> Result<T, CoreError>,
    {
        let mut profile = self.ensure_active_profile(false)?;
        let (timestamp, nonce) = Self::request_clock()?;
        let protocol = V103CatalogProtocol::default();
        let request = build(&protocol, &profile, timestamp, nonce).map_err(api_error_from_core)?;
        let response = self.signed_request(&profile, &request)?;
        self.commit_response_profile(&mut profile, &response)?;
        let result =
            parse(&protocol, response.status, &response.body).map_err(api_error_from_core)?;
        Self::data_json(&result)
    }

    fn search_catalog(&self, args: &Value) -> ApiResult<Value> {
        let query = Self::required_string(args, "query")?;
        let cursor = Self::optional_string(args, "cursor");
        let page_size = args.get("page_size").and_then(Value::as_i64).unwrap_or(20);
        let options = CatalogSearchOptions {
            query,
            cursor,
            page_size,
            filters: None,
        };
        self.search_catalog_options(options)
    }

    fn search_catalog_with_options(&self, args: &Value) -> ApiResult<Value> {
        let source = Self::required_string(args, "options_json")?;
        let options: CatalogSearchOptions = serde_json::from_str(&source)
            .map_err(|_| ApiError::new("invalid_argument", "Search options JSON is malformed."))?;
        self.search_catalog_options(options)
    }

    fn search_catalog_options(&self, options: CatalogSearchOptions) -> ApiResult<Value> {
        self.run_catalog_request(
            |protocol, profile, timestamp, nonce| {
                protocol.build_search_request(profile, &options, timestamp, nonce)
            },
            |protocol, status, body| protocol.parse_search_response(status, body),
        )
    }

    fn search_suggestions(&self, args: &Value) -> ApiResult<Value> {
        let prefix = Self::required_string(args, "prefix")?;
        self.run_catalog_request(
            |protocol, profile, timestamp, nonce| {
                protocol.build_search_suggestions_request(profile, &prefix, timestamp, nonce)
            },
            |protocol, status, body| protocol.parse_search_suggestions_response(status, body),
        )
    }

    fn search_cues(&self) -> ApiResult<Value> {
        self.run_catalog_request(
            |protocol, profile, timestamp, nonce| {
                protocol.build_search_cues_request(profile, timestamp, nonce)
            },
            |protocol, status, body| protocol.parse_search_cues_response(status, body),
        )
    }

    fn hot_search(&self) -> ApiResult<Value> {
        self.run_catalog_request(
            |protocol, profile, timestamp, nonce| {
                protocol.build_hot_search_request(profile, timestamp, nonce)
            },
            |protocol, status, body| protocol.parse_hot_search_response(status, body),
        )
    }

    fn catalog_album(&self, args: &Value) -> ApiResult<Value> {
        let album_id = Self::required_string(args, "album_id")?;
        self.run_catalog_request(
            |protocol, profile, timestamp, nonce| {
                protocol.build_album_request(profile, &album_id, timestamp, nonce)
            },
            |protocol, status, body| protocol.parse_album_response(status, body, &album_id),
        )
    }

    fn series_detail(&self, args: &Value) -> ApiResult<Value> {
        let series_id = Self::required_string(args, "series_id")?;
        self.run_catalog_request(
            |protocol, profile, timestamp, _nonce| {
                protocol.build_series_detail_request(profile, &series_id, timestamp)
            },
            |protocol, status, body| protocol.parse_series_detail_response(status, body),
        )
    }

    fn series_seasons(&self, args: &Value) -> ApiResult<Value> {
        let series_id = Self::required_string(args, "series_id")?;
        let session_id = Self::random_uuid()?;
        self.run_catalog_request(
            |protocol, profile, timestamp, nonce| {
                protocol.build_series_seasons_request(
                    profile,
                    &series_id,
                    &session_id,
                    timestamp,
                    nonce,
                )
            },
            |protocol, status, body| protocol.parse_series_seasons_response(status, body),
        )
    }

    fn series_recommendations(&self, args: &Value) -> ApiResult<Value> {
        let series_id = Self::required_string(args, "series_id")?;
        let session_id = Self::random_uuid()?;
        self.run_catalog_request(
            |protocol, profile, timestamp, nonce| {
                protocol.build_series_recommendations_request(
                    profile,
                    &series_id,
                    &session_id,
                    timestamp,
                    nonce,
                )
            },
            |protocol, status, body| protocol.parse_series_recommendations_response(status, body),
        )
    }

    fn random_uuid() -> ApiResult<String> {
        let mut bytes = [0_u8; 16];
        getrandom::getrandom(&mut bytes).map_err(|_| {
            ApiError::new(
                "entropy_unavailable",
                "Session identity entropy is unavailable.",
            )
        })?;
        super::uuid_v4(&bytes).ok_or_else(|| {
            ApiError::new(
                "entropy_unavailable",
                "Session identity could not be represented.",
            )
        })
    }

    fn series_batch(&self, args: &Value) -> ApiResult<Value> {
        let source = Self::required_string(args, "series_ids_json")?;
        let series_ids: Vec<String> = serde_json::from_str(&source).map_err(|_| {
            ApiError::new(
                "invalid_argument",
                "Series IDs JSON must be an array of strings.",
            )
        })?;
        let host = self.require_host()?;
        let profile = self.profile_snapshot()?;
        let timestamp = Self::request_clock()?.0;
        let protocol = V103CatalogProtocol::default();
        let plan = V103CatalogProtocol::resolve_series_batch_plan(
            &series_ids,
            SERIES_BATCH_REQUEST_BUDGET,
        )
        .map_err(api_error_from_core)?;
        let device_protocol = V103DeviceProtocol::with_default_origins(
            CallbackRegistrationEncoder::new(host.clone()),
        );
        let signer = V103Signer::new(CallbackSignatureBackend::new(self.host.clone()));
        let operation = self
            .runtime
            .begin_operation()
            .map_err(api_error_from_core)?;
        let mut batch = operation
            .begin_catalog_series_batch(&plan)
            .map_err(api_error_from_core)?;
        let result = batch
            .execute_series_batch(
                &protocol,
                &device_protocol,
                self,
                &profile,
                &signer,
                timestamp,
            )
            .map_err(api_error_from_core)?;
        Self::data_json(&result.items)
    }
}

impl SeriesBatchDeviceLifecycleHost for Client {
    fn prepare_profile(
        &self,
        candidate: &DeviceProfile,
        now_ms: i64,
        action: &mut dyn FnMut(
            DeviceLifecycleAction,
            &DeviceProfile,
        ) -> Result<DeviceProfile, CoreError>,
    ) -> Result<DeviceProfile, CoreError> {
        candidate.validate()?;
        let _lifecycle = lock_unpoison(&self.lifecycle_lock);
        let mut active = lock_unpoison(&self.profile)
            .as_ref()
            .cloned()
            .unwrap_or_else(|| candidate.clone());
        active.validate()?;

        if active.device_id.is_empty() || active.install_id.is_empty() {
            active = action(DeviceLifecycleAction::Register, &active)?;
            active.validate()?;
            if active.device_id.is_empty() || active.install_id.is_empty() {
                return Err(CoreError::new(
                    ErrorCode::DeviceRegistration,
                    "ffi.lifecycle.registration_unregistered",
                ));
            }
            *lock_unpoison(&self.profile) = Some(active.clone());
            *lock_unpoison(&self.activated_identity) = None;
        }

        let heartbeat_due = active.last_device_heartbeat_at == 0
            || now_ms.saturating_sub(active.last_device_heartbeat_at) >= HEARTBEAT_INTERVAL_MS;
        if heartbeat_due {
            let mut attempted = active.clone();
            attempted.last_device_heartbeat_attempt_at = now_ms;
            *lock_unpoison(&self.profile) = Some(attempted.clone());
            match action(DeviceLifecycleAction::Heartbeat, &attempted) {
                Ok(mut refreshed) => {
                    refreshed.last_device_heartbeat_at = now_ms;
                    refreshed.last_device_heartbeat_attempt_at = now_ms;
                    refreshed.validate()?;
                    active = refreshed;
                    *lock_unpoison(&self.profile) = Some(active.clone());
                }
                Err(error) if error.code() == ErrorCode::Canceled => return Err(error),
                Err(_) => {
                    active.last_device_heartbeat_attempt_at = now_ms;
                    *lock_unpoison(&self.profile) = Some(active.clone());
                }
            }
        }

        let identity = (active.device_id.clone(), active.install_id.clone());
        if lock_unpoison(&self.activated_identity).as_ref() != Some(&identity) {
            active = action(DeviceLifecycleAction::Activate, &active)?;
            active.validate()?;
            *lock_unpoison(&self.profile) = Some(active.clone());
            *lock_unpoison(&self.activated_identity) = Some(identity);
        }
        self.last_active_check_ms
            .store(now_ms as u64, Ordering::Release);
        Ok(active)
    }

    fn recover_rejected_profile(
        &self,
        rejected: &DeviceProfile,
        fresh_candidate: &DeviceProfile,
        register: &mut dyn FnMut(&DeviceProfile) -> Result<DeviceProfile, CoreError>,
    ) -> Result<DeviceProfile, CoreError> {
        let _lifecycle = lock_unpoison(&self.lifecycle_lock);
        let current = lock_unpoison(&self.profile)
            .as_ref()
            .cloned()
            .unwrap_or_else(|| rejected.clone());
        current.validate()?;
        if current != *rejected {
            if !current.device_id.is_empty()
                && !current.install_id.is_empty()
                && (current.device_id != rejected.device_id
                    || current.install_id != rejected.install_id)
            {
                return Ok(current);
            }
            return Err(CoreError::new(
                ErrorCode::DeviceRegistration,
                "ffi.lifecycle.recovery_generation_changed",
            ));
        }
        fresh_candidate.validate()?;
        let replacement = register(fresh_candidate)?;
        replacement.validate()?;
        if replacement.device_id.is_empty()
            || replacement.install_id.is_empty()
            || (replacement.device_id == rejected.device_id
                && replacement.install_id == rejected.install_id)
        {
            return Err(CoreError::new(
                ErrorCode::DeviceRegistration,
                "ffi.lifecycle.recovery_identity_unchanged",
            ));
        }
        *lock_unpoison(&self.profile) = Some(replacement.clone());
        *lock_unpoison(&self.activated_identity) = None;
        self.last_active_check_ms.store(0, Ordering::Release);
        Ok(replacement)
    }
}

fn merge_allowlisted_guest_cookies(
    profile: &mut DeviceProfile,
    headers: &[(String, String)],
) -> Result<(), CoreError> {
    for (name, value) in headers {
        if !name.eq_ignore_ascii_case("set-cookie") {
            continue;
        }
        let Some((cookie_name, raw_value)) = value.split_once('=') else {
            continue;
        };
        let cookie_name = cookie_name.trim();
        if !matches!(cookie_name, "ttreq" | "store-region" | "store-region-src") {
            continue;
        }
        let cookie_value = raw_value.split(';').next().unwrap_or_default().trim();
        if cookie_value.len() > 4096
            || cookie_value.chars().any(char::is_control)
            || cookie_value.contains(';')
        {
            return Err(CoreError::new(
                ErrorCode::DeviceRegistration,
                "ffi.lifecycle.guest_cookie_invalid",
            ));
        }
        match cookie_name {
            "ttreq" => profile.ttreq = cookie_value.to_owned(),
            "store-region" => profile.store_region = cookie_value.to_owned(),
            "store-region-src" => profile.store_region_src = cookie_value.to_owned(),
            _ => {}
        }
    }
    profile.validate()
}
