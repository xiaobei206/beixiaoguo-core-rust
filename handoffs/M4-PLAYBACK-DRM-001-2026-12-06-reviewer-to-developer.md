# M4-PLAYBACK-DRM-001 — REVIEWER handoff to DEVELOPER

- Completed role: **REVIEWER** / mode **REVIEW**.
- Next role: **DEVELOPER** / mode **BUILD**.
- M3 disposition: TECHNICAL ACCEPTANCE PASS; PR #3 merged.
- M3 Reviewer report path: `reviews/M3-PROTOCOL-API-PARITY-001-2026-12-06-reviewer-final.md`.
- M3 Reviewer report commit: `711d1fd6e2b516d28eaf713352d612127d186543`.
- Current live main HEAD: `cb43301f2655d391210a92c4b8a24c63e6bcb60f`.
- M3 merge commit: `cb43301f2655d391210a92c4b8a24c63e6bcb60f`.
- M3 accepted code SHA: `bc3e674501736d8474cfd0d78c54b21ec2faf0cf`.
- M3 final CI-verified PR head: `500f773c4f9b26a5b5a4be5bd538b21582751f3c`; exact PR-head Rust Fast CI #47729257993 passed. Its tree is identical to the merge tree.
- Preserve counters: root_attempt_count=84; strategy_switch_count=4; infra_failure_count=1; same_root_failure_streak=0; last_deep_replan_at_root_attempt_count=50.

## New work item — M4 / BUILD

- work_item_id / failure_group_id: `M4-PLAYBACK-DRM-001`.
- Base main SHA: `cb43301f2655d391210a92c4b8a24c63e6bcb60f`.
- Allowed crates: `core-playback`, `parity-cli`.
- Allowed paths: `crates/core-playback/**`, `crates/parity-cli/**`, `fixtures/m4/**`.
- Shared write allowlist remains exactly `Cargo.toml`, `Cargo.lock`, `docs/PARITY_ACCEPTANCE.md`; add only dependencies/workspace membership strictly required and license-reviewed.
- Required CI: Rust Fast CI.
- Milestone scope from `docs/ROADMAP.md`: playback route selection, Dynamic/DASH parsing, playback identity, DRM/KeyMaterial association and diagnostics.
- Exit criteria: route order, request budgets, error degradation and key-context/lifecycle regression tests all pass with synthetic fixtures and Fake Transport; exact-SHA CI; independent AUDITOR; Reviewer decision.

## Mandatory M3 ledger follow-up

The final reviewer acceptance append was deliberately not left as an unverified docs-only PR-head commit. The previously green PR head `500f773c...` was restored before merge; the merged main tree remains exactly CI-verified. Therefore the current main `docs/PARITY_ACCEPTANCE.md` still has prior M3 candidate rows marked pending. In the first code-bearing M4 change, append one new final M3 row with:
- accepted code SHA `bc3e674501736d8474cfd0d78c54b21ec2faf0cf`;
- AUDITOR report commit `20755e99fbeba2b5dc58b65bdae12c46a6369ebf`;
- Reviewer report commit `711d1fd6e2b516d28eaf713352d612127d186543`;
- candidate CI #47729117653 and final PR-head CI #47729257993;
- M3 merge main SHA `cb43301f2655d391210a92c4b8a24c63e6bcb60f`;
- PM-CATALOG-017 remains KEEP and its total preflight/chunk/fallback budget integration is owned by M6;
- AUD-M0-002 remains a mandatory pre-Release source-rights gate.
Do not rewrite or delete any prior acceptance row.

## M4 implementation guardrails

1. Re-read main/state and M4 source inventory before code changes. Go Core remains the behavior baseline; do not read lvguo-core sources.
2. Add failing tests and synthetic/de-identified fixtures before implementation. Cover candidate route priority, Dynamic/DASH parsing, malformed responses, downgrade/error behavior, identity isolation/rotation, key-material per-stream association and redaction/serialization boundaries.
3. Never serialize/log DRM KeyMaterial; do not share key material between streams. Keep any secret bytes synthetic.
4. Use bounded requests and preserve cancellation/timeout/error semantics. Do not implement or claim the PM-CATALOG-017 end-to-end series-batch budget as complete here; it is an M6-owned integration gate.
5. Keep Cargo package/workspace licensing MIT-only. Do not add GPL/AGPL or unreviewed dependencies. Do not change KEEP rows or widen allowed paths.
6. Run fmt, clippy, build, test, parity-cli verify-m1/m2/m4 as applicable, then exact-head Rust Fast CI. Record code SHA and candidate PR head separately.
7. Commit the candidate and return to independent AUDITOR. Do not self-audit, merge or pre-award Reviewer PASS.

Global rights gate: `AUD-M0-002` remains OPEN; no Tag or Release is authorized.
