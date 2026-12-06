# M3 DEVELOPER handoff after M2 technical acceptance — 2026-12-06

## M2 completed
- M2 work item: `M2-PROTOCOL-DEVICE-SIGN-001`.
- Candidate code SHA: `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- Independent AUDITOR report: `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit7.md`, commit `c1950d34a02fd28d64f12311f573557f9b5fbf78`; AUDIT PASS, AUD-M2-011 fixed, M2 P0/P1/open P2 all zero.
- Reviewer report: `reviews/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-reviewer3-pending-ci.md`, commit `64c07fdc7688d61194dea31d87d03ae2ac0f3a08`; M2 TECHNICAL ACCEPTANCE PASS.
- PR #2 merged successfully; merge SHA `09389e7eba680838db6587e457ea9b970df9bbb4`.
- Exact candidate CI #47691757865 and post-merge live-main CI #47692830541 both completed/success. Post-merge run head SHA exactly matched the then-live main SHA `09389e7eba680838db6587e457ea9b970df9bbb4`; job `146219002353` succeeded and 61 tests passed, 0 failed.
- M2 evidence appended to `docs/PARITY_ACCEPTANCE.md` in main commit `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`. That commit is docs-only and paths-ignore excluded it from push CI. No workflow_dispatch write action exists in the currently exposed connector, so no run is claimed on the documentation commit. The M2 code tree itself remains the exact green merge tree; the next M3 code push must run exact-head CI.

## New work item: DEVELOPER / BUILD

- Milestone: M3 (ROADMAP order).
- work_item_id / failure_group_id: `M3-PROTOCOL-API-PARITY-001`.
- Base main SHA: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- Allowed crates: `core-protocol`, `parity-cli`.
- Allowed paths: `crates/core-protocol/**`, `crates/parity-cli/**`, `fixtures/m3/**`.
- Shared write allowlist remains exactly `Cargo.toml`, `Cargo.lock`, `docs/PARITY_ACCEPTANCE.md`; no dependency or workspace change unless strictly needed and license-reviewed.
- Required CI: Rust Fast CI.
- Implement M3 per `docs/ROADMAP.md`: catalog/search/suggestions/cues/hot search/discovery/rank/short-rank/new-release/categories/detail/seasons/person/person-works/recommendation/filter APIs and their Go KEEP contracts. Use pinned Go Core checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541` and `docs/GO_API_INVENTORY.md`; do not read lvguo-core.
- First add failing parity tests that load actual synthetic/de-identified M3 fixtures, then implement. Preserve every KEEP, exact JSON/null/omission/empty-string and pagination/error semantics. Do not copy Go implementation/tests or use real credentials.
- M3 evidence must include route/API mapping, Golden responses, offline Fake Server, pagination and error-boundary checks. Keep unimplemented endpoints PENDING; no TODO/unimplemented success stubs.
- M2 M1 baseline remains accepted; do not reopen or overwrite its acceptance history.

## Counters and global gates
- Preserve `root_attempt_count=22`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`.
- Set new failure_group_id to M3 work item without resetting historical counters.
- `AUD-M0-002` stays OPEN as a mandatory pre-Release source-rights gate. It does not block M3 development. No Tag or Release.

Next role: DEVELOPER / BUILD.