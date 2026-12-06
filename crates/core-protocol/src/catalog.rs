//! V103 catalog search wire adapter and bounded response parsers.
//! This first M3 vertical slice implements search, suggestions and search cues.

use std::collections::HashSet;

use md5::{Digest, Md5};

use core_model::{
    CatalogItem, CatalogPage, CatalogSearchOptions, CoreError, DeviceProfile, ErrorCode, GoTime,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::transport::{HttpRequest, parse_absolute_url};

const DEFAULT_API_ORIGIN: &str = "https://api5-normal-sinfonlinea.fqnovel.com";
const ALBUM_PATH: &str = "/novel/player/album_detail/v1/";
const SEARCH_PATH: &str = "/reading/bookapi/search/tab/v";
const SUGGESTIONS_PATH: &str = "/reading/bookapi/search/suggest/v1/";
const CUES_PATH: &str = "/reading/bookapi/search/cue/v1/";
const HOT_SEARCH_PATH: &str = "/reading/bookapi/plan/v1/";
const SERIES_SEASONS_PATH: &str = "/reading/bookapi/plan/v1/";
const SERIES_SEASONS_SHOW_TYPE: i64 = 547;
const SERIES_SEASONS_CELL_LIMIT: usize = 128;
const SERIES_SEASONS_ROW_LIMIT: usize = 100;
const SERIES_RECOMMENDATIONS_SHOW_TYPE: i64 = 160;
const SERIES_RECOMMENDATIONS_ROW_LIMIT: usize = 100;
const RESPONSE_LIMIT: usize = 8 * 1024 * 1024;
const COLLECTION_LIMIT: usize = 100;
const FILTER_LIMIT: usize = 16;
const SEARCH_FILTERS: [&str; 5] = [
    "content_type_short_play",
    "content_type_dynamic_comic",
    "content_type_ai_dynamic_comic",
    "content_type_long_video",
    "search_range_unread",
];

/// One structured search suggestion returned by the v1.0.3 service.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CatalogSuggestion {
    pub text: String,
    pub keyword: String,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub kind: i64,
}

/// One season row in a public album or series-season response.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CatalogAlbumSeason {
    pub series_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub index: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover_url: String,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub episode_count: i64,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub status: i64,
}

/// Public album metadata and its ordered, deduplicated season rows.
/// `cover_expires_at` intentionally serializes the Go zero time when absent.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CatalogAlbum {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover_url: String,
    pub cover_expires_at: GoTime,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub season_count: i64,
    #[serde(default)]
    pub seasons: Vec<CatalogAlbumSeason>,
}

/// The selected related-work cell returned on a series detail page.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CatalogSeriesRecommendations {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cell_title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub session_id: String,
    pub items: Vec<CatalogItem>,
}

fn is_zero_i64(value: &i64) -> bool {
    *value == 0
}

/// Bounded result of the v1.0.3 search landing page.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CatalogHotSearch {
    pub guesses: Vec<CatalogHotItem>,
    pub boards: Vec<CatalogHotBoard>,
}

/// A themed hot-search board.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CatalogHotBoard {
    pub name: String,
    pub items: Vec<CatalogHotItem>,
    pub topics: Vec<CatalogHotTopic>,
}

/// A ranked work in a guess list or hot-search board.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CatalogHotItem {
    pub position: usize,
    pub series_id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cover_url: String,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub episode_count: i64,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub content_type: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub search_score: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub heat: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tag: String,
}

/// A query topic shown within a hot-search board.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CatalogHotTopic {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub query: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub heat: String,
}

/// Request builder/parser for the pinned v1.0.3 catalog endpoints in this slice.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct V103CatalogProtocol {
    pub api_origin: String,
    pub device_type: String,
}

impl Default for V103CatalogProtocol {
    fn default() -> Self {
        Self {
            api_origin: DEFAULT_API_ORIGIN.to_owned(),
            device_type: "phone".to_owned(),
        }
    }
}

impl V103CatalogProtocol {
    /// Builds the ordered search GET. Time and request nonce are injected for deterministic tests.
    pub fn build_search_request(
        &self,
        profile: &DeviceProfile,
        options: &CatalogSearchOptions,
        timestamp_ms: u64,
        request_nonce: u32,
    ) -> Result<HttpRequest, CoreError> {
        let query = options.query.trim();
        if query.is_empty() || query.len() > 256 || has_control_chars(query) {
            return Err(invalid("catalog.search.query"));
        }
        let page_size = if options.page_size == 0 {
            20
        } else {
            options.page_size
        };
        if !(1..=50).contains(&page_size) {
            return Err(invalid("catalog.search.page_size"));
        }
        if options.cursor.len() > 1024 || has_control_chars(&options.cursor) {
            return Err(invalid("catalog.search.cursor"));
        }
        let offset = if options.cursor.is_empty() {
            0
        } else {
            options
                .cursor
                .parse::<u64>()
                .map_err(|_| invalid("catalog.search.cursor"))?
        };
        let filters = normalize_filters(options.filters.as_deref().unwrap_or_default())?;
        let mut pairs = self.device_query_pairs(profile)?;
        pairs.extend([
            ("query".to_owned(), query.to_owned()),
            ("tab_type".to_owned(), "11".to_owned()),
            ("count".to_owned(), page_size.to_string()),
            ("offset".to_owned(), offset.to_string()),
            ("use_correct".to_owned(), "true".to_owned()),
            ("bookshelf_search_plan".to_owned(), "4".to_owned()),
            ("search_source".to_owned(), "1".to_owned()),
            ("tab_name".to_owned(), "feed".to_owned()),
            ("bookstore_tab".to_owned(), "16".to_owned()),
            ("user_is_login".to_owned(), "0".to_owned()),
        ]);
        if !filters.is_empty() {
            pairs.push(("selected_items".to_owned(), filters));
        }
        self.build_get(SEARCH_PATH, pairs, profile, timestamp_ms, request_nonce)
    }

    /// Builds the structured/plain suggestion GET.
    pub fn build_search_suggestions_request(
        &self,
        profile: &DeviceProfile,
        prefix: &str,
        timestamp_ms: u64,
        request_nonce: u32,
    ) -> Result<HttpRequest, CoreError> {
        let prefix = prefix.trim();
        if prefix.is_empty() || prefix.len() > 128 || has_control_chars(prefix) {
            return Err(invalid("catalog.suggestions.prefix"));
        }
        let mut pairs = self.device_query_pairs(profile)?;
        pairs.extend([
            ("q".to_owned(), prefix.to_owned()),
            ("count".to_owned(), "10".to_owned()),
            ("search_source".to_owned(), "1".to_owned()),
            ("user_is_login".to_owned(), "0".to_owned()),
        ]);
        self.build_get(
            SUGGESTIONS_PATH,
            pairs,
            profile,
            timestamp_ms,
            request_nonce,
        )
    }

    /// Builds the search-box cue GET.
    pub fn build_search_cues_request(
        &self,
        profile: &DeviceProfile,
        timestamp_ms: u64,
        request_nonce: u32,
    ) -> Result<HttpRequest, CoreError> {
        let mut pairs = self.device_query_pairs(profile)?;
        pairs.extend([
            ("cue_type".to_owned(), "1".to_owned()),
            ("limit".to_owned(), "20".to_owned()),
            ("search_source".to_owned(), "1".to_owned()),
            ("tab_name".to_owned(), "feed".to_owned()),
            ("user_is_login".to_owned(), "0".to_owned()),
        ]);
        self.build_get(CUES_PATH, pairs, profile, timestamp_ms, request_nonce)
    }

    /// Parses the short-play search tab and its next-offset cursor.
    pub fn parse_search_response(
        &self,
        status_code: u16,
        body: &[u8],
    ) -> Result<CatalogPage, CoreError> {
        check_response(status_code, body, "catalog.search.parse")?;
        let root: Value =
            serde_json::from_slice(body).map_err(|_| protocol("catalog.search.decode"))?;
        let code = wire_string(root.get("code"))?;
        if !code.is_empty() && code != "0" {
            return Err(protocol("catalog.search.service_code"));
        }

        let tabs = array(root.get("search_tabs"), "catalog.search.tabs")?;
        let mut page = CatalogPage {
            items: Some(Vec::new()),
            cursor: String::new(),
            has_more: false,
        };
        for tab in tabs {
            let object = tab
                .as_object()
                .ok_or_else(|| protocol("catalog.search.tab"))?;
            if integer(object.get("tab_type"))? != Some(11) {
                continue;
            }
            page.has_more = bool_value(object.get("has_more"), "catalog.search.has_more")?;
            let next_offset = integer(object.get("next_offset"))?.unwrap_or(0);
            if next_offset > 0 {
                page.cursor = next_offset.to_string();
            }
            let rows = array(object.get("data"), "catalog.search.rows")?;
            for row in rows {
                let row_object = row
                    .as_object()
                    .ok_or_else(|| protocol("catalog.search.row"))?;
                for video in object_list(row_object.get("video_data"), "catalog.search.video_data")?
                {
                    self.append_search_video(&mut page, video)?;
                }
            }
        }
        if page.has_more && page.cursor.is_empty() {
            return Err(protocol("catalog.search.missing_cursor"));
        }
        if !page.has_more {
            page.cursor.clear();
        }
        Ok(page)
    }

    /// Prefers structured suggestions and falls back to plain strings if none are usable.
    pub fn parse_search_suggestions_response(
        &self,
        status_code: u16,
        body: &[u8],
    ) -> Result<Vec<CatalogSuggestion>, CoreError> {
        check_response(status_code, body, "catalog.suggestions.parse")?;
        let root: Value =
            serde_json::from_slice(body).map_err(|_| protocol("catalog.suggestions.decode"))?;
        let code = wire_string(root.get("code"))?;
        if !code.is_empty() && code != "0" {
            return Err(protocol("catalog.suggestions.service_code"));
        }
        let data = root
            .get("data")
            .and_then(Value::as_object)
            .ok_or_else(|| protocol("catalog.suggestions.data"))?;
        for key in ["query_result_v2", "suggest_result"] {
            let rows = array(data.get(key), "catalog.suggestions.rows")?;
            let mut result = Vec::new();
            for row in rows {
                let object = row
                    .as_object()
                    .ok_or_else(|| protocol("catalog.suggestions.row"))?;
                let text = object
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                if text.is_empty() {
                    continue;
                }
                let raw_keyword = object
                    .get("keyword")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim();
                let keyword = if is_decimal(raw_keyword) && raw_keyword.len() <= 40 {
                    raw_keyword.to_owned()
                } else {
                    text.to_owned()
                };
                let kind = integer(object.get("word_type"))?.unwrap_or(0);
                result.push(CatalogSuggestion {
                    text: text.to_owned(),
                    keyword,
                    kind,
                });
                if result.len() > COLLECTION_LIMIT {
                    return Err(protocol("catalog.suggestions.limit"));
                }
            }
            if !result.is_empty() {
                return Ok(result);
            }
        }

        let plain = array(data.get("query_result"), "catalog.suggestions.plain")?;
        let mut result = Vec::new();
        for row in plain {
            let text = row
                .as_str()
                .ok_or_else(|| protocol("catalog.suggestions.plain_row"))?
                .trim();
            if !text.is_empty() {
                result.push(CatalogSuggestion {
                    text: text.to_owned(),
                    keyword: text.to_owned(),
                    kind: 0,
                });
            }
            if result.len() > COLLECTION_LIMIT {
                return Err(protocol("catalog.suggestions.limit"));
            }
        }
        Ok(result)
    }

