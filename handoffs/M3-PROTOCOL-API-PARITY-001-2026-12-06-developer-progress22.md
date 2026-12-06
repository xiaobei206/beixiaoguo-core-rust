# M3 Developer Handoff — progress 22

## Role and exact repository state

- Role: **DEVELOPER / BUILD** only. This is an implementation handoff, not an audit or review.
- Milestone: M3 — protocol API parity.
- Work item / failure group: `M3-PROTOCOL-API-PARITY-001`.
- Main HEAD: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- Candidate branch: `rotator/m3-catalog-api-parity-20261206`.
- Latest candidate code SHA: `0a1c6685b9052964b9000c343035d1fa1080dfc6`.
- PR #3: open, draft, base `main`, head exactly `0a1c6685b9052964b9000c343035d1fa1080dfc6`. Do not merge.
- Go compatibility checkpoint: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`.
- Only the pinned Go Core baseline was used for compatibility; no lvguo-core source was read.
- License remains MIT-only. No second license was added and no KEEP was removed or downgraded.
- `audit_sha: null`; no independent AUDITOR or REVIEWER result is claimed.
- `AUD-M0-002` remains OPEN as a pre-Release rights gate. It does not block safe M3 engineering work.

## Implemented this progress: PM-CATALOG-014 ShortRank

Added the short-drama ranking endpoint to the Rust protocol layer:

- Public option, selector, board, actor/work row, rank-change, raw response, public page, cursor and resolved-option types.
- Selector validation and Go-compatible default `content=all`; continuation cursors are bound to the selected content and board.
- Compact `sr1.` continuation cursor with version, offset, seen IDs, session, content and board. Tokens use canonical raw URL-safe Base64 JSON and enforce size, ID, selector, session and count limits.
- Signed V5 GET builder for `/reading/bookapi/bookmall/cell/change/v1/`, including the observed cell ID `7470092475068071998`, tab type 26, query ordering, `_rticket` and ticket header, no legacy `ts`, initial/continuation change type, work `filter_ids`, actor omission of `filter_ids`, session and V5 request headers.
- Bounded response parser for category selectors and nested boards; mixed work and actor row parsing; recommendation JSON string/object compatibility; work and actor score mapping; promoted flag; actor identity fallback, intro/details/rank-change parsing.
- Cross-page de-duplication, stable global row positions, selected content/board resolution and strict continuation progress/session validation.
- Added synthetic/de-identified work and actor Golden response/expected fixtures and expanded `verify_m3` to check parser output, request route/order, cursor round-trip/binding, and actor/work continuation behavior.

Files changed by this slice:
- `crates/core-protocol/src/catalog.rs`
- `crates/core-protocol/src/lib.rs`
- `crates/core-protocol/src/verify.rs`
- `fixtures/m3/short_rank_work_response.json`
- `fixtures/m3/short_rank_work_expected.json`
- `fixtures/m3/short_rank_actor_response.json`
- `fixtures/m3/short_rank_actor_expected.json`

Candidate commits in order:
1. `e992beba6a58460a844b935cc6fe754c49590d6a` — initial short-rank protocol implementation.
2. `0932921ab36f23a052bdc05a1e3a35e5313b3bbc` — synthetic work/actor Golden fixtures and verifier.
3. `50dc369452502d401ac0e9a55a4329b2cb78466d` — formatter corrections applied from exact Rust Fast CI rustfmt diff.
4. `0a1c6685b9052964b9000c343035d1fa1080dfc6` — fixed the borrow/move issue by owning the row ID before moving the row into the page.

## Exact CI evidence and failures

The following failures are append-only and reflected in the cumulative counter:

| Run | Head SHA | Failed step | Root cause / resolution |
|---|---|---|---|
| [#47712230772](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47712230772) | `e992beba6a58460a844b935cc6fe754c49590d6a` | Format | Rustfmt diff in new ShortRank code; subsequent formatter application included in the correction chain. |
| [#47712293950](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47712293950) | `0932921ab36f23a052bdc05a1e3a35e5313b3bbc` | Format | Same formatting root remained after the fixture/verifier commit; 34 formatter hunks across catalog.rs, lib.rs and verify.rs were applied exactly. |
| [#47712442384](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47712442384) | `50dc369452502d401ac0e9a55a4329b2cb78466d` | Clippy | E0505: row ID borrowed from `item.actor_id`/ `item.series_id` while moving `item`; changed to an owned String before insertion. |

Latest exact candidate CI:
- Workflow: Rust Fast CI.
- Run: [#47712580856](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47712580856).
- Run head SHA: `0a1c6685b9052964b9000c343035d1fa1080dfc6` — exact match to candidate branch and PR #3 head at verification.
- Event: `pull_request`.
- Status/conclusion: `completed / success`.
- Job ID: `146281460231`, completed/success.
- Verified successful steps: release panic/unsafe policy, Format, Clippy, Build, Test, Dependency license and advisory checks. M0-only seed-state report was skipped as expected for this workspace.
- Do not infer M3 acceptance from CI: independent AUDITOR and REVIEWER are still NOT STARTED.

## Cumulative recovery counters

Live state at the start of this progress had root_attempt_count 61, strategy_switch_count 2, infra_failure_count 1, same_root_failure_streak 0. Three failed candidate CI runs occurred above; the latest exact candidate CI is green.

- `root_attempt_count: 64` (61 + 3 failed attempts; never reset).
- `strategy_switch_count: 2` (no three-consecutive-same-root threshold reached).
- `infra_failure_count: 1` (unchanged).
- `same_root_failure_streak: 0` (latest CI completed successfully).
- `last_deep_replan_at_root_attempt_count: 50`.

## Acceptance and remaining M3 KEEP scope

- PM-CATALOG-011 Discovery: implementation candidate, prior exact CI green, independent audit pending.
- PM-CATALOG-012 Category Front/Landing: implementation candidate, prior exact CI green, independent audit pending.
- PM-CATALOG-013 classic rank groups/rows: implementation candidate, exact CI green on `ab1ae0b7ea05886b3b3b05e07457f4c29aebb642`, independent audit pending.
- PM-CATALOG-014 ShortRank: implementation candidate, exact CI green on `0a1c6685b9052964b9000c343035d1fa1080dfc6`, independent audit pending.
- Still pending implementation: PM-CATALOG-016 series detail and secondary metadata / unknown playability semantics; PM-CATALOG-017 bounded SeriesBatch de-duplication/chunking/fallback budgets; PM-CATALOG-020 Person and PersonWorks tabs/cursor/`json:"-"` contracts; PM-CATALOG-021 ShortFilterPanel/ShortFilter selection and cursor round-trip.
- M3 technical acceptance remains PARTIAL. AUDITOR and REVIEWER must not be skipped or substituted by this developer session.

## Next role and action

Continue as **DEVELOPER / BUILD** on M3. Next implementation target: **PM-CATALOG-016 Series detail and secondary metadata**, using only the pinned Go Core checkpoint, then PM-CATALOG-017, PM-CATALOG-020 and PM-CATALOG-021 in roadmap order. Preserve all KEEP rows; do not self-audit, merge PR #3, create a Release, or set DONE.
