# M3 Developer Handoff — progress 20

## Role and exact repository state

- Role: **DEVELOPER / BUILD** only. This handoff is not an audit and does not claim independent acceptance.
- Milestone: M3 — protocol API parity.
- Work item / failure group: `M3-PROTOCOL-API-PARITY-001`.
- Current main HEAD: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- Candidate branch: `rotator/m3-catalog-api-parity-20261206`.
- Latest candidate code SHA: `125de4b1f2898bc587b4f5a18aa7f0f6af55f52f`.
- PR #3: open, draft, unmerged; live PR head was checked and equals the candidate SHA.
- Go compatibility checkpoint: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`.
- Only the pinned Go Core compatibility baseline was used for API contracts. No lvguo-core source was read.
- MIT-only license remains in effect; no second license was added.
- Source rights gate `AUD-M0-002` remains OPEN and is a mandatory pre-release gate.
- `audit_sha: null`; no AUDITOR or REVIEWER conclusion is claimed. Do not merge PR #3 or create a Release.

## Completed engineering slice: PM-CATALOG-011 Discovery

Implemented a bounded v1.0.3 BookMall discovery protocol slice in `crates/core-protocol`:

- Fixed supported discovery channels/aliases and their distinct request tab, response tab and bottom-tab values.
- Signed initial tab request and signed cell-change continuation request, preserving legacy query order and the encoded bottom-tab list.
- Preloaded tab parser, including the matching response tab, nested cell data, video cards and the first usable service-issued cell continuation.
- Cell-change parser for object/array cell views, nested video/book payloads, number/string wire integers, service status, session and offset validation.
- Bounded recursive collection parsing with a depth limit, per-list limit, aggregate fan-out limit and final item cap.
- Opaque canonical `d1.` URL-safe Base64 cursor using Go's exported JSON field names, binding the selected channel and service continuation.
- Continuation resolution rejects a cursor reused with a different explicit channel.
- Page finalization applies first-seen ID deduplication with preloaded rows before appended cell rows, checks offset advancement and creates the next cursor.
- Public DTO exports, synthetic/de-identified Golden fixtures, malformed/bounds tests and `parity-cli verify-m3` coverage.

Discovery implementation files:
- `crates/core-protocol/src/catalog.rs`
- `crates/core-protocol/src/lib.rs`
- `crates/core-protocol/src/verify.rs`

Fresh synthetic fixture files:
- `fixtures/m3/discover_tab_response.json`
- `fixtures/m3/discover_tab_expected.json`
- `fixtures/m3/discover_change_response.json`
- `fixtures/m3/discover_change_expected.json`
- `fixtures/m3/discover_last_response.json`
- `fixtures/m3/discover_last_expected.json`

The source-level implementation is a protocol-layer candidate. Full behavioral parity still requires independent review against every KEEP detail and caller/runtime integration checks; do not mark PM-CATALOG-011 accepted based only on the Rust test result.

## Exact CI evidence for the current candidate

- Workflow: Rust Fast CI.
- Run: [#47709701607](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47709701607).
- Exact workflow head SHA: `125de4b1f2898bc587b4f5a18aa7f0f6af55f52f`.
- Run state: `completed / success`.
- Job: `146272256650`, completed / success.
- Format: success.
- Clippy: success.
- Build: success.
- Test: success.
- Dependency license and advisory checks: success.
- Release panic / unsafe policy: success.
- Post-job cleanup: success.
- M0 seed reporting step was skipped by the workflow as designed; it is unrelated to this M3 candidate.

Test output at this exact SHA:
- core-model: 17 passed, 0 failed.
- core-protocol: 69 passed, 0 failed.
- parity-cli unit: 1 passed, 0 failed.
- CLI integration: 7 passed, 0 failed.
- Total observed unit/integration tests: 94 passed, 0 failed.
- Both default and explicit fixture-directory `verify-m3` CLI integration commands passed.

This is exact-SHA CI evidence only. It is not a substitute for independent AUDITOR or REVIEWER acceptance, real upstream/device validation, or the global source-rights gate.

## Engineering failure ledger additions (cumulative)

Progress19 recorded `root_attempt_count: 53`. Four additional distinct engineering failures were observed during the Discovery slice; cumulative count is now 57. No infrastructure failures were observed in this progress and no failures were reset.

| Run | Failed SHA | Failed step | Root cause | Resolution |
|---|---|---|---|---|
| [#47709262869](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47709262869) | `f5d949f6e4b234cf9519b6d42938ba4143d00294` | Format | Discovery slice had rustfmt differences across protocol, public exports and verifier. | Exact formatter hunks from CI output applied in `b9941170de3ef52c9cbb33dfb3c363be0102f2cf`. |
| [#47709377733](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47709377733) | `b9941170de3ef52c9cbb33dfb3c363be0102f2cf` | Clippy / compile | Discovery test module omitted `CatalogDiscoverChange`; manual match should use `unwrap_or_default`. | Added missing test import, simplified result fallback, and made bounded object-array validation independent of the smaller shared array ceiling in `4a4cce388f7f4bb5ab978c72bd8dcb7f21192de8`. |
| [#47709532058](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47709532058) | `4a4cce388f7f4bb5ab978c72bd8dcb7f21192de8` | Format | One remaining continuation finder expression did not match rustfmt output. | Applied the exact remaining formatter hunk in `74fe8d2b9b1af2e9525d069fe20a50fb942edfca`. |
| [#47709596109](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47709596109) | `74fe8d2b9b1af2e9525d069fe20a50fb942edfca` | Test | Discovery Golden expected fixture contained an empty field omitted by the DTO serializer; a negative pagination test used a genuinely advancing offset, so it was valid rather than invalid. The M3 verifier failed on the same Golden mismatch. | Removed the omitted empty field from the synthetic expected fixture and changed the negative case to a non-advancing offset in `125de4b1f2898bc587b4f5a18aa7f0f6af55f52f`. |

Cumulative counters after progress20:
- `root_attempt_count: 57`.
- `strategy_switch_count: 2` (unchanged; no three consecutive same-root failures occurred in this progress).
- `infra_failure_count: 1` (unchanged).
- `same_root_failure_streak: 0`.
- `last_deep_replan_at_root_attempt_count: 50`.
- The mandatory deep replan at cumulative failure 50 was already recorded in progress19. Counters and failure history remain append-only.

For the preceding cumulative attempts 1–53 and their full exact-SHA causes/resolutions, see progress19 and earlier immutable handoffs; do not reconstruct or reset that history from this summary.

## Acceptance status and remaining M3 KEEP rows

- PM-CATALOG-012 Category Front/Landing: implementation candidate; exact candidate CI green; independent audit and acceptance pending.
- PM-CATALOG-011 Discovery: implementation candidate; exact candidate CI green; independent audit and acceptance pending.
- M3 technical acceptance: PARTIAL.
- AUDITOR: NOT STARTED.
- REVIEWER: NOT STARTED.
- `audit_sha: null`.
- `AUD-M0-002: OPEN_PRE_RELEASE_RIGHTS_GATE`.

Still unimplemented / pending:
- PM-CATALOG-013 classic rank groups/rows and exact NextOffset JSON semantics.
- PM-CATALOG-014 ShortRank content/board/change variants and exact excluded JSON fields.
- PM-CATALOG-016 Series detail and secondary metadata / unknown playability semantics.
- PM-CATALOG-017 bounded SeriesBatch deduplication, chunking and fallback request budget.
- PM-CATALOG-020 Person and PersonWorks tabs/cursor / `json:"-"` contracts.
- PM-CATALOG-021 ShortFilterPanel/ShortFilter selection and cursor round-trip.

## Next role and task

Continue as **DEVELOPER / BUILD**, same M3 work item and failure group. Next implement PM-CATALOG-013 rank groups and rows against the same pinned Go checkpoint. Preserve every KEEP and stay within the state file's allowed paths. Do not self-audit, do not merge PR #3, and do not promote M3 to AUDITOR until every M3 KEEP row is developer-complete. After each source/test change, commit to the candidate branch, verify exact-head Rust Fast CI and persist the updated progress and cumulative counters to `rotator-state`.
