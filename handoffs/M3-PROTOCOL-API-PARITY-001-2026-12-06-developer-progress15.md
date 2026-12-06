# M3 Developer Progress 15 — 2026-12-06

## Role and exact candidate

- Role: DEVELOPER / BUILD only; no self-audit, no audit_sha and no M3 acceptance claim.
- Milestone/work item/failure group: M3 / M3-PROTOCOL-API-PARITY-001.
- main baseline SHA: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Feature branch: rotator/m3-catalog-api-parity-20261206.
- Current candidate and PR #3 head: 84fb767622a58e5e8148bd8b24518a0b54e469ed.
- PR #3 remains open and draft. Main is unchanged.
- Prior partial candidate 123803d30819c0b015b0d6791517f54f83b5fee0 had exact-head CI run 47696961834 success (74 tests); it predates HotSearch.

## HotSearch exact-head CI recovery

- HotSearch implementation originally landed at 56057101ad6356faac94bcdb5bf0a07bcf3cd2dc. Its CI run 47697388960 failed Format; the rustfmt repair was 939a53b94d0e1fc43dd7301b0ebc7533a7f0402c.
- CI run 47697609102 on 939a... failed Test: the nested Lynx JSON fixture was overescaped and the shared Fake RoundTripper had a request budget that was one request short. Candidate e821bdd99545036e5a438c49e0c35ccc8cb4b204 corrected the fixture and budget and added deeper collection tests.
- CI run 47697796248 on e821... failed Format on newly added collection-boundary tests. Rustfmt layout was corrected in 84fb767622a58e5e8148bd8b24518a0b54e469ed.
- Exact-head Rust Fast CI run 47697984621 completed/success. Its head_sha is exactly 84fb767622a58e5e8148bd8b24518a0b54e469ed, matching the live feature branch and PR #3 head.
- Required job 146235287870, "Format, Clippy, Build, Test and License", completed/success.
- Verified steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory.
- Actual job log test counts: core-model 17 passed; core-protocol 53 passed; parity-cli unit 1 passed; CLI integration 7 passed; total 78 passed, 0 failed.
- HotSearch tests visibly passed: hot_search_preflights_nested_collection_limits, hot_search_rejects_malformed_nested_and_out_of_range_values, hot_search_accepts_exact_aggregate_row_limit, and hot_search_rejects_aggregate_row_overflow.
- Run artifacts: none. No build artifact is claimed.
- Green CI proves only this candidate's automated checks, not full M3 parity or acceptance.

## Implemented M3 vertical slices

- Catalog search request/response.
- Search suggestions request/response.
- Search cues request/response.
- Series seasons request/response, show_type=547 mapping, bounded cells/rows.
- Series recommendations request/response, show_type=160 selection, non-empty cell fallback, video_data/cell_data fallback, session fallback and aggregate candidate bounds.
- HotSearch signed plan request/response, JSON-string or inline Lynx data, guesses, boards, ranked rows, topics, URL query decoding and topic heat.
- Synthetic Golden fixtures, bounded Fake RoundTripper transport, invalid/error/boundary/aggregate-limit tests and parity-cli verify-m3 checks for the implemented slices.

HotSearch source reference is pinned Go Core xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541 (catalog_hot_search_v103.go and corresponding tests/preflight tests). No Go implementation/test/fixture was copied. No live upstream request was made. lvguo-core was not accessed.

## Remaining M3 KEEP rows

Still incomplete: catalog album, series detail, discovery/front/landing, category, new releases, person/profile/works, classic ranks, series batch, short filters and short rank. Keep every PM-CATALOG-011 through PM-CATALOG-021 row. For each endpoint, continue mapping the exact pinned Go contract and add synthetic request/response Golden fixtures, bounded Fake Server, invalid/error/size/pagination tests and exact-head CI. M3 remains PARTIAL and unaudited; do not send to AUDITOR yet.

## Cumulative recovery counters

- root_attempt_count: 39.
- strategy_switch_count: 1.
- infra_failure_count: 1.
- same_root_failure_streak: 0 (reset only because the current exact-head CI for 84fb767... completed fully green).
- last_deep_replan_at_root_attempt_count: 0.
- Historical failures remain recorded: 47697388960 Format; 47697609102 Test; 47697796248 Format. Do not erase counters or failure evidence.

## Scope, rights and next role

- M3 allowed crates/paths unchanged: core-protocol, parity-cli; crates/core-protocol/**, crates/parity-cli/**, fixtures/m3/**; shared allowlist remains Cargo.toml, Cargo.lock, docs/PARITY_ACCEPTANCE.md.
- No core-model scope expansion without an independent Reviewer ruling.
- Go Core remains the business compatibility baseline. lvguo-core remains M0-only clean-room reference and was not accessed.
- MIT-only policy and all KEEP rows remain intact.
- AUD-M0-002 remains a mandatory pre-Release source-rights gate; it does not block this M3 work. No Release or Tag action was attempted.
- Next role: DEVELOPER / BUILD. Continue with fixture-backed M3 catalog album + series detail (or another uncovered KEEP item in ROADMAP order). Do not route to AUDITOR until every M3 KEEP contract and exact-head CI evidence is complete.
