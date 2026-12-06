# M3 Developer Progress 14 — 2026-12-06

## Role and live candidate

- Role: DEVELOPER / BUILD only. No self-audit and no M3 acceptance claim.
- Milestone/work item: M3 / M3-PROTOCOL-API-PARITY-001.
- Main baseline SHA: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Feature branch and PR #3 head: rotator/m3-catalog-api-parity-20261206 / e821bdd99545036e5a438c49e0c35ccc8cb4b204.
- PR #3 remains open and draft; main is unchanged.
- Prior verified candidate 123803d30819c0b015b0d6791517f54f83b5fee0 remains exact-head CI green: run 47696961834, required job 146232028679, 74 tests passed, 0 failed.
- Hot-search code was added in commit 56057101ad6356faac94bcdb5bf0a07bcf3cd2dc. CI run 47697388960 failed Format; Rustfmt layout was repaired in 939a53b94d0e1fc43dd7301b0ebc7533a7f0402c.
- CI run 47697609102 for 939a... failed Test. The actual verifier log showed JSON decode failure for hot_search_response.json: the JSON-encoded lynx_data string had an extra escaping layer. The shared Fake RoundTripper test also still had a request budget of 3 despite adding a fourth route.
- Current fix commit e821bdd99545036e5a438c49e0c35ccc8cb4b204 fixes the nested JSON fixture escaping, raises that test's bounded request budget to 4, adds nested-board rejection, and adds over-limit/exact aggregate-row tests.
- Exact-head Rust Fast CI run 47697796248 is currently in_progress with head_sha exactly e821bdd99545036e5a438c49e0c35ccc8cb4b204. No green result is claimed yet.

## Hot-search contract work

- Pinned Go reference used: xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541 (catalog_hot_search_v103.go, its tests and collection-preflight tests).
- Implemented GET /reading/bookapi/plan/v1/ request with the v1.0.3 hot-search query contract.
- Added parser support for JSON-string or inline-array Lynx data, guesses, ranked work rows, boards, topic query decoding and topic secondary heat.
- Bounds now cover outer cells, Lynx cells and aggregate cells, rows and aggregate rows, boards and aggregate boards, topics and aggregate topics, secondary info and aggregate secondary info. Nested board collections are rejected.
- Field validation covers work identity/title/cover/count/content type/display text, and topic identifiers/text/query/heat.
- Added synthetic response and expected Golden fixtures, separate Fake Server response fixture, verifier assertions, invalid nested collection tests, exact aggregate-row test, aggregate overflow test, and four-request Fake RoundTripper budget.
- This is still a partial M3 slice, pending CI and independent contract comparison. No live upstream API call was made.

## Current M3 coverage

Previously green: search, suggestions, search cues, series seasons and series recommendations. Hot search is implemented in current candidate but awaits CI.
Remaining KEEP work includes catalog album, series detail, category, discovery/front/landing, new releases, person/profile/works, ranks, series batch, short filters and short rank. M3 cannot be sent to AUDITOR until every required M3 KEEP item has source-backed request/response Golden fixtures, bounded Fake Server tests, invalid/boundary/paging coverage and exact-head CI.

## Recovery counters

- root_attempt_count: 38.
- strategy_switch_count: 1.
- infra_failure_count: 1.
- same_root_failure_streak: 1 for the current HotSearch functional/fixture recovery group. The Format root group was repaired and passed Format; the later Test failure is a distinct root group.
- last_deep_replan_at_root_attempt_count: 0.
- Prior failures remain preserved: 47697388960 Format; 47697609102 Test. Do not clear historical evidence or counters.

## Boundaries and next action

- Keep M3 allowed scope unchanged: core-protocol, parity-cli; paths crates/core-protocol/**, crates/parity-cli/**, fixtures/m3/**, and existing explicit shared-write allowlist. No core-model expansion without independent Reviewer ruling.
- Go Core remains the business compatibility baseline. No Go implementation/tests/fixtures were copied. lvguo-core source has not been accessed.
- MIT only; preserve all KEEP rows.
- AUD-M0-002 remains a mandatory pre-Release rights gate and does not block safe M3 work. No Release/tag action is authorized.
- Next role: DEVELOPER / BUILD. Verify run 47697796248 against exact head e821bdd... and inspect every failed step/log. If green, persist exact CI evidence and continue with the next M3 KEEP slice (album/detail). If not green, repair automatically and increment counters without resetting history.
