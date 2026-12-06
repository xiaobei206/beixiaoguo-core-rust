# M3 Developer Handoff — progress 25

## Exact repository state

- Role: DEVELOPER / BUILD only. No self-audit, independent audit or review was performed.
- Milestone M3; work item and failure group M3-PROTOCOL-API-PARITY-001.
- Live main SHA: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Candidate branch: rotator/m3-catalog-api-parity-20261206.
- Candidate and PR #3 head SHA: 77df4a6fbc25cb3c9ee6600262b5579767d840d9.
- PR #3 remains open and draft. Do not merge.
- Go compatibility source is pinned at xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541.
- No lvguo-core source was read. New fixtures are synthetic and de-identified. License remains MIT only; no KEEP item was deleted or downgraded.
- audit_sha and reviewed_sha remain null. AUD-M0-002 remains an open mandatory pre-Release rights gate.

## PM-CATALOG-016 — series detail

- Implemented V103 V5 POST request builder for /novel/player/video_detail/v1/, including playback query ordering, _rticket without legacy ts, playback headers and uppercase MD5 x-ss-stub.
- Added series, episode, related-novel and secondary-info DTOs and parser; CatalogItem fields remain flattened.
- Added bounded subtitles and secondary metadata, preservation of unknown future data_type values, episode ordering/title fallback, cover expiry and engagement counters.
- Omitted disable_play remains unknown: playable=false and playability_known=false.
- Added synthetic response/expected fixtures, verifier and dedicated integration tests.

## PM-CATALOG-017 — SeriesBatch protocol

- Added V5 request builder for /novel/player/multi_video_detail/player/v1.
- Added raw input cap 40, first-seen trim/dedup, unique ID cap 20 and chunk size 10.
- Added ID-keyed response parser with at most 10 unique rows, container depth 64, row identity validation, sparse ordered output, duplicate data-map merge and data:null reset semantics.
- Added non-cloneable CatalogSeriesBatchRequestBudget with explicit per-exchange consumption and a validated plan factory. Future stateful Core must pass one tracker across device preflight, batch chunks, host fallback and legacy fallback.
- Added synthetic fixture and boundary/integration tests for plan, parser, request, duplicate envelope fields, depth and shared budget.
- Scope boundary: protocol builder/parser and budget primitive are in place; transport/device lifecycle/host fallback/legacy fallback orchestration is not complete yet. Do not mark full Go GetSeriesBatch complete until the stateful runtime consumes the same tracker end-to-end.

## Related M3 rows

- PM-CATALOG-018 SeriesSeasons and PM-CATALOG-019 SeriesRecommendations are present on the candidate branch and exercised by verify_m3 fixtures.
- PM-CATALOG-016/017/018/019 remain pending independent audit.
- M3 technical acceptance remains PARTIAL; auditor/reviewer not started.

## Exact CI

- Rust Fast CI run #47715994635 completed success against exact head SHA 77df4a6fbc25cb3c9ee6600262b5579767d840d9.
- Job 146292242875 passed release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks.
- Report M0 seed state was skipped, expected for this non-Seed PR update.
- Counters after seven failures and two successful recovery runs: root_attempt_count=75, strategy_switch_count=4, infra_failure_count=1, same_root_failure_streak=0, last_deep_replan_at_root_attempt_count=50. No counters reset.

## Next step

- Remain DEVELOPER / BUILD. Implement PM-CATALOG-020 Person and PersonWorks from the pinned Go Core baseline, including cursor/tab lifecycle, V103 requests and parsing, bounded semantics and synthetic fixtures. Then implement PM-CATALOG-021 ShortFilterPanel/ShortFilter.
- Do not self-audit, merge PR #3, start Release or close AUD-M0-002.
