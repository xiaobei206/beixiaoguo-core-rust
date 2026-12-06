# M3 Developer Handoff — progress 18

## Role and exact repository state

- Role: DEVELOPER / BUILD only.
- Milestone: M3 — protocol API parity.
- Work item and failure group: `M3-PROTOCOL-API-PARITY-001`.
- Main base SHA: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- Candidate branch: `rotator/m3-catalog-api-parity-20261206`.
- Candidate code SHA: `d2509bf72ee61cf8d07328aa70bf2b298f2324d8`.
- PR: [#3](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/3), open and draft.
- Go Core compatibility checkpoint: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`.
- License remains MIT only. No `lvguo-core` sources are used after M0.

## Implemented in this progress

Added the New Releases / public release-calendar protocol slice:

- Signed v1.0.3 GET builder for `/reading/user/subscribe/list/v1/`, matching the pinned Go query ordering and keeping the device query pairs intact.
- Bounded response parser for calendar dates, released and upcoming entries, nested `subscribe_data`, category and recommendation-tag arrays, string-or-number wire values, and malformed-service responses.
- Go-compatible released/upcoming field extraction, heat/note selection, cover `x-expires` parsing and zero/non-zero `GoTime` serialization.
- Date validation, item/date/category/session/offset limits and opaque date-bound `nr1.` URL-safe base64 cursor codec.
- Synthetic/de-identified request and response Golden fixtures, unit tests and `parity-cli verify-m3` fixture validation.
- Public exports updated in `crates/core-protocol/src/lib.rs`.

Changed candidate files include `crates/core-protocol/src/catalog.rs`, `crates/core-protocol/src/lib.rs`, `crates/core-protocol/src/verify.rs`, and `fixtures/m3/new_releases_{response,expected}.json`.

The candidate remains a protocol-layer slice; do not claim M3 complete or audited. Higher-level client facade integration and the remaining M3 KEEP rows remain part of the milestone scope.

## Exact CI

Rust Fast CI [run #47706734324](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47706734324):

- Event: `pull_request`.
- Run head SHA: `d2509bf72ee61cf8d07328aa70bf2b298f2324d8` (exact match to candidate branch / PR head).
- Status: `completed`; conclusion: `success`.
- Job `146262872643`: release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all succeeded.
- Test counts: core-model 17, core-protocol 60, parity-cli unit 1, CLI integration 7; 85 passed, 0 failed.
- No CI evidence is claimed for a different SHA. This is partial M3 candidate CI, not milestone acceptance.

## Failure history and counters

Three engineering CI failures were fixed; they are retained in the cumulative counter:

1. Run #47706355397, SHA `bef3bd69248afe211ea237541dc6a73103a24654`: Format failed on rustfmt layout in the new release-calendar slice; corrected in subsequent formatting commit.
2. Run #47706550498, SHA `69dd8ff036a5ff13ba1774d8530aca81388c8885`: Clippy failed on manual range comparison and collapsible nested cover URL validation; corrected.
3. Run #47706639609, SHA `5eb88351d49b458a245af61abf3e64b7b54537bb`: Format failed on one rustfmt brace-layout difference; corrected by the current green candidate.

Counters after these attempts:
- `root_attempt_count: 45` (previously 42; cumulative, do not reset).
- `strategy_switch_count: 1`.
- `infra_failure_count: 1`.
- `same_root_failure_streak: 0` after exact-head green CI.
- `last_deep_replan_at_root_attempt_count: 0`.
No three consecutive failures shared one root cause; a strategy switch was not triggered.

## Acceptance and review gates

- M3 technical acceptance: PARTIAL; the candidate has not been sent to AUDITOR.
- `audit_sha: null`; DEVELOPER must not self-audit.
- Search, suggestions, cues, HotSearch, album/seasons, recommendations and New Releases have implementation/fixture coverage in the current candidate; each remains subject to the complete M3 KEEP cross-check before audit.
- Remaining M3 KEEP work includes Discovery (PM-CATALOG-011), Category Front/Landing (PM-CATALOG-012), Rank (013), ShortRank (014), Series Detail (016), SeriesBatch (017), Person/PersonWorks (020), and ShortFilterPanel/ShortFilter (021).
- `AUD-M0-002` remains an independent mandatory pre-Release source-rights gate; it does not block safe M3 development.
- No Release Candidate, Release In Flight, tag, or published Release is claimed.

## Next executable task — Category Front and Category Landing

Continue DEVELOPER / BUILD on the same M3 work item and candidate branch. Use the pinned Go source checkpoint only:

- `catalog_categories.go` and `catalog_categories_v103_test.go`.
- `catalog_extras_v103.go` Category Front/Landing methods (the relevant section begins around line 572 at the pinned checkpoint).

Implement and test:

1. `GET /reading/bookapi/new_category/front/v1/`: request order after device pairs is `category_id`, `count=20`, `offset=0`, `user_is_login=0`. Parse `category_tab_config.default_tab`, `tab_name_list`, `tab_type_list`, with at most 10 tabs and Go's string-or-number tab value behavior.
2. `GET /reading/bookapi/new_category/landing/v1/`: add `category_id`, optional `query_gender` (omit for tab 8), then supported filters in fixed order:
   - `book_status` → `book_status`
   - `sort_by` → `sort_by`
   - `sub_category` → `sub_category_id`
   - `word_type` → `word_number`
   followed by `count=20`, `offset`, `user_is_login=0`.
3. Parse bounded filter metadata (four known groups, at most 30 options each), category metadata and up to 20 book rows. Match Go's whitespace normalization, string-or-number fields, book word/score types and validation bounds.
4. Implement the Go `cat1.` opaque URL-safe base64 cursor contract with version/category/tab/filter/offset binding. Preserve sorted JSON map-key order for compatible encoding; reject mismatched category, explicitly supplied tab/filter and malformed/out-of-range cursors.
5. Add only synthetic fixtures under `fixtures/m3/`, negative/boundary tests and `parity-cli verify-m3` checks. Run exact-head CI and update PR/state with real evidence.

Source-level compatibility constraints from the Go Core checkpoint:
- Category ID is decimal, at most 24 bytes, and not exactly `0`.
- Tabs normalize to `8`, `1`, or `0`; front response must have a bounded valid tab list.
- Filter keys are limited to the four names above; trimmed values are non-empty, at most 128 bytes, without controls.
- Landing offset maximum is 100000; each page has at most 20 books.
- Category filter groups are at most 4; each group has at most 30 options.
- Cursor maximum is 2048 bytes and must be bound to category, tab, filters and offset.
- All category/book names, text, IDs, word counts, score and cover URLs must follow the pinned Go validation semantics.

Do not advance to AUDITOR until every M3 KEEP row is implemented and the matrix/acceptance ledger is reconciled. Continue all safe work; do not set NEEDS_HUMAN for ordinary technical failures.