    /// Returns a non-null vector of search-box prompt labels.
    pub fn parse_search_cues_response(
        &self,
        status_code: u16,
        body: &[u8],
    ) -> Result<Vec<String>, CoreError> {
        check_response(status_code, body, "catalog.cues.parse")?;
        let root: Value =
            serde_json::from_slice(body).map_err(|_| protocol("catalog.cues.decode"))?;
        let code = wire_string(root.get("code"))?;
        if !code.is_empty() && code != "0" {
            return Err(protocol("catalog.cues.service_code"));
        }
        array(root.get("data_v1"), "catalog.cues.rows")?
            .iter()
            .map(|row| {
                row.as_object()
                    .and_then(|object| object.get("text"))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| protocol("catalog.cues.row"))
            })
            .collect()
    }

    /// Builds the signed v1.0.6 album-detail POST using the pinned v1.0.3 request profile.
    pub fn build_album_request(
        &self,
        profile: &DeviceProfile,
        album_id: &str,
        timestamp_ms: u64,
        request_nonce: u32,
    ) -> Result<HttpRequest, CoreError> {
        if !valid_catalog_series_id(album_id) {
            return Err(invalid("catalog.album.id"));
        }
        let pairs = self.device_query_pairs(profile)?;
        let body = serde_json::to_vec(&serde_json::json!({
            "album_id": album_id,
            "biz_param": { "video_platform": 3 },
            "need_video_detail_info": true,
            "series_ids": [],
        }))
        .map_err(|_| protocol("catalog.album.request_body"))?;
        self.build_post(
            ALBUM_PATH,
            pairs,
            profile,
            timestamp_ms,
            request_nonce,
            body,
        )
    }

    /// Parses album_data as either an object or a JSON-encoded object string.
    /// The selected series_list is preferred; video_list is used only when it
    /// is absent or null, matching the Go Core fallback contract.
    pub fn parse_album_response(
        &self,
        status_code: u16,
        body: &[u8],
        requested_id: &str,
    ) -> Result<CatalogAlbum, CoreError> {
        check_response(status_code, body, "catalog.album.parse")?;
        if !valid_catalog_series_id(requested_id) {
            return Err(invalid("catalog.album.requested_id"));
        }
        let root: Value =
            serde_json::from_slice(body).map_err(|_| protocol("catalog.album.decode"))?;
        let code = wire_string(root.get("code"))?;
        if !code.is_empty() && code != "0" {
            return Err(protocol("catalog.album.service_code"));
        }
        let data = root
            .get("data")
            .and_then(Value::as_object)
            .ok_or_else(|| protocol("catalog.album.data"))?;
        let album_value = match data.get("album_data") {
            Some(Value::Object(_)) => data
                .get("album_data")
                .cloned()
                .ok_or_else(|| protocol("catalog.album.album_data"))?,
            Some(Value::String(encoded)) => serde_json::from_str::<Value>(encoded.trim())
                .map_err(|_| protocol("catalog.album.album_data_decode"))?,
            _ => return Err(protocol("catalog.album.album_data")),
        };
        let object = album_value
            .as_object()
            .ok_or_else(|| protocol("catalog.album.album_data_object"))?;

        let mut id = preferred_wire_string(object.get("album_id_str"), object.get("album_id"))?;
        if id.trim().is_empty() {
            id = requested_id.to_owned();
        }
        id = id.trim().to_owned();
        if id != requested_id || !valid_catalog_series_id(&id) {
            return Err(protocol("catalog.album.id_mismatch"));
        }

        let title = strict_optional_text(object.get("album_title"), "catalog.album.title")?
            .trim()
            .to_owned();
        let description =
            strict_optional_text(object.get("album_intro"), "catalog.album.description")?
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
        let cover_url = strict_optional_text(object.get("album_cover"), "catalog.album.cover_url")?
            .trim()
            .to_owned();
        if title.len() > 512
            || description.len() > 4096
            || has_control_chars(&title)
            || has_control_chars(&description)
        {
            return Err(protocol("catalog.album.metadata"));
        }
        validate_season_cover_url(&cover_url).map_err(|_| protocol("catalog.album.cover_url"))?;

        let season_count = bounded_wire_int(
            object.get("season_cnt"),
            1_000,
            "catalog.album.season_count",
        )?;
        let season_rows_value = match object.get("series_list") {
            None | Some(Value::Null) => object.get("video_list"),
            value => value,
        };
        let season_rows = object_list_limited(season_rows_value, 100, "catalog.album.seasons")?;
        let mut seasons = Vec::with_capacity(season_rows.len());
        let mut seen = HashSet::with_capacity(season_rows.len());
        for (index, row) in season_rows.iter().enumerate() {
            let row = row
                .as_object()
                .ok_or_else(|| protocol("catalog.album.season_row"))?;
            let series_id = preferred_wire_string(row.get("series_id_str"), row.get("series_id"))?
                .trim()
                .to_owned();
            if series_id.is_empty() {
                continue;
            }
            if !valid_catalog_series_id(&series_id) {
                return Err(protocol("catalog.album.season_id"));
            }
            let season_title =
                strict_optional_text(row.get("series_title"), "catalog.album.season_title")?
                    .trim()
                    .to_owned();
            let season_cover =
                strict_optional_text(row.get("series_cover"), "catalog.album.season_cover")?
                    .trim()
                    .to_owned();
            if season_title.len() > 512 || has_control_chars(&season_title) {
                return Err(protocol("catalog.album.season_title"));
            }
            validate_season_cover_url(&season_cover)
                .map_err(|_| protocol("catalog.album.season_cover"))?;
            let season_index =
                bounded_wire_int(row.get("season_index"), 1_000, "catalog.album.season_index")?;
            let episode_count = bounded_wire_int(
                row.get("episode_cnt"),
                100_000,
                "catalog.album.episode_count",
            )?;
            let status =
                bounded_wire_int(row.get("series_status"), 255, "catalog.album.season_status")?;
            // Validate every row before de-duplicating, as Go validates each
            // row's metadata before retaining the first occurrence.
            if seen.insert(series_id.clone()) {
                seasons.push(CatalogAlbumSeason {
                    series_id,
                    title: season_title,
                    index: season_index,
                    cover_url: season_cover,
                    episode_count,
                    status,
                });
            }
            if index >= 100 {
                return Err(protocol("catalog.album.season_limit"));
            }
        }
        let season_count = if season_count == 0 {
            i64::try_from(seasons.len()).map_err(|_| protocol("catalog.album.season_count"))?
        } else {
            season_count
        };
        Ok(CatalogAlbum {
            id,
            title,
            description,
            cover_expires_at: cover_expiry(&cover_url).unwrap_or_default(),
            cover_url,
            season_count,
            seasons,
        })
    }

    /// Builds the pinned v1.0.3 detail-page season-row plan request.
    pub fn build_series_seasons_request(
        &self,
        profile: &DeviceProfile,
        series_id: &str,
        session_id: &str,
        timestamp_ms: u64,
        request_nonce: u32,
    ) -> Result<HttpRequest, CoreError> {
        if !valid_catalog_series_id(series_id) || !valid_v4_session_uuid(session_id) {
            return Err(invalid("catalog.series_seasons.request"));
        }
        let mut pairs = self.device_query_pairs(profile)?;
        pairs.extend([
            ("book_id".to_owned(), series_id.to_owned()),
            ("from".to_owned(), "single_col_same_ip_series".to_owned()),
            ("scene".to_owned(), "10".to_owned()),
            ("session_uuid".to_owned(), session_id.to_owned()),
            ("user_is_login".to_owned(), "0".to_owned()),
            ("filter_ids".to_owned(), series_id.to_owned()),
        ]);
        self.build_get(
            SERIES_SEASONS_PATH,
            pairs,
            profile,
            timestamp_ms,
            request_nonce,
        )
    }

    /// Parses only show_type=547 cells and preserves the upstream season ordering.
    pub fn parse_series_seasons_response(
        &self,
        status_code: u16,
        body: &[u8],
    ) -> Result<Vec<CatalogAlbumSeason>, CoreError> {
        check_response(status_code, body, "catalog.series_seasons.parse")?;
        let root: Value =
            serde_json::from_slice(body).map_err(|_| protocol("catalog.series_seasons.decode"))?;
        let code = wire_string(root.get("code"))?;
        if !code.is_empty() && code != "0" {
            return Err(protocol("catalog.series_seasons.service_code"));
        }
        let cells = object_list_limited(
            root.get("data"),
            SERIES_SEASONS_CELL_LIMIT,
            "catalog.series_seasons.cells",
        )?;
        let mut seasons = Vec::new();
        let mut total_rows = 0usize;
        for cell in cells {
            let object = cell
                .as_object()
                .ok_or_else(|| protocol("catalog.series_seasons.cell"))?;
            let show_type_text = wire_string(object.get("show_type"))?;
            let show_type = show_type_text
                .parse::<i64>()
                .map_err(|_| protocol("catalog.series_seasons.show_type"))?;
            if show_type < 0 {
                return Err(protocol("catalog.series_seasons.show_type"));
            }
            if show_type != SERIES_SEASONS_SHOW_TYPE {
                continue;
            }
            let rows = object_list_limited(
                object.get("video_data"),
                SERIES_SEASONS_ROW_LIMIT,
                "catalog.series_seasons.rows",
            )?;
            total_rows = total_rows
                .checked_add(rows.len())
                .ok_or_else(|| protocol("catalog.series_seasons.total_rows"))?;
            if total_rows > SERIES_SEASONS_ROW_LIMIT {
                return Err(protocol("catalog.series_seasons.total_rows"));
            }
            for row in rows {
                if let Some(season) = parse_series_season_row(row)? {
                    seasons.push(season);
                }
            }
        }
        Ok(seasons)
    }

    /// Builds the v1.0.3 related-work plan request for a series detail page.
    pub fn build_series_recommendations_request(
        &self,
        profile: &DeviceProfile,
        series_id: &str,
        session_id: &str,
        timestamp_ms: u64,
        request_nonce: u32,
    ) -> Result<HttpRequest, CoreError> {
        if !valid_catalog_series_id(series_id) || !valid_v4_session_uuid(session_id) {
            return Err(invalid("catalog.series_recommendations.request"));
        }
        let mut pairs = self.device_query_pairs(profile)?;
        pairs.extend([
            ("book_id".to_owned(), series_id.to_owned()),
            ("from".to_owned(), "select_panel_recommend".to_owned()),
            ("scene".to_owned(), "10".to_owned()),
            ("session_uuid".to_owned(), session_id.to_owned()),
            ("user_is_login".to_owned(), "0".to_owned()),
        ]);
        self.build_get(
            SERIES_SEASONS_PATH,
            pairs,
            profile,
            timestamp_ms,
            request_nonce,
        )
    }

    /// Prefers show_type=160; anonymous devices fall back to the first non-empty cell.
    pub fn parse_series_recommendations_response(
        &self,
        status_code: u16,
        body: &[u8],
    ) -> Result<CatalogSeriesRecommendations, CoreError> {
        check_response(status_code, body, "catalog.series_recommendations.parse")?;
        let root: Value = serde_json::from_slice(body)
            .map_err(|_| protocol("catalog.series_recommendations.decode"))?;
        let code = wire_string(root.get("code"))?;
        if !code.is_empty() && code != "0" {
            return Err(protocol("catalog.series_recommendations.service_code"));
        }
        let top_session = wire_string(root.get("session_id"))?;
        if top_session.len() > 256 || has_control_chars(&top_session) {
            return Err(protocol("catalog.series_recommendations.session_id"));
        }
        let cells = object_list_limited(
            root.get("data"),
            SERIES_SEASONS_CELL_LIMIT,
            "catalog.series_recommendations.cells",
        )?;

        // Preflight both possible lists because cell_data may be used when
        // video_data exists but contains no usable rows.
        let mut aggregate_rows = 0usize;
        for cell in &cells {
            let object = cell
                .as_object()
                .ok_or_else(|| protocol("catalog.series_recommendations.cell"))?;
            for key in ["video_data", "cell_data"] {
                let rows = object_list_limited(
                    object.get(key),
                    SERIES_RECOMMENDATIONS_ROW_LIMIT,
                    "catalog.series_recommendations.rows",
                )?;
                aggregate_rows = aggregate_rows
                    .checked_add(rows.len())
                    .ok_or_else(|| protocol("catalog.series_recommendations.total_rows"))?;
                if aggregate_rows > SERIES_RECOMMENDATIONS_ROW_LIMIT {
                    return Err(protocol("catalog.series_recommendations.total_rows"));
                }
            }
        }

        let mut fallback = None;
        for cell in &cells {
            let object = cell
                .as_object()
                .ok_or_else(|| protocol("catalog.series_recommendations.cell"))?;
            let show_type_text = wire_string(object.get("show_type"))?;
            let show_type = if show_type_text.is_empty() {
                0
            } else {
                show_type_text
                    .parse::<i64>()
                    .map_err(|_| protocol("catalog.series_recommendations.show_type"))?
            };
            if show_type < 0 {
                return Err(protocol("catalog.series_recommendations.show_type"));
            }
            let cell_title = strict_optional_text(
                object.get("cell_name"),
                "catalog.series_recommendations.cell_title",
            )?
            .trim()
            .to_owned();
            if cell_title.len() > 512 || has_control_chars(&cell_title) {
                return Err(protocol("catalog.series_recommendations.cell_title"));
            }
            let cell_session = wire_string(object.get("session_id"))?;
            if cell_session.len() > 256 || has_control_chars(&cell_session) {
                return Err(protocol("catalog.series_recommendations.session_id"));
            }
            let mut items = parse_recommendation_items(
                object.get("video_data"),
                "catalog.series_recommendations.video_data",
            )?;
            if items.is_empty() {
                items = parse_recommendation_items(
                    object.get("cell_data"),
                    "catalog.series_recommendations.cell_data",
                )?;
            }
            if items.is_empty() {
                continue;
            }
            let candidate = CatalogSeriesRecommendations {
                cell_title,
                session_id: if cell_session.is_empty() {
                    top_session.clone()
                } else {
                    cell_session
                },
                items,
            };
            if show_type == SERIES_RECOMMENDATIONS_SHOW_TYPE {
                return Ok(candidate);
            }
            if fallback.is_none() {
                fallback = Some(candidate);
            }
        }
        Ok(fallback.unwrap_or_default())
    }

    /// Builds the v1.0.3 hot-search landing request.
    pub fn build_hot_search_request(
        &self,
        profile: &DeviceProfile,
        timestamp_ms: u64,
        request_nonce: u32,
    ) -> Result<HttpRequest, CoreError> {
        let mut pairs = self.device_query_pairs(profile)?;
        pairs.extend([
            ("user_is_login".to_owned(), "0".to_owned()),
            ("bookstore_tab".to_owned(), "16".to_owned()),
            ("bookstore_tab_type".to_owned(), "16".to_owned()),
            ("scene".to_owned(), "10".to_owned()),
            ("limit".to_owned(), "0".to_owned()),
            ("tab_name".to_owned(), "feed".to_owned()),
            ("from".to_owned(), "search_input_page".to_owned()),
            ("query_history_removed".to_owned(), "false".to_owned()),
            ("offset".to_owned(), "0".to_owned()),
            ("search_middle_page_version".to_owned(), "4".to_owned()),
            ("search_source".to_owned(), "1".to_owned()),
            ("new_search_middle_page".to_owned(), "true".to_owned()),
            ("hot_word_exchange".to_owned(), "false".to_owned()),
        ]);
        self.build_get(HOT_SEARCH_PATH, pairs, profile, timestamp_ms, request_nonce)
    }

    /// Parses the hot-search plan, including JSON-string encoded Lynx cells.
    /// Every outer, nested and aggregate collection is bounded before mapping.
    pub fn parse_hot_search_response(
        &self,
        status_code: u16,
        body: &[u8],
    ) -> Result<CatalogHotSearch, CoreError> {
        check_response(status_code, body, "catalog.hot_search.parse")?;
        let root: Value =
            serde_json::from_slice(body).map_err(|_| protocol("catalog.hot_search.decode"))?;
        let code = wire_string(root.get("code"))?;
        if !code.is_empty() && code != "0" {
            return Err(protocol("catalog.hot_search.service_code"));
        }
        let outer_cells = array(root.get("data"), "catalog.hot_search.outer_cells")?;
        if outer_cells.len() > HOT_OUTER_LIMIT {
            return Err(protocol("catalog.hot_search.outer_cell_limit"));
        }

        let mut result = CatalogHotSearch::default();
        let mut aggregate_cells = 0usize;
        let mut aggregate_rows = 0usize;
        let mut aggregate_topics = 0usize;
        let mut aggregate_secondary = 0usize;
        let mut aggregate_boards = 0usize;

        for outer in outer_cells {
            let outer = outer
                .as_object()
                .ok_or_else(|| protocol("catalog.hot_search.outer_cell"))?;
            let Some(raw_lynx) = outer.get("lynx_data") else {
                continue;
            };
            if raw_lynx.is_null() {
                continue;
            }
            let lynx_value = match raw_lynx {
                Value::String(encoded) => serde_json::from_str::<Value>(encoded)
                    .map_err(|_| protocol("catalog.hot_search.lynx_decode"))?,
                Value::Array(_) => raw_lynx.clone(),
                _ => return Err(protocol("catalog.hot_search.lynx_type")),
            };
            let cells = lynx_value
                .as_array()
                .ok_or_else(|| protocol("catalog.hot_search.lynx_cells"))?;
            if cells.len() > HOT_CELL_LIMIT {
                return Err(protocol("catalog.hot_search.cell_limit"));
            }
            aggregate_cells = aggregate_cells.saturating_add(cells.len());
            if aggregate_cells > HOT_AGGREGATE_LIMIT {
                return Err(protocol("catalog.hot_search.aggregate_cell_limit"));
            }

            for cell in cells {
                let cell = cell
                    .as_object()
                    .ok_or_else(|| protocol("catalog.hot_search.cell"))?;
                let rows = array(cell.get("video_data"), "catalog.hot_search.rows")?;
                if rows.len() > HOT_ROW_LIMIT {
                    return Err(protocol("catalog.hot_search.row_limit"));
                }
                aggregate_rows = aggregate_rows.saturating_add(rows.len());
                if aggregate_rows > HOT_AGGREGATE_LIMIT {
                    return Err(protocol("catalog.hot_search.aggregate_row_limit"));
                }
                let parsed_rows = parse_hot_items(rows)?;
                if result.guesses.is_empty() && !parsed_rows.is_empty() {
                    result.guesses = parsed_rows;
                }

                let boards = array(cell.get("cell_data"), "catalog.hot_search.boards")?;
                if boards.len() > HOT_BOARD_LIMIT {
                    return Err(protocol("catalog.hot_search.board_limit"));
                }
                aggregate_boards = aggregate_boards.saturating_add(boards.len());
                if aggregate_boards > HOT_BOARD_LIMIT {
                    return Err(protocol("catalog.hot_search.aggregate_board_limit"));
                }
                for raw_board in boards {
                    let board = raw_board
                        .as_object()
                        .ok_or_else(|| protocol("catalog.hot_search.board"))?;
                    let nested_boards =
                        array(board.get("cell_data"), "catalog.hot_search.nested_boards")?;
                    if !nested_boards.is_empty() {
                        return Err(protocol("catalog.hot_search.nested_boards"));
                    }
                    let rows = array(board.get("video_data"), "catalog.hot_search.board_rows")?;
                    if rows.len() > HOT_ROW_LIMIT {
                        return Err(protocol("catalog.hot_search.row_limit"));
                    }
                    aggregate_rows = aggregate_rows.saturating_add(rows.len());
                    if aggregate_rows > HOT_AGGREGATE_LIMIT {
                        return Err(protocol("catalog.hot_search.aggregate_row_limit"));
                    }
                    let items = parse_hot_items(rows)?;

                    let raw_topics = array(board.get("video_topic"), "catalog.hot_search.topics")?;
                    if raw_topics.len() > HOT_TOPIC_LIMIT {
                        return Err(protocol("catalog.hot_search.topic_limit"));
                    }
                    aggregate_topics = aggregate_topics.saturating_add(raw_topics.len());
                    if aggregate_topics > HOT_AGGREGATE_LIMIT {
                        return Err(protocol("catalog.hot_search.aggregate_topic_limit"));
                    }
                    let mut topics = Vec::with_capacity(raw_topics.len());
                    for raw_topic in raw_topics {
                        let topic = raw_topic
                            .as_object()
                            .ok_or_else(|| protocol("catalog.hot_search.topic"))?;
                        let secondary = array(
                            topic.get("secondary_info_list"),
                            "catalog.hot_search.secondary",
                        )?;
                        if secondary.len() > HOT_TOPIC_LIMIT {
                            return Err(protocol("catalog.hot_search.secondary_limit"));
                        }
                        aggregate_secondary = aggregate_secondary.saturating_add(secondary.len());
                        if aggregate_secondary > HOT_AGGREGATE_LIMIT {
                            return Err(protocol("catalog.hot_search.aggregate_secondary_limit"));
                        }
                        topics.push(parse_hot_topic(topic, secondary)?);
                    }

                    if items.is_empty() && topics.is_empty() {
                        continue;
                    }
                    let name = board
                        .get("cell_name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    if name.len() > HOT_TEXT_LIMIT || has_control_chars(&name) {
                        return Err(protocol("catalog.hot_search.board_name"));
                    }
                    result.boards.push(CatalogHotBoard {
                        name,
                        items,
                        topics,
                    });
                }
            }
        }
        Ok(result)
    }

    fn append_search_video(&self, page: &mut CatalogPage, video: &Value) -> Result<(), CoreError> {
        let object = video
            .as_object()
            .ok_or_else(|| protocol("catalog.search.video"))?;
        let detail = object.get("video_detail").and_then(Value::as_object);
        let id = preferred_wire_string(object.get("series_id_str"), object.get("series_id"))?;
        let mut title = detail
            .and_then(|value| value.get("series_title"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        if title.is_empty() {
            title = object
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_owned();
        }
        if !id.is_empty() && !title.is_empty() {
            let detail = detail.ok_or_else(|| protocol("catalog.search.video_detail"))?;
            let mut episode_count = integer(detail.get("episode_cnt"))?.unwrap_or(0);
            if episode_count == 0 {
                episode_count = i64::try_from(
                    array(detail.get("video_list"), "catalog.search.video_list")?.len(),
                )
                .map_err(|_| protocol("catalog.search.episode_count"))?;
            }
            let cover = detail
                .get("series_cover")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let item = CatalogItem {
                id,
                title,
                description: detail
                    .get("series_intro")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
                cover_expires_at: cover_expiry(&cover).unwrap_or_default(),
                cover_url: cover,
                episode_count,
            };
            page.items.get_or_insert_with(Vec::new).push(item);
            if page.items.as_ref().map_or(0, |items| items.len()) > COLLECTION_LIMIT {
                return Err(protocol("catalog.search.items_limit"));
            }
            return Ok(());
        }

        let cards = detail.and_then(|value| value.get("video_detail_list"));
        for card in array(cards, "catalog.search.nested_cards")? {
            let object = card
                .as_object()
                .ok_or_else(|| protocol("catalog.search.nested_card"))?;
            let card_id =
                preferred_wire_string(object.get("series_id_str"), object.get("series_id"))?;
            let card_title = object
                .get("series_title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            if card_id.is_empty() || card_title.is_empty() {
                continue;
            }
            let cover = object
                .get("series_cover")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            page.items.get_or_insert_with(Vec::new).push(CatalogItem {
                id: card_id,
                title: card_title.to_owned(),
                description: object
                    .get("series_intro")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
                cover_expires_at: cover_expiry(&cover).unwrap_or_default(),
                cover_url: cover,
                episode_count: integer(object.get("episode_cnt"))?.unwrap_or(0),
            });
            if page.items.as_ref().map_or(0, |items| items.len()) > COLLECTION_LIMIT {
                return Err(protocol("catalog.search.items_limit"));
            }
        }
        Ok(())
    }

    fn device_query_pairs(
        &self,
        profile: &DeviceProfile,
    ) -> Result<Vec<(String, String)>, CoreError> {
        profile.validate().map_err(|_| invalid("catalog.profile"))?;
        if !valid_numeric_identity(&profile.device_id)
            || !valid_numeric_identity(&profile.install_id)
        {
            return Err(invalid("catalog.profile.registration"));
        }
        let (kind, pad_flag) = match self.device_type.as_str() {
            "" | "phone" => ("phone", "0"),
            "pad" => ("pad", "1"),
            _ => return Err(invalid("catalog.device_type")),
        };
        let device = &profile.device;
        Ok(vec![
            ("iid".to_owned(), profile.install_id.clone()),
            ("device_id".to_owned(), profile.device_id.clone()),
            ("ac".to_owned(), "wifi".to_owned()),
            ("channel".to_owned(), device.channel.clone()),
            ("aid".to_owned(), "8662".to_owned()),
            ("app_name".to_owned(), "novelread".to_owned()),
            ("cdid".to_owned(), profile.cdid.clone()),
            ("version_code".to_owned(), "73932".to_owned()),
            ("version_name".to_owned(), "7.3.9.32".to_owned()),
            ("device_platform".to_owned(), "android".to_owned()),
            ("os".to_owned(), "android".to_owned()),
            ("ssmix".to_owned(), "a".to_owned()),
            ("device_type".to_owned(), device.model.clone()),
            ("device_brand".to_owned(), device.brand.clone()),
            ("language".to_owned(), "zh".to_owned()),
            ("os_api".to_owned(), device.os_api.to_string()),
            ("os_version".to_owned(), device.os_version.clone()),
            ("manifest_version_code".to_owned(), "73932".to_owned()),
            ("resolution".to_owned(), device.resolution.clone()),
            ("dpi".to_owned(), device.dpi.to_string()),
            ("update_version_code".to_owned(), "73932".to_owned()),
            ("host_abi".to_owned(), "arm64-v8a".to_owned()),
            ("dragon_device_type".to_owned(), kind.to_owned()),
            ("pv_player".to_owned(), "73932".to_owned()),
            ("compliance_status".to_owned(), "0".to_owned()),
            ("need_personal_recommend".to_owned(), "1".to_owned()),
            ("player_so_load".to_owned(), "1".to_owned()),
            ("is_android_pad_screen".to_owned(), pad_flag.to_owned()),
            ("openudid".to_owned(), profile.openudid.clone()),
        ])
    }

    fn build_get(
        &self,
        path: &str,
        mut pairs: Vec<(String, String)>,
        profile: &DeviceProfile,
        timestamp_ms: u64,
        request_nonce: u32,
    ) -> Result<HttpRequest, CoreError> {
        if timestamp_ms == 0 || request_nonce > i32::MAX as u32 {
            return Err(invalid("catalog.request.clock"));
        }
        let origin = self.api_origin.trim().trim_end_matches('/');
        let parsed = parse_absolute_url(origin).ok_or_else(|| invalid("catalog.api_origin"))?;
        if parsed.scheme != "https" || parsed.path != "/" || !parsed.query.is_empty() {
            return Err(invalid("catalog.api_origin"));
        }
        pairs.push(("ts".to_owned(), (timestamp_ms / 1000).to_string()));
        pairs.push(("_rticket".to_owned(), timestamp_ms.to_string()));
        let query = pairs
            .iter()
            .map(|(key, value)| format!("{}={}", encode_component(key), encode_component(value)))
            .collect::<Vec<_>>()
            .join("&");
        let device = &profile.device;
        let mut headers = vec![
            (
                "Accept".to_owned(),
                "application/json; charset=utf-8,application/x-protobuf".to_owned(),
            ),
            ("X-Xs-From-Web".to_owned(), "0".to_owned()),
            (
                "x-vc-bdturing-sdk-version".to_owned(),
                "3.7.2.cn".to_owned(),
            ),
            (
                "User-Agent".to_owned(),
                format!(
                    "com.phoenix.read/73932 (Linux; U; Android {}; zh_CN; {}; Build/{}; Cronet/TTNetVersion:8d40f833 2026-03-03 QuicVersion:21ac1950 2025-11-18)",
                    device.os_version, device.model, device.build
                ),
            ),
            (
                "X-Reading-Request".to_owned(),
                format!("{timestamp_ms}-{request_nonce}"),
            ),
            ("x-ss-dp".to_owned(), "8662".to_owned()),
            ("lc".to_owned(), "101".to_owned()),
        ];
        if !profile.ttreq.is_empty() {
            headers.push(("Cookie".to_owned(), format!(
                "passport_csrf_token=; passport_csrf_token_default=; store-region={}; store-region-src={}; install_id={}; ttreq={}",
                profile.store_region, profile.store_region_src, profile.install_id, profile.ttreq
            )));
        }
        Ok(HttpRequest {
            method: "GET".to_owned(),
            url: format!("{origin}{path}?{query}"),
            headers,
            body: None,
            signed: true,
        })
    }

    fn build_post(
        &self,
        path: &str,
        mut pairs: Vec<(String, String)>,
        profile: &DeviceProfile,
        timestamp_ms: u64,
        request_nonce: u32,
        body: Vec<u8>,
    ) -> Result<HttpRequest, CoreError> {
        if timestamp_ms == 0 || request_nonce > i32::MAX as u32 {
            return Err(invalid("catalog.request.clock"));
        }
        let origin = self.api_origin.trim().trim_end_matches('/');
        let parsed = parse_absolute_url(origin).ok_or_else(|| invalid("catalog.api_origin"))?;
        if parsed.scheme != "https" || parsed.path != "/" || !parsed.query.is_empty() {
            return Err(invalid("catalog.api_origin"));
        }
        pairs.push(("ts".to_owned(), (timestamp_ms / 1000).to_string()));
        pairs.push(("_rticket".to_owned(), timestamp_ms.to_string()));
        let query = pairs
            .iter()
            .map(|(key, value)| format!("{}={}", encode_component(key), encode_component(value)))
            .collect::<Vec<_>>()
            .join("&");
        let device = &profile.device;
        let digest = Md5::digest(&body);
        let stub = digest
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect::<String>();
        let mut headers = vec![
            (
                "Accept".to_owned(),
                "application/json; charset=utf-8,application/x-protobuf".to_owned(),
            ),
            ("X-Xs-From-Web".to_owned(), "0".to_owned()),
            (
                "x-vc-bdturing-sdk-version".to_owned(),
                "3.7.2.cn".to_owned(),
            ),
            (
                "User-Agent".to_owned(),
                format!(
                    "com.phoenix.read/73932 (Linux; U; Android {}; zh_CN; {}; Build/{}; Cronet/TTNetVersion:8d40f833 2026-03-03 QuicVersion:21ac1950 2025-11-18)",
                    device.os_version, device.model, device.build
                ),
            ),
            (
                "X-Reading-Request".to_owned(),
                format!("{timestamp_ms}-{request_nonce}"),
            ),
            ("x-ss-dp".to_owned(), "8662".to_owned()),
            ("lc".to_owned(), "101".to_owned()),
            (
                "Content-Type".to_owned(),
                "application/json; charset=UTF-8".to_owned(),
            ),
            ("x-ss-stub".to_owned(), stub),
        ];
        if !profile.ttreq.is_empty() {
            headers.push((
                "Cookie".to_owned(),
                format!(
                    "passport_csrf_token=; passport_csrf_token_default=; store-region={}; store-region-src={}; install_id={}; ttreq={}",
                    profile.store_region, profile.store_region_src, profile.install_id, profile.ttreq
                ),
            ));
        }
        Ok(HttpRequest {
            method: "POST".to_owned(),
            url: format!("{origin}{path}?{query}"),
            headers,
            body: Some(body),
            signed: true,
        })
    }
}

fn valid_catalog_series_id(value: &str) -> bool {
    (4..=25).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn valid_v4_session_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36
        || [8, 13, 18, 23].iter().any(|index| bytes[*index] != b'-')
        || bytes.get(14) != Some(&b'4')
        || !matches!(bytes.get(19), Some(b'8' | b'9' | b'a' | b'b' | b'A' | b'B'))
    {
        return false;
    }
    bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| [8, 13, 18, 23].contains(&index) || byte.is_ascii_hexdigit())
}

