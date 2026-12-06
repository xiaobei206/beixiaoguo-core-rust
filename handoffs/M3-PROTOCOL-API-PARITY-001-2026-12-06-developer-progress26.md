# M3 Developer Handoff — progress 26

## Role and exact source state

- Current role: `DEVELOPER` / `BUILD`; do not self-audit.
- Milestone/work item/failure group: `M3` / `M3-PROTOCOL-API-PARITY-001`.
- Live `main` SHA: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- Candidate branch: `rotator/m3-catalog-api-parity-20261206`.
- Latest candidate/code/patch SHA: `df99f1c56594fb4021d68b79d484c1f8ce23e875`.
- Pull request: #3, open and draft; base SHA matches current main. Do not merge before independent review.
- Go Core compatibility baseline: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`. This turn read the pinned Go Core source for Person/PersonWorks and ShortFilter and did not read lvguo sources.

## Implemented: PM-CATALOG-020 and PM-CATALOG-021

Candidate commit `7d12994e9510bc3682297a95e76e40b680e41e4c` added the Person profile, tabs, works, cursor, short-filter panel/query, and fixture-backed verification. Subsequent candidate commits applied the exact formatting output from CI, corrected two cursor-validator calls, and grouped ShortFilter paging inputs into `CatalogShortFilterResolvedOptions`.

Current candidate adds:
- DTOs and request/response adapters for public profile, profile works tabs/pages, bounded `pw1.` cursors, short-filter selector rows and content, and bounded selection-bound `sf1.` cursors.
- An independently configurable `distribution_origin` for the short-filter route.
- Synthetic fixtures (no live user data) for Person profile, works tab selection, works cursor/page, filter panel, filtered content, and expected JSON.
- `verify_m3_person_filter` checks request method/route/body, Golden JSON, selected tab identity, cursor binding/malformed-token rejection, selection round-trip, and independent distribution origin.

Files changed in the feature commit include `crates/core-protocol/src/catalog.rs`, `crates/core-protocol/src/lib.rs`, `crates/core-protocol/src/verify.rs`, and nine new `fixtures/m3/*person*` / `fixtures/m3/*short_filter*` fixtures. Existing KEEP rows and MIT-only licensing were not removed or weakened. No independent audit was performed.

## Exact CI and failure recovery evidence

The three failed candidate attempts were counted cumulatively, each with a distinct root cause:
1. Run [47718387553](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47718387553), head `7d12994e9510bc3682297a95e76e40b680e41e4c`: Format failed due to rustfmt output for appended code. Applied all 60 rustfmt diff blocks from its job log; follow-up run verified Format success.
2. Run [47718546297](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47718546297), head `299af3b3a496424b68858928aabbe7d3280a91fe`: Clippy compile failed because two sites called the wrong validator name. Corrected both to `valid_person_works_cursor`.
3. Run [47718629288](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47718629288), head `ad3f4c498150a1fe4670ae0e45acf675a035905c`: Clippy rejected the new ShortFilter builder for too many arguments. Changed it to take the already bounded `CatalogShortFilterResolvedOptions` value instead of separate paging arguments.

Final exact candidate CI: [Rust Fast CI #47718726113](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47718726113), job `146301063732`, event `pull_request`, head SHA exactly `df99f1c56594fb4021d68b79d484c1f8ce23e875`, completed / success. Format, Clippy, Build, Test, release panic/unsafe policy, and dependency license/advisory checks passed. This green run proves CI only for the candidate SHA, not main, audit, or milestone acceptance.

## Counters and next action

- `root_attempt_count`: 78 (prior 75 plus the three evidenced technical failures).
- `strategy_switch_count`: 4 (no three-consecutive-same-root threshold reached).
- `infra_failure_count`: 1 (unchanged; these were engineering failures).
- `same_root_failure_streak`: 0 after the repaired candidate passed exact CI.
- `last_deep_replan_at_root_attempt_count`: 50. Per policy the next cumulative deep replanning point is 100, not a per-session reset.

Next role remains `DEVELOPER`. Resume with the next unclosed parity KEEP row, `PM-DANMAKU-022`, using the pinned Go Core source, synthetic fixtures and exact candidate CI. Continue M3 in roadmap order; then record KEEP evidence and hand off for a separate AUDITOR. `audit_sha` and `reviewed_sha` remain null. The global `AUD-M0-002` source-rights gate remains open as a pre-Release gate but does not block safe M3 development.
