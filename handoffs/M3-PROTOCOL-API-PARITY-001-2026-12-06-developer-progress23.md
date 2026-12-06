# M3 Developer Handoff — progress 23

## Exact repository state

- Role: DEVELOPER / BUILD only; no audit or review work performed.
- Milestone: M3; work item and failure group: M3-PROTOCOL-API-PARITY-001.
- Main SHA: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Candidate branch: rotator/m3-catalog-api-parity-20261206.
- Candidate code and PR #3 head: c8cc674cbc4ded30f16655e44d8ad020a4394a0c.
- PR #3 remains open and draft. Do not merge.
- Go compatibility source is pinned at xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541.
- No lvguo-core source was read. Fixtures are synthetic and de-identified. License remains MIT only; no KEEP row was removed or downgraded.
- audit_sha and reviewed_sha remain null. AUD-M0-002 remains an open mandatory pre-Release rights gate.

## PM-CATALOG-016 implementation

Implemented the V103 series-detail slice:
- V5 POST request to /novel/player/video_detail/v1/ with playback query ordering, _rticket and no legacy ts, playback headers and uppercase MD5 x-ss-stub.
- Series detail, episode, novel and secondary-info public DTOs; CatalogItem fields serialize flattened.
- Object or singleton-array video_data, relationship IDs, zero sentinels, season and related-novel metadata.
- Bounded subtitle/secondary metadata parsing; unknown future data_type values are preserved.
- Episode index normalization, title fallback for blank/series-synopsis/repeated titles, cover selection/expiry and engagement counters.
- Omitted disable_play is playable=false and playability_known=false; explicit values retain known locked/playable state.
- Added synthetic response, expected output and unknown-playability fixtures; extended verify_m3 and targeted parser/request tests.

Files touched:
- crates/core-protocol/src/catalog.rs
- crates/core-protocol/src/lib.rs
- crates/core-protocol/src/verify.rs
- fixtures/m3/series_detail_response.json
- fixtures/m3/series_detail_expected.json
- fixtures/m3/series_detail_unknown_playability_response.json

Commit chain:
- 105bdf2c6ba6b4fba3882176a31bbf346c20a149 — parser/request implementation
- 3d18c87e32e8aaff32f2f3b2646aec6350ae7d96 — DTO exports
- 49e63725bd83952b64da296eb54035434efe911e — Golden fixtures, verify_m3 and boundary tests
- 1a5f44b47a1063b6253b08d0795f9e7152f51e67 — rustfmt fixes in catalog.rs
- c8cc674cbc4ded30f16655e44d8ad020a4394a0c — rustfmt fixes in lib.rs

## CI and recovery

- Current run: Rust Fast CI #47713830340, event pull_request, exact head SHA c8cc674cbc4ded30f16655e44d8ad020a4394a0c, job 146285412258, in_progress when this handoff was written. Do not claim success before it completes.
- Earlier PM-CATALOG-014 CI #47712580856 passed on exact head 0a1c6685b9052964b9000c343035d1fa1080dfc6; it does not validate PM-CATALOG-016.
- Recent exact failures:
  - #47713610299 on 3d18c87e32e8aaff32f2f3b2646aec6350ae7d96, failed at Format due to series-detail method formatting; resolved by 1a5f44b47a1063b6253b08d0795f9e7152f51e67.
  - #47713716795 on 49e63725bd83952b64da296eb54035434efe911e, failed at Format due to helper/export formatting; resolved by c8cc674cbc4ded30f16655e44d8ad020a4394a0c.
- Counters: root_attempt_count=66, strategy_switch_count=2, infra_failure_count=1, same_root_failure_streak=2, last_deep_replan_at_root_attempt_count=50. No counters reset. A third consecutive failure at the same Format root triggers a materially different recovery strategy.
- PM-CATALOG-011/012/013/014 remain candidate implementations with audit pending. PM-CATALOG-016 is implemented but exact-head CI pending. M3 acceptance remains PARTIAL.

## Next action

Remain DEVELOPER / BUILD. Verify run #47713830340 against the exact current PR head c8cc674cbc4ded30f16655e44d8ad020a4394a0c. If green, implement PM-CATALOG-017 bounded SeriesBatch de-duplication, chunking and fallback budgets, followed by PM-CATALOG-020 and PM-CATALOG-021. Do not self-audit, merge PR #3, create Release, or set DONE.