fn object_list_limited<'a>(
    value: Option<&'a Value>,
    limit: usize,
    op: &str,
) -> Result<Vec<&'a Value>, CoreError> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Object(_)) => Ok(vec![value.ok_or_else(|| protocol(op))?]),
        Some(Value::Array(rows)) if rows.len() <= limit => {
            if rows.iter().any(|row| !row.is_object()) {
                return Err(protocol(op));
            }
            Ok(rows.iter().collect())
        }
        Some(Value::Array(_)) => Err(protocol(op)),
        _ => Err(protocol(op)),
    }
}

fn strict_optional_text(value: Option<&Value>, op: &str) -> Result<String, CoreError> {
    match value {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => Ok(text.clone()),
        _ => Err(protocol(op)),
    }
}

fn preferred_text(
    primary: Option<&Value>,
    secondary: Option<&Value>,
    op: &str,
) -> Result<String, CoreError> {
    let first = strict_optional_text(primary, op)?;
    if !first.is_empty() {
        return Ok(first);
    }
    strict_optional_text(secondary, op)
}

fn validate_season_cover_url(value: &str) -> Result<(), CoreError> {
    if value.is_empty() {
        return Ok(());
    }
    if value.len() > 2048 || has_control_chars(value) {
        return Err(protocol("catalog.series_seasons.cover_url"));
    }
    let parsed =
        parse_absolute_url(value).ok_or_else(|| protocol("catalog.series_seasons.cover_url"))?;
    if parsed.scheme != "http" && parsed.scheme != "https" {
        return Err(protocol("catalog.series_seasons.cover_url"));
    }
    Ok(())
}

