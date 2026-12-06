# M3 Developer Handoff — progress 24

## Repository and role

- Role is DEVELOPER / BUILD only. No self-audit or review was performed.
- Milestone M3; work item/failure group M3-PROTOCOL-API-PARITY-001.
- Live main SHA: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Candidate branch: rotator/m3-catalog-api-parity-20261206.
- Candidate branch / PR #3 head: 5571329fad544f582ac94a4dfca35554f3de2b93.
- PR #3 is open and draft, base main. Do not merge.
- Go compatibility checkpoint: xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541.
- No lvguo-core source was read. Fixtures are synthetic/de-identified. License stays MIT-only; no KEEP row was removed or downgraded.
- M3 audit/reviewer are not started; audit_sha and reviewed_sha stay null. AUD-M0-002 remains an open mandatory pre-Release rights gate.

## PM-CATALOG-016 series detail implementation

- Added V103 V5 POST builder for /novel/player/video_detail/v1/, using the playback query parameter ordering, _rticket without legacy ts, playback headers and uppercase MD5 x-ss-stub.
- Added public series detail, episode, related-novel and secondary-info DTOs, with CatalogItem JSON fields flattened.
- Added response parsing for video_data object/single-row array; series/season/relationship metadata; bounded subtitles and secondary metadata; preserve unrecognized data_type values.
- Added episode index normalization, fallback title semantics for blank/intro/repeated titles, cover preference/expiry and counts.
- Missing disable_play is not treated as playable: playable=false and playability_known=false. Explicit disable_play false/true represents known playable/locked.
- Synthetic fixtures and expected JSON are under fixtures/m3. verify_m3 now delegates series detail verification to verify_m3_series_detail.
- Tests were extracted into crates/core-protocol/tests/series_detail.rs to keep production catalog source smaller and separately test the contract.

Files touched across PM016:
- crates/core-protocol/src/catalog.rs
- crates/core-protocol/src/lib.rs
- crates/core-protocol/src/verify.rs
- crates/core-protocol/tests/series_detail.rs
- fixtures/m3/series_detail_response.json
- fixtures/m3/series_detail_expected.json
- fixtures/m3/series_detail_unknown_playability_response.json

## Failure recovery and CI

- Repeated exact candidate runs failed only at Format:
  - #47713610299 on 3d18c87e32e8aaff32f2f3b2646aec6350ae7d96
  - #47713716795 on 49e63725bd83952b64da296eb54035434efe911e
  - #47713830340 on c8cc674cbc4ded30f16655e44d8ad020a4394a0c
  - #47714156591 on c9c1ee2ae6691c3db5d6f329f578a3ac2ea9a607
- To change route, the large inline test module and verification block were extracted into a dedicated integration-test file and helper. The next CI reported five remaining formatting hunks, which were applied exactly from its log.
- Latest exact run is Rust Fast CI #47714308517, event pull_request, head SHA 5571329fad544f582ac94a4dfca35554f3de2b93, job 146286897017. It was in_progress at handoff time; Format/Clippy/Build/Test/License have not yet been reported as complete. Verify exact SHA before treating it as green.
- Cumulative counters: root_attempt_count=68; strategy_switch_count=4; infra_failure_count=1; same_root_failure_streak=4; last_deep_replan_at_root_attempt_count=50. Counters are append-only and not reset. The latest recovery used structural extraction and then exact Rustfmt output reconciliation. If the next run again fails on Format, change approach rather than pretending the fix passed.
- Local rustfmt/cargo are unavailable; downloading Rust components failed because the container could not resolve static.rust-lang.org. This is not a GitHub credential or repository permission failure.

## Acceptance and next step

- PM-CATALOG-011/012/013/014 remain implementation candidates with audit pending.
- PM-CATALOG-016 is implemented, exact-head CI pending.
- Overall M3 technical acceptance remains PARTIAL. Auditor and reviewer remain NOT_STARTED.
- Next action: stay DEVELOPER / BUILD, verify run #47714308517 against exact SHA 5571329fad544f582ac94a4dfca35554f3de2b93. On green, continue PM-CATALOG-017 SeriesBatch bounded chunking/de-duplication/fallback budgets, then PM-CATALOG-020 Person/PersonWorks and PM-CATALOG-021 ShortFilterPanel/ShortFilter. Do not self-audit or merge PR #3.
