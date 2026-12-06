# M3 Developer Handoff — progress 21

## Role and exact repository state

- Role: **DEVELOPER / BUILD** only. This handoff is not an audit and does not claim independent acceptance.
- Milestone: M3 — protocol API parity.
- Work item / failure group: `M3-PROTOCOL-API-PARITY-001`.
- Main HEAD observed this round: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- Candidate branch: `rotator/m3-catalog-api-parity-20261206`.
- Candidate code SHA: `ab1ae0b7ea05886b3b3b05e07457f4c29aebb642`.
- PR #3 remains open and draft; do not merge it.
- Go compatibility checkpoint: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`.
- Only pinned Go Core source was used for this slice; no lvguo-core source was consulted.
- MIT-only license remains; no second license added.
- `audit_sha: null`; no independent AUDITOR or REVIEWER result is claimed.
- `AUD-M0-002` remains OPEN and mandatory before release.

## Implemented this progress: PM-CATALOG-013 classic rank groups and rows

Added the classic BookMall ranking protocol slice:

- Rank group request uses the fixed `经典` discovery tab and signed BookMall tab endpoint.
- Rank group parser recursively finds `rank_with_category_data.rank_algo_list`, preserves first-seen IDs and name order, caps unique groups and enforces the Go depth/node budget.
- A streaming `serde::de::DeserializeSeed` preflight checks the complete JSON token tree (depth 12, 512 values) before materializing the full `Value`; trailing JSON is rejected. This prevents the collector's 100-group result cap from bypassing validation of the unconsumed tail.
- Rank rows request uses the signed cell-change endpoint and preserves legacy parameter order: cell_id, show_type, offset, limit, change_type, tab_type, client_req_type, user_is_login.
- Empty or whitespace-only cell ID resolves to Go's observed default cell `7224069876808155173`; explicit IDs and offsets are bounded.
- Rank row parser accepts object/array book_data, number-or-string wire values, recommendation rank as an object or JSON object string, author/title normalization, score conversion, malformed field rejection and a 100-row cap.
- Missing or null `next_offset` is derived from the raw wire row count (before filtering), matching Go behavior. Last pages normalize next offset to zero and omit `next_offset` on JSON serialization.
- Added synthetic response/expected fixtures for groups, populated rows, last page and empty page, with route/order, cursor-offset, malformed and bounds regression tests; expanded `verify-m3`.

Files changed by the rank slice:
- `crates/core-protocol/src/catalog.rs`
- `crates/core-protocol/src/lib.rs`
- `crates/core-protocol/src/verify.rs`
- `fixtures/m3/rank_groups_response.json`
- `fixtures/m3/rank_groups_expected.json`
- `fixtures/m3/rank_rows_response.json`
- `fixtures/m3/rank_rows_expected.json`
- `fixtures/m3/rank_rows_last_response.json`
- `fixtures/m3/rank_rows_last_expected.json`
- `fixtures/m3/rank_rows_empty_response.json`
- `fixtures/m3/rank_rows_empty_expected.json`

PM-CATALOG-013 is an implementation candidate, not accepted. The exact latest CI run below must be checked before marking the code slice CI-green.

## Exact CI history in this progress

Four engineering failures occurred after progress20. The prior cumulative root count was 57; these four failures bring it to 61. No failure was reset.

| Run | Failed SHA | Failed step | Cause and resolution |
|---|---|---|---|
| [#47710250255](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47710250255) | `2444fdcbfe3521a6db67bc72d75760a58bdbeff1` | Format | Initial rank slice rustfmt differences; exact formatting was applied in `a9e0d51d8faa4b35d8bec747dadd08598e112483`. |
| [#47710346958](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47710346958) | `a9e0d51d8faa4b35d8bec747dadd08598e112483` | Clippy | Test used direct `.unwrap()` on serialized JSON object; replaced with checked `as_object()` handling in the rank preflight correction commit chain, ending at `ab1ae0b7ea05886b3b3b05e07457f4c29aebb642`. |
| [#47710674343](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47710674343) | `7e1bd39ffd4271ca7d20e93aeff650438c55858c` | Format | New rank preflight implementation had rustfmt differences in the streamed visitor and regression assertions; formatted in the subsequent correction commits. |
| [#47710775320](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47710775320) | Intermediate SHA recorded on the linked GitHub Actions run | Format | An intermediate visitor-signature edit was malformed while applying formatter changes. The exact signatures were repaired in the final candidate `ab1ae0b7ea05886b3b3b05e07457f4c29aebb642`. |

Latest exact candidate workflow:
- Run: [#47710801595](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47710801595).
- Required head SHA: `ab1ae0b7ea05886b3b3b05e07457f4c29aebb642`.
- At handoff cut, its final status has not been independently re-confirmed in the persisted state record. Treat it as **CI_PENDING_VERIFICATION** until the live Actions API shows `completed / success` and the workflow run `head_sha` exactly equals the candidate SHA.
- Do not assume a success from a previous SHA. Verify the actual job steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory.

## Cumulative recovery counters (append-only)

- `root_attempt_count: 61` (previous 57 plus the four failed attempts listed above).
- `strategy_switch_count: 2` (unchanged; no three same-root consecutive failure threshold has been reached).
- `infra_failure_count: 1` (unchanged; no new infrastructure issue counted).
- `same_root_failure_streak: 2` (the last two failed attempts were Format; the pending current run must be verified. A success resets the streak. A third consecutive same-root failure requires an automatic strategy switch).
- `last_deep_replan_at_root_attempt_count: 50`.
- Do not clear counters. See progress19 and progress20 handoffs for prior cumulative failure history.

## M3 acceptance status and remaining KEEP rows

- PM-CATALOG-011 Discovery: implementation candidate; exact CI green on `125de4b1f2898bc587b4f5a18aa7f0f6af55f52f`; independent audit pending.
- PM-CATALOG-012 Category Front/Landing: implementation candidate; exact CI green on `125de4b1f2898bc587b4f5a18aa7f0f6af55f52f`; independent audit pending.
- PM-CATALOG-013 classic rank: implementation candidate at `ab1ae0b...`; current exact CI pending live verification.
- Still pending implementation: PM-CATALOG-014 ShortRank content/board/change variants and exact excluded JSON fields; PM-CATALOG-016 Series detail and secondary metadata / unknown playability semantics; PM-CATALOG-017 bounded SeriesBatch deduplication, chunking and fallback request budget; PM-CATALOG-020 Person and PersonWorks tabs/cursor / `json:"-"` contracts; PM-CATALOG-021 ShortFilterPanel/ShortFilter selection and cursor round-trip.
- M3 technical acceptance: PARTIAL.
- AUDITOR: NOT STARTED. REVIEWER: NOT STARTED.
- `audit_sha: null`. Keep `AUD-M0-002` OPEN until its independent gate is satisfied.

## Next role and exact next action

Continue as **DEVELOPER / BUILD** on the same M3 work item. First read the live workflow run `47710801595`; verify it is completed/success on exact head `ab1ae0b7ea05886b3b3b05e07457f4c29aebb642`. If green, set the same-root streak to zero and proceed to PM-CATALOG-014 ShortRank. If it fails, append the failure to the ledger, increment the cumulative counter, and apply the automatic three-same-root strategy-switch rule if reached. Preserve all KEEP rows; do not self-audit, merge PR #3, create a Release, or set DONE.