fn bounded_wire_int(value: Option<&Value>, maximum: i64, op: &str) -> Result<i64, CoreError> {
    let text = wire_string(value)?;
    if text.is_empty() {
        return Ok(0);
    }
    if !is_decimal(&text) {
        return Err(protocol(op));
    }
    let parsed = text.parse::<i64>().map_err(|_| protocol(op))?;
    if parsed > maximum {
        return Err(protocol(op));
    }
    Ok(parsed)
}

fn parse_series_season_row(value: &Value) -> Result<Option<CatalogAlbumSeason>, CoreError> {
    let object = value
        .as_object()
        .ok_or_else(|| protocol("catalog.series_seasons.row"))?;
    let series_id = preferred_wire_string(object.get("series_id_str"), object.get("series_id"))?;
    if series_id.is_empty() {
        return Ok(None);
    }
    if !valid_catalog_series_id(&series_id) {
        return Err(protocol("catalog.series_seasons.series_id"));
    }
    let title = preferred_text(
        object.get("title"),
        object.get("series_title"),
        "catalog.series_seasons.title",
    )?
    .trim()
    .to_owned();
    if title.len() > 512 || has_control_chars(&title) {
        return Err(protocol("catalog.series_seasons.title"));
    }
    let cover_url = preferred_text(
        object.get("cover"),
        object.get("series_cover"),
        "catalog.series_seasons.cover_url",
    )?
    .trim()
    .to_owned();
    validate_season_cover_url(&cover_url)?;
    let episode_count = bounded_wire_int(
        object.get("episode_cnt"),
        100_000,
        "catalog.series_seasons.episode_count",
    )?;
    let index = bounded_wire_int(
        object.get("season_index"),
        1_000,
        "catalog.series_seasons.index",
    )?;
    let status = bounded_wire_int(
        object.get("series_status"),
        255,
        "catalog.series_seasons.status",
    )?;
    Ok(Some(CatalogAlbumSeason {
        series_id,
        title,
        index,
        cover_url,
        episode_count,
        status,
    }))
}

fn parse_recommendation_items(
    value: Option<&Value>,
    op: &str,
) -> Result<Vec<CatalogItem>, CoreError> {
    let rows = object_list_limited(value, SERIES_RECOMMENDATIONS_ROW_LIMIT, op)?;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let object = row
            .as_object()
            .ok_or_else(|| protocol("catalog.series_recommendations.row"))?;
        let mut id = preferred_wire_string(object.get("series_id_str"), object.get("series_id"))?;
        if id.is_empty() {
            id = wire_string(object.get("vid"))?;
        }
        let title = preferred_text(
            object.get("series_title"),
            object.get("title"),
            "catalog.series_recommendations.title",
        )?
        .trim()
        .to_owned();
        if id.is_empty() || title.is_empty() {
            continue;
        }
        if !valid_catalog_series_id(&id) || title.len() > 512 || has_control_chars(&title) {
            return Err(protocol("catalog.series_recommendations.identity"));
        }
        let description = strict_optional_text(
            object.get("series_intro"),
            "catalog.series_recommendations.description",
        )?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
        if description.len() > 4096 || has_control_chars(&description) {
            return Err(protocol("catalog.series_recommendations.description"));
        }
        let cover_url = preferred_text(
            object.get("series_cover"),
            object.get("cover"),
            "catalog.series_recommendations.cover_url",
        )?
        .trim()
        .to_owned();
        validate_season_cover_url(&cover_url)?;
        let episode_count = bounded_wire_int(
            object.get("episode_cnt"),
            100_000,
            "catalog.series_recommendations.episode_count",
        )?;
        items.push(CatalogItem {
            id,
            title,
            description,
            cover_expires_at: cover_expiry(&cover_url).unwrap_or_default(),
            cover_url,
            episode_count,
        });
    }
    Ok(items)
}

const HOT_OUTER_LIMIT: usize = 20;
const HOT_CELL_LIMIT: usize = 20;
const HOT_ROW_LIMIT: usize = 20;
const HOT_BOARD_LIMIT: usize = 20;
const HOT_TOPIC_LIMIT: usize = 20;
const HOT_TEXT_LIMIT: usize = 256;
const HOT_COVER_LIMIT: usize = 2048;
const HOT_AGGREGATE_LIMIT: usize = 400;

fn parse_hot_items(rows: &[Value]) -> Result<Vec<CatalogHotItem>, CoreError> {
    if rows.len() > HOT_ROW_LIMIT {
        return Err(protocol("catalog.hot_search.row_limit"));
    }
    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        let row = row
            .as_object()
            .ok_or_else(|| protocol("catalog.hot_search.row"))?;
        let series_id = wire_string(row.get("series_id"))?;
        if series_id.is_empty() || series_id == "0" {
            continue;
        }
        let title = row
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        if series_id.len() > 128
            || has_control_chars(&series_id)
            || title.is_empty()
            || title.len() > HOT_TEXT_LIMIT
            || has_control_chars(&title)
        {
            return Err(protocol("catalog.hot_search.row_identity"));
        }
        let cover = row
            .get("cover")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if cover.len() > HOT_COVER_LIMIT || has_control_chars(&cover) {
            return Err(protocol("catalog.hot_search.cover"));
        }
        if !cover.is_empty() {
            let parsed = parse_absolute_url(&cover)
                .ok_or_else(|| protocol("catalog.hot_search.cover_url"))?;
            if parsed.scheme != "http" && parsed.scheme != "https" {
                return Err(protocol("catalog.hot_search.cover_url"));
            }
        }
        let episode_count = hot_wire_integer(row.get("episode_cnt"))?;
        let content_type = hot_wire_integer(row.get("content_type"))?;
        if !(0..=100_000).contains(&episode_count) || !(0..=10_000).contains(&content_type) {
            return Err(protocol("catalog.hot_search.numeric_bounds"));
        }
        let tag = row
            .get("tag_info")
            .and_then(Value::as_object)
            .and_then(|info| info.get("text"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let search_score = row
            .get("card_tips")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let heat = row
            .get("rec_text")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        for text in [&tag, &search_score, &heat] {
            if text.len() > HOT_TEXT_LIMIT || has_control_chars(text) {
                return Err(protocol("catalog.hot_search.display_text"));
            }
        }
        result.push(CatalogHotItem {
            position: result.len() + 1,
            series_id,
            title,
            cover_url: cover,
            episode_count,
            content_type,
            search_score,
            heat,
            tag,
        });
    }
    Ok(result)
}

fn parse_hot_topic(
    topic: &serde_json::Map<String, Value>,
    secondary: &[Value],
) -> Result<CatalogHotTopic, CoreError> {
    let id = wire_string(topic.get("topic_id"))?;
    let title = topic
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned();
    if id.len() > HOT_TEXT_LIMIT
        || title.len() > HOT_TEXT_LIMIT
        || has_control_chars(&id)
        || has_control_chars(&title)
    {
        return Err(protocol("catalog.hot_search.topic_text"));
    }
    if id.is_empty() && title.is_empty() {
        return Ok(CatalogHotTopic::default());
    }
    let url = topic.get("url").and_then(Value::as_str).unwrap_or_default();
    let query = hot_query_parameter(url, "directQueryWord").unwrap_or_default();
    if query.len() > HOT_TEXT_LIMIT || has_control_chars(&query) {
        return Err(protocol("catalog.hot_search.topic_query"));
    }
    let heat = secondary
        .first()
        .and_then(Value::as_object)
        .and_then(|info| info.get("content"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    if heat.len() > HOT_TEXT_LIMIT || has_control_chars(&heat) {
        return Err(protocol("catalog.hot_search.topic_heat"));
    }
    Ok(CatalogHotTopic {
        id,
        title,
        query,
        heat,
    })
}

fn hot_wire_integer(value: Option<&Value>) -> Result<i64, CoreError> {
    match value {
        None | Some(Value::Null) => Ok(0),
        Some(Value::Number(number)) => number
            .as_i64()
            .ok_or_else(|| protocol("catalog.hot_search.integer")),
        Some(Value::String(text)) if text.is_empty() => Ok(0),
        Some(Value::String(text)) => text
            .parse::<i64>()
            .map_err(|_| protocol("catalog.hot_search.integer")),
        _ => Err(protocol("catalog.hot_search.integer")),
    }
}

fn hot_query_parameter(url: &str, key: &str) -> Option<String> {
    let query = url.split_once('?')?.1;
    for pair in query.split('&') {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        if name == key {
            return hot_percent_decode(value);
        }
    }
    None
}

fn hot_percent_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let high = hot_hex_nibble(bytes[index + 1])?;
                let low = hot_hex_nibble(bytes[index + 2])?;
                decoded.push((high << 4) | low);
                index += 3;
            }
            b'%' => return None,
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

fn hot_hex_nibble(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

fn normalize_filters(filters: &[String]) -> Result<String, CoreError> {
    if filters.len() > FILTER_LIMIT {
        return Err(invalid("catalog.search.filters"));
    }
    let mut seen = HashSet::new();
    let mut selected = Vec::new();
    for filter in filters {
        if !SEARCH_FILTERS.contains(&filter.as_str()) {
            return Err(invalid("catalog.search.filter"));
        }
        if seen.insert(filter.as_str()) {
            selected.push(filter.as_str());
        }
    }
    Ok(selected.join(","))
}

fn check_response(status_code: u16, body: &[u8], op: &str) -> Result<(), CoreError> {
    if !(200..300).contains(&status_code) {
        return Err(CoreError::new(ErrorCode::HttpStatus, op));
    }
    if body.len() > RESPONSE_LIMIT {
        return Err(CoreError::new(ErrorCode::ResponseTooLarge, op));
    }
    Ok(())
}

fn invalid(op: &str) -> CoreError {
    CoreError::new(ErrorCode::InvalidArgument, op)
}

fn protocol(op: &str) -> CoreError {
    CoreError::new(ErrorCode::Protocol, op)
}

fn has_control_chars(value: &str) -> bool {
    value.chars().any(char::is_control)
}

fn valid_numeric_identity(value: &str) -> bool {
    (4..=25).contains(&value.len())
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.bytes().any(|byte| byte != b'0')
}

fn is_decimal(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn array<'a>(value: Option<&'a Value>, op: &str) -> Result<&'a [Value], CoreError> {
    match value {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(rows)) if rows.len() <= COLLECTION_LIMIT => Ok(rows),
        Some(Value::Array(_)) => Err(protocol(op)),
        _ => Err(protocol(op)),
    }
}

fn object_list<'a>(value: Option<&'a Value>, op: &str) -> Result<Vec<&'a Value>, CoreError> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Object(_)) => Ok(vec![value.ok_or_else(|| protocol(op))?]),
        Some(Value::Array(rows)) if rows.len() <= COLLECTION_LIMIT => {
            if rows.iter().any(|row| !row.is_object()) {
                return Err(protocol(op));
            }
            Ok(rows.iter().collect())
        }
        Some(Value::Array(_)) => Err(protocol(op)),
        _ => Err(protocol(op)),
    }
}

fn wire_string(value: Option<&Value>) -> Result<String, CoreError> {
    match value {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => Ok(text.clone()),
        Some(Value::Number(number)) => Ok(number.to_string()),
        _ => Err(protocol("catalog.wire_string")),
    }
}

fn preferred_wire_string(
    primary: Option<&Value>,
    secondary: Option<&Value>,
) -> Result<String, CoreError> {
    let first = wire_string(primary)?;
    if !first.is_empty() {
        return Ok(first);
    }
    wire_string(secondary)
}

fn integer(value: Option<&Value>) -> Result<Option<i64>, CoreError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => number
            .as_i64()
            .map(Some)
            .ok_or_else(|| protocol("catalog.integer")),
        _ => Err(protocol("catalog.integer")),
    }
}

fn bool_value(value: Option<&Value>, op: &str) -> Result<bool, CoreError> {
    match value {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        _ => Err(protocol(op)),
    }
}

fn encode_component(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push_str(&format!("{byte:02X}"));
        }
    }
    encoded
}

fn cover_expiry(url: &str) -> Option<GoTime> {
    let (_, query) = url.split_once('?')?;
    let seconds = query
        .split('&')
        .filter_map(|part| part.split_once('='))
        .find_map(|(key, value)| (key == "x-expires").then_some(value))?
        .parse::<i64>()
        .ok()?;
    if seconds <= 0 {
        return None;
    }
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = day_seconds / 3_600;
    let minute = (day_seconds % 3_600) / 60;
    let second = day_seconds % 60;
    GoTime::parse(format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"
    ))
    .ok()
}

fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let z = days_since_epoch + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    (year + if month <= 2 { 1 } else { 0 }, month, day)
}

#[cfg(test)]
mod tests {
    use super::{CatalogAlbum, V103CatalogProtocol};
    use crate::transport::{
        CancellationToken, HttpClient, HttpResponse, RedirectPolicy, RequestBudget, RoundTripper,
        TransportLimits, parse_absolute_url,
    };
    use core_model::{CatalogSearchOptions, CoreError, DeviceProfile, ErrorCode};

    fn fixture_device_profile() -> Result<DeviceProfile, serde_json::Error> {
        serde_json::from_str(include_str!(
            "../../../fixtures/m3/registered_device_profile.json"
        ))
    }
    use std::sync::Arc;
    use std::time::Instant;

    struct FixtureServer;

    impl RoundTripper for FixtureServer {
        fn round_trip(
            &self,
            request: &crate::transport::HttpRequest,
            _cancel: &CancellationToken,
            _deadline: Instant,
            _limits: TransportLimits,
        ) -> Result<HttpResponse, CoreError> {
            let path = parse_absolute_url(&request.url)
                .map(|parsed| parsed.path)
                .unwrap_or_default();
            let body = match path.as_str() {
                "/novel/player/album_detail/v1/" => {
                    include_bytes!("../../../fixtures/m3/catalog_album_response.json").to_vec()
                }
                "/reading/bookapi/search/tab/v" => {
                    include_bytes!("../../../fixtures/m3/catalog_search_response.json").to_vec()
                }
                "/reading/bookapi/search/suggest/v1/" => {
                    include_bytes!("../../../fixtures/m3/search_suggestions_response.json").to_vec()
                }
                "/reading/bookapi/search/cue/v1/" => {
                    include_bytes!("../../../fixtures/m3/search_cues_response.json").to_vec()
                }
                "/reading/bookapi/plan/v1/" if request.url.contains("from=search_input_page") => {
                    include_bytes!("../../../fixtures/m3/hot_search_response.json").to_vec()
                }
                "/reading/bookapi/plan/v1/"
                    if request.url.contains("from=select_panel_recommend") =>
                {
                    include_bytes!("../../../fixtures/m3/series_recommendations_response.json")
                        .to_vec()
                }
                "/reading/bookapi/plan/v1/" => {
                    include_bytes!("../../../fixtures/m3/series_seasons_response.json").to_vec()
                }
                _ => {
                    return Err(CoreError::new(
                        ErrorCode::ProtocolUnavailable,
                        "fake_server.route",
                    ));
                }
            };
            Ok(HttpResponse {
                status: 200,
                final_url: request.url.clone(),
                headers: Vec::new(),
                body,
            })
        }
    }

    #[test]
    fn album_request_and_parser_match_go_contract() -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        let request =
            protocol.build_album_request(&profile, "7100000000000801", 1_796_382_733_456, 21)?;
        assert_eq!(request.method, "POST");
        assert!(request.signed);
        let parsed_url = parse_absolute_url(&request.url)
            .ok_or_else(|| std::io::Error::other("album builder emitted an invalid URL"))?;
        assert_eq!(parsed_url.path, "/novel/player/album_detail/v1/");
        assert!(
            request
                .url
                .ends_with("ts=1796382733&_rticket=1796382733456")
        );
        for (name, value) in [
            ("album_id", "7100000000000801"),
            ("aid", "8662"),
            ("device_id", "7100000000000011"),
            ("install_id", "7200000000000022"),
        ] {
            assert!(request.url.contains(&format!("{name}={value}")));
        }
        let body = request.body.as_deref().ok_or("album POST body missing")?;
        let body_json: serde_json::Value = serde_json::from_slice(body)?;
        assert_eq!(body_json["album_id"], "7100000000000801");
        assert_eq!(body_json["biz_param"]["video_platform"], 3);
        assert_eq!(body_json["need_video_detail_info"], true);
        assert_eq!(body_json["series_ids"], serde_json::json!([]));
        let header = |name: &str| {
            request
                .headers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        };
        assert_eq!(
            header("Content-Type"),
            Some("application/json; charset=UTF-8")
        );
        let stub = header("x-ss-stub").ok_or("x-ss-stub missing")?;
        assert_eq!(stub.len(), 32);
        assert!(
            stub.bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_lowercase())
        );

        let parsed = protocol.parse_album_response(
            200,
            include_bytes!("../../../fixtures/m3/catalog_album_response.json"),
            "7100000000000801",
        )?;
        let expected: CatalogAlbum = serde_json::from_slice(include_bytes!(
            "../../../fixtures/m3/catalog_album_expected.json"
        ))?;
        assert_eq!(parsed, expected);

        let envelope: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../fixtures/m3/catalog_album_response.json"
        ))?;
        let encoded_data = envelope["data"]["album_data"].to_string();
        let string_wrapped = serde_json::json!({"code":"0","data":{"album_data":encoded_data}});
        let string_body = serde_json::to_vec(&string_wrapped)?;
        assert_eq!(
            protocol.parse_album_response(200, &string_body, "7100000000000801")?,
            expected
        );

        let fallback = protocol.parse_album_response(
            200,
            include_bytes!("../../../fixtures/m3/catalog_album_fallback_response.json"),
            "7100000000000801",
        )?;
        assert_eq!(fallback.seasons.len(), 1);
        assert_eq!(fallback.seasons[0].series_id, "7100000000000804");
        assert_eq!(fallback.seasons[0].title, "Fallback season");

        let empty = protocol.parse_album_response(
            200,
            br#"{"code":0,"data":{"album_data":{"album_id":"7100000000000801"}}}"#,
            "7100000000000801",
        )?;
        assert!(empty.seasons.is_empty());
        assert_eq!(
            empty.cover_expires_at.as_str(),
            core_model::go_time::GO_ZERO_TIME
        );
        assert_eq!(
            serde_json::to_value(&empty)?["seasons"],
            serde_json::json!([])
        );
        Ok(())
    }

    #[test]
    fn album_rejects_invalid_payloads_and_enforces_go_bounds()
    -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let invalid: [(u16, &[u8]); 7] = [
            (502, b"{}"),
            (200, b"not-json"),
            (200, br#"{"code":101001,"message":"anonymous denied","data":{}}"#),
            (200, br#"{"code":0,"data":{"album_data":"not-json"}}"#),
            (200, br#"{"code":0,"data":{"album_data":{"album_id":"7100000000000999"}}}"#),
            (200, br#"{"code":0,"data":{"album_data":{"album_id":"7100000000000801","series_list":[{"series_id":"bad"}]}}}"#),
            (200, br#"{"code":0,"data":{"album_data":{"album_id":"7100000000000801","album_cover":"javascript:alert(1)"}}}"#),
        ];
        for (status, body) in invalid {
            assert!(
                protocol
                    .parse_album_response(status, body, "7100000000000801")
                    .is_err(),
                "accepted invalid album payload: {}",
                String::from_utf8_lossy(body)
            );
        }
        assert!(protocol.parse_album_response(200, b"{}", "bad").is_err());
        let too_many = (0..101)
            .map(|index| serde_json::json!({"series_id":format!("710000000000{:04}", index+1000)}))
            .collect::<Vec<_>>();
        let body = serde_json::to_vec(&serde_json::json!({
            "code":0,
            "data":{"album_data":{"album_id":"7100000000000801","series_list":too_many}}
        }))?;
        assert!(
            protocol
                .parse_album_response(200, &body, "7100000000000801")
                .is_err()
        );
        let too_long = serde_json::json!({
            "code":0,
            "data":{"album_data":{"album_id":"7100000000000801","album_title":"x".repeat(513)}}
        });
        assert!(
            protocol
                .parse_album_response(200, &serde_json::to_vec(&too_long)?, "7100000000000801")
                .is_err()
        );
        let mut oversized = vec![b' '; 8 * 1024 * 1024 + 1];
        assert!(
            protocol
                .parse_album_response(200, &oversized, "7100000000000801")
                .is_err()
        );
        oversized.clear();
        assert!(
            protocol
                .build_album_request(&fixture_device_profile()?, "bad", 1_796_382_733_456, 1)
                .is_err()
        );
        assert!(
            protocol
                .build_album_request(&fixture_device_profile()?, "7100000000000801", 0, 1)
                .is_err()
        );
        assert!(
            protocol
                .build_album_request(
                    &fixture_device_profile()?,
                    "7100000000000801",
                    1_796_382_733_456,
                    i32::MAX as u32 + 1
                )
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn album_fixture_round_trips_through_bounded_http_client()
    -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        let client = HttpClient::new(Arc::new(FixtureServer), TransportLimits::default())?;
        let cancel = CancellationToken::default();
        let budget = RequestBudget::new(1);
        let request =
            protocol.build_album_request(&profile, "7100000000000801", 1_796_382_733_456, 22)?;
        let response = client.execute(&request, &cancel, &budget, RedirectPolicy::Deny)?;
        let album =
            protocol.parse_album_response(response.status, &response.body, "7100000000000801")?;
        assert_eq!(album.id, "7100000000000801");
        assert_eq!(album.seasons.len(), 2);
        assert_eq!(budget.used(), 1);
        Ok(())
    }

    #[test]
    fn fixture_fake_server_serves_all_three_catalog_routes()
    -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        let client = HttpClient::new(Arc::new(FixtureServer), TransportLimits::default())?;
        let cancel = CancellationToken::default();
        let budget = RequestBudget::new(4);
        let search = protocol.build_search_request(
            &profile,
            &CatalogSearchOptions {
                query: "合成搜索".to_owned(),
                cursor: String::new(),
                page_size: 20,
                filters: None,
            },
            1_796_292_672_000,
            123,
        )?;
        let search_response = client.execute(&search, &cancel, &budget, RedirectPolicy::Deny)?;
        assert_eq!(
            protocol
                .parse_search_response(search_response.status, &search_response.body)?
                .items
                .map_or(0, |items| items.len()),
            1
        );

        let suggestion =
            protocol.build_search_suggestions_request(&profile, "合成", 1_796_292_672_000, 124)?;
        let suggestion_response =
            client.execute(&suggestion, &cancel, &budget, RedirectPolicy::Deny)?;
        assert_eq!(
            protocol
                .parse_search_suggestions_response(
                    suggestion_response.status,
                    &suggestion_response.body
                )?
                .len(),
            1
        );

        let cues = protocol.build_search_cues_request(&profile, 1_796_292_672_000, 125)?;
        let cues_response = client.execute(&cues, &cancel, &budget, RedirectPolicy::Deny)?;
        assert_eq!(
            protocol
                .parse_search_cues_response(cues_response.status, &cues_response.body)?
                .len(),
            2
        );
        let hot_search = protocol.build_hot_search_request(&profile, 1_796_382_733_456, 128)?;
        let hot_response = client.execute(&hot_search, &cancel, &budget, RedirectPolicy::Deny)?;
        let hot = protocol.parse_hot_search_response(hot_response.status, &hot_response.body)?;
        assert_eq!(hot.guesses.len(), 1);
        assert_eq!(hot.boards.len(), 1);
        assert_eq!(hot.boards[0].topics.len(), 1);
        assert_eq!(budget.used(), 4);
        Ok(())
    }

    #[test]
    fn hot_search_rejects_malformed_nested_and_out_of_range_values() {
        let protocol = V103CatalogProtocol::default();
        assert!(protocol.parse_hot_search_response(503, b"{}").is_err());
        assert!(
            protocol
                .parse_hot_search_response(
                    200,
                    br#"{"code":"0","data":[{"lynx_data":"not-json"}]}"#,
                )
                .is_err()
        );
        assert!(
            protocol
                .parse_hot_search_response(
                    200,
                    br#"{"code":"0","data":[{"lynx_data":[{"video_data":[{"series_id":"7300000000000001","title":"bad cover","cover":"javascript:alert(1)"}]}]}]}"#,
                )
                .is_err()
        );
        assert!(
            protocol
                .parse_hot_search_response(
                    200,
                    br#"{"code":"0","data":[{"lynx_data":[{"video_data":[{"series_id":"7300000000000001","title":"bad count","episode_cnt":"many"}]}]}]}"#,
                )
                .is_err()
        );
    }

    #[test]
    fn search_request_validation_rejects_invalid_cursor_page_and_filter()
    -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        let mut options = CatalogSearchOptions {
            query: "valid".to_owned(),
            cursor: "-1".to_owned(),
            page_size: 20,
            filters: None,
        };
        assert!(
            protocol
                .build_search_request(&profile, &options, 1_796_292_672_000, 1)
                .is_err()
        );

        options.cursor.clear();
        options.page_size = 51;
        assert!(
            protocol
                .build_search_request(&profile, &options, 1_796_292_672_000, 1)
                .is_err()
        );

        options.page_size = 20;
        options.filters = Some(vec!["unrecognized_filter".to_owned()]);
        assert!(
            protocol
                .build_search_request(&profile, &options, 1_796_292_672_000, 1)
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn response_parsers_reject_http_errors_and_oversized_bodies() {
        let protocol = V103CatalogProtocol::default();
        assert!(protocol.parse_search_response(503, b"{}").is_err());
        assert!(
            protocol
                .parse_search_suggestions_response(503, b"{}")
                .is_err()
        );
        assert!(protocol.parse_search_cues_response(503, b"{}").is_err());

        let oversized = vec![b' '; 8 * 1024 * 1024 + 1];
        assert!(protocol.parse_search_response(200, &oversized).is_err());
        assert!(
            protocol
                .parse_search_suggestions_response(200, &oversized)
                .is_err()
        );
        assert!(
            protocol
                .parse_search_cues_response(200, &oversized)
                .is_err()
        );
    }

    #[test]
    fn series_seasons_request_and_parser_match_go_contract()
    -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        let request = protocol.build_series_seasons_request(
            &profile,
            "7100000000000701",
            "9c858901-8a57-4791-81fe-4c455b099bc9",
            1_796_382_733_456,
            17,
        )?;
        assert_eq!(request.method, "GET");
        assert!(request.signed);
        let parsed_url = parse_absolute_url(&request.url)
            .ok_or_else(|| std::io::Error::other("request builder emitted an invalid URL"))?;
        assert_eq!(parsed_url.path, "/reading/bookapi/plan/v1/");
        for pair in [
            "book_id=7100000000000701",
            "from=single_col_same_ip_series",
            "scene=10",
            "session_uuid=9c858901-8a57-4791-81fe-4c455b099bc9",
            "user_is_login=0",
            "filter_ids=7100000000000701",
        ] {
            assert!(
                request.url.contains(pair),
                "missing {pair} in {}",
                request.url
            );
        }
        assert!(
            request
                .url
                .ends_with("ts=1796382733&_rticket=1796382733456")
        );

        let body = include_bytes!("../../../fixtures/m3/series_seasons_response.json");
        let parsed = protocol.parse_series_seasons_response(200, body)?;
        let expected: Vec<super::CatalogAlbumSeason> = serde_json::from_slice(include_bytes!(
            "../../../fixtures/m3/series_seasons_expected.json"
        ))?;
        assert_eq!(parsed, expected);
        Ok(())
    }

    #[test]
    fn series_seasons_rejects_invalid_inputs_and_limits() -> Result<(), Box<dyn std::error::Error>>
    {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        assert!(
            protocol
                .build_series_seasons_request(
                    &profile,
                    "bad",
                    "9c858901-8a57-4791-81fe-4c455b099bc9",
                    1_796_382_733_456,
                    17,
                )
                .is_err()
        );
        assert!(
            protocol
                .build_series_seasons_request(
                    &profile,
                    "7100000000000701",
                    "not-a-uuid",
                    1_796_382_733_456,
                    17,
                )
                .is_err()
        );
        let invalid_responses: [(u16, &[u8]); 7] = [
            (502, b"{}"),
            (200, b"not-json"),
            (200, br#"{"code":10001,"data":[]}"#),
            (200, br#"{"code":0,"data":[{"show_type":"bad"}]}"#),
            (200, br#"{"code":0,"data":[{"show_type":547,"video_data":[{"series_id":"bad"}]}]}"#),
            (200, br#"{"code":0,"data":[{"show_type":547,"video_data":[{"series_id":"7100000000000701","episode_cnt":"many"}]}]}"#),
            (200, br#"{"code":0,"data":[{"show_type":547,"video_data":[{"series_id":"7100000000000701","cover":"javascript:alert(1)"}]}]}"#),
        ];
        for (status, body) in invalid_responses {
            assert!(
                protocol
                    .parse_series_seasons_response(status, body)
                    .is_err()
            );
        }
        let cells = (0..129)
            .map(|_| serde_json::json!({"show_type":401}))
            .collect::<Vec<_>>();
        let too_many_cells = serde_json::to_vec(&serde_json::json!({"code":0,"data":cells}))?;
        assert!(
            protocol
                .parse_series_seasons_response(200, &too_many_cells)
                .is_err()
        );
        let rows = (0..101)
            .map(|_| serde_json::json!({"series_id":"7100000000000701","title":"Season"}))
            .collect::<Vec<_>>();
        let too_many_rows = serde_json::to_vec(&serde_json::json!({
            "code":0,"data":[{"show_type":547,"video_data":rows}]
        }))?;
        assert!(
            protocol
                .parse_series_seasons_response(200, &too_many_rows)
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn series_seasons_fixture_round_trips_through_bounded_http_client()
    -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        let client = HttpClient::new(Arc::new(FixtureServer), TransportLimits::default())?;
        let cancel = CancellationToken::default();
        let budget = RequestBudget::new(1);
        let request = protocol.build_series_seasons_request(
            &profile,
            "7100000000000701",
            "9c858901-8a57-4791-81fe-4c455b099bc9",
            1_796_382_733_456,
            18,
        )?;
        let response = client.execute(&request, &cancel, &budget, RedirectPolicy::Deny)?;
        let seasons = protocol.parse_series_seasons_response(response.status, &response.body)?;
        assert_eq!(seasons.len(), 2);
        assert_eq!(seasons[0].series_id, "7100000000000703");
        assert_eq!(budget.used(), 1);
        Ok(())
    }

    #[test]
    fn recommendations_contract() -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        let request = protocol.build_series_recommendations_request(
            &profile,
            "7100000000000701",
            "9c858901-8a57-4791-81fe-4c455b099bc9",
            1_796_382_733_456,
            19,
        )?;
        assert_eq!(request.method, "GET");
        assert!(request.signed);
        for pair in [
            "/reading/bookapi/plan/v1/?",
            "book_id=7100000000000701",
            "from=select_panel_recommend",
            "scene=10",
            "session_uuid=9c858901-8a57-4791-81fe-4c455b099bc9",
            "user_is_login=0",
        ] {
            assert!(request.url.contains(pair), "missing request query {pair}");
        }
        assert!(
            request
                .url
                .ends_with("ts=1796382733&_rticket=1796382733456")
        );

        let parsed = protocol.parse_series_recommendations_response(
            200,
            include_bytes!("../../../fixtures/m3/series_recommendations_response.json"),
        )?;
        let expected: super::CatalogSeriesRecommendations = serde_json::from_slice(
            include_bytes!("../../../fixtures/m3/series_recommendations_expected.json"),
        )?;
        assert_eq!(parsed, expected);
        let fallback = protocol.parse_series_recommendations_response(
            200,
            br#"{"code":0,"session_id":"top-session","data":[
                {"show_type":401,"cell_name":"Fallback","video_data":[
                    {"series_id":"7100000000000705","title":"Fallback work"}
                ]},
                {"show_type":402,"cell_name":"Later","video_data":[
                    {"series_id":"7100000000000706","title":"Later work"}
                ]}
            ]}"#,
        )?;
        assert_eq!(fallback.cell_title, "Fallback");
        assert_eq!(fallback.session_id, "top-session");
        assert_eq!(fallback.items.len(), 1);
        assert_eq!(fallback.items[0].id, "7100000000000705");
        Ok(())
    }

    #[test]
    fn recommendations_reject_invalid_inputs_and_limits() -> Result<(), Box<dyn std::error::Error>>
    {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        assert!(
            protocol
                .build_series_recommendations_request(
                    &profile,
                    "bad",
                    "9c858901-8a57-4791-81fe-4c455b099bc9",
                    1_796_382_733_456,
                    19,
                )
                .is_err()
        );
        assert!(
            protocol
                .build_series_recommendations_request(
                    &profile,
                    "7100000000000701",
                    "not-a-uuid",
                    1_796_382_733_456,
                    19,
                )
                .is_err()
        );
        for (status, body) in [
            (502, b"{}".as_slice()),
            (200, b"not-json".as_slice()),
            (200, br#"{"code":10001,"data":[]}"#.as_slice()),
            (200, br#"{"code":0,"data":[{"show_type":"bad"}]}"#.as_slice()),
            (200, br#"{"code":0,"data":[{"show_type":160,"video_data":[{"series_id":"bad","title":"bad"}]}]}"#.as_slice()),
            (200, br#"{"code":0,"session_id":"bad\nvalue","data":[]}"#.as_slice()),
            (200, br#"{"code":0,"data":[{"show_type":160,"video_data":[{"series_id":"7100000000000705","title":"Work","episode_cnt":"many"}]}]}"#.as_slice()),
        ] {
            assert!(
                protocol
                    .parse_series_recommendations_response(status, body)
                    .is_err()
            );
        }
        let cells = (0..129).map(|_| serde_json::json!({})).collect::<Vec<_>>();
        let too_many_cells = serde_json::to_vec(&serde_json::json!({"code":0,"data":cells}))?;
        assert!(
            protocol
                .parse_series_recommendations_response(200, &too_many_cells)
                .is_err()
        );
        let row = serde_json::json!({"series_id":"7100000000000705","title":"work"});
        let data = serde_json::json!({
            "code":0,
            "data":[
                {"show_type":401,"video_data":vec![row.clone();51]},
                {"show_type":160,"video_data":vec![row;50]}
            ]
        });
        let too_many_rows = serde_json::to_vec(&data)?;
        assert!(
            protocol
                .parse_series_recommendations_response(200, &too_many_rows)
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn recommendations_bounded_transport() -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let profile = fixture_device_profile()?;
        let client = HttpClient::new(Arc::new(FixtureServer), TransportLimits::default())?;
        let cancel = CancellationToken::default();
        let budget = RequestBudget::new(1);
        let request = protocol.build_series_recommendations_request(
            &profile,
            "7100000000000701",
            "9c858901-8a57-4791-81fe-4c455b099bc9",
            1_796_382_733_456,
            20,
        )?;
        let response = client.execute(&request, &cancel, &budget, RedirectPolicy::Deny)?;
        let parsed =
            protocol.parse_series_recommendations_response(response.status, &response.body)?;
        assert_eq!(parsed.cell_title, "Related works");
        assert_eq!(parsed.items.len(), 2);
        assert_eq!(budget.used(), 1);
        Ok(())
    }

    #[test]
    fn hot_search_preflights_nested_collection_limits() -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let too_many_rows = (0..21)
            .map(|index| serde_json::json!({"series_id":index+1,"title":"Work"}))
            .collect::<Vec<_>>();
        let too_many_boards = (0..21)
            .map(|_| serde_json::json!({"video_data":[]}))
            .collect::<Vec<_>>();
        let too_many_topics = (0..21)
            .map(|index| serde_json::json!({"topic_id":index+1,"title":"Topic"}))
            .collect::<Vec<_>>();
        let too_many_secondary = (0..21)
            .map(|index| serde_json::json!({"content":format!("heat-{index}")}))
            .collect::<Vec<_>>();
        let cases = [
            serde_json::json!([{"video_data":too_many_rows}]),
            serde_json::json!([{"cell_data":too_many_boards}]),
            serde_json::json!([{"cell_data":[{"video_topic":too_many_topics}]}]),
            serde_json::json!([{"cell_data":[{"video_topic":[{
                "topic_id":"1","title":"Topic","secondary_info_list":too_many_secondary
            }]}]}]),
            serde_json::json!([{"cell_data":[{"cell_data":[{"video_data":[]}]}]}]),
        ];
        for lynx in cases {
            let body = serde_json::json!({
                "code":"0",
                "data":[{"lynx_data":serde_json::to_string(&lynx)?}]
            });
            assert!(
                protocol
                    .parse_hot_search_response(200, &serde_json::to_vec(&body)?)
                    .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn hot_search_accepts_exact_aggregate_row_limit() -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let cells = (0..20)
            .map(|_| {
                let rows = (0..20)
                    .map(|index| {
                        serde_json::json!({
                            "series_id":index+1,
                            "title":"Work"
                        })
                    })
                    .collect::<Vec<_>>();
                serde_json::json!({"video_data":rows})
            })
            .collect::<Vec<_>>();
        let body = serde_json::json!({
            "code":"0",
            "data":[{"lynx_data":serde_json::to_string(&cells)?}]
        });
        let parsed = protocol.parse_hot_search_response(200, &serde_json::to_vec(&body)?)?;
        assert_eq!(parsed.guesses.len(), 20);
        Ok(())
    }

    #[test]
    fn hot_search_rejects_aggregate_row_overflow() -> Result<(), Box<dyn std::error::Error>> {
        let protocol = V103CatalogProtocol::default();
        let make_outer = |count: usize| -> Result<serde_json::Value, Box<dyn std::error::Error>> {
            let cells = (0..count)
                .map(|_| {
                    let rows = (0..20)
                        .map(|index| {
                            serde_json::json!({
                                "series_id":index+1,
                                "title":"Work"
                            })
                        })
                        .collect::<Vec<_>>();
                    serde_json::json!({"video_data":rows})
                })
                .collect::<Vec<_>>();
            Ok(serde_json::json!({"lynx_data":serde_json::to_string(&cells)?}))
        };
        let body = serde_json::json!({
            "code":"0",
            "data":[make_outer(11)?,make_outer(10)?]
        });
        assert!(
            protocol
                .parse_hot_search_response(200, &serde_json::to_vec(&body)?)
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn search_rejects_has_more_without_next_offset() {
        let body = br#"{"code":0,"search_tabs":[{"tab_type":11,"has_more":true,"data":[]}]}"#;
        assert!(
            V103CatalogProtocol::default()
                .parse_search_response(200, body)
                .is_err()
        );
    }
}
