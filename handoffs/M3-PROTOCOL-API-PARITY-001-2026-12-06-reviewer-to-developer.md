# M3-PROTOCOL-API-PARITY-001 — REVIEWER handoff to DEVELOPER

- Completed role: **REVIEWER**.
- Decision: **RETURN_TO_DEVELOPER**; same work item and failure group.
- Main HEAD: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Prior candidate code SHA: e494157210bd8e0a579ad11c6e8aa82c1140bafb.
- Current PR #3 head: 6eb5ff55729f952850e3c1d150b3f802b99141f9; PR remains open/draft/unmerged.
- Exact candidate CI: Rust Fast CI 47727272070, head SHA e494157210bd8e0a579ad11c6e8aa82c1140bafb, completed/success; job 146328315875 completed/success; 113 passed / 0 failed.
- AUDITOR report commit: 270f63e18f01c8cf62ea3a2e7e918b2d44ad9cc2.
- REVIEWER report commit: bfe206dbfeef62bf5354b1d41134ad65b926c0dd.

## Developer patch requirements

1. Fix **AUD-M3-005** in crates/core-protocol/src/danmaku.rs: invalid comment_id wire conversion failures skip only that row, matching pinned Go Core danmaku.go; they must not fail the complete page. Preserve valid string/numeric/null/missing ID behavior and existing ID length/control-character checks.
2. Add a synthetic fixture containing a malformed ID plus a valid row; extend verify_m3_danmaku so the real fixture verifier proves that only the malformed row is skipped.
3. Fix **AUD-M3-006** in the verify_m3 documentation comment to accurately describe the full fixture-backed M3 surface. Do not weaken or remove verifiers, assertions, or fixtures.
4. Run full applicable fmt/clippy/build/test and parity-cli verify-m3; commit/push to the existing PR branch; verify new exact-head Rust Fast CI and update PR body.
5. Hand back to **AUDITOR** for a fresh independent audit of the new exact candidate SHA. Do not merge PR #3 or claim M3 acceptance.

AUD-M3-003 is not part of this patch: retain PM-CATALOG-017 as KEEP and preserve its explicit M6 gate for a single operation budget wired across device preflight, all chunks and fallback attempts. Do not present the protocol tracker primitive as end-to-end budget enforcement.

## State continuity

Preserve root_attempt_count=83, strategy_switch_count=4, infra_failure_count=1, same_root_failure_streak=0, and last_deep_replan_at_root_attempt_count=50. Do not reset counters or change the failure group. The current exact CI evidence remains attached only to prior code SHA e494157...; a new code SHA requires a new exact-head CI run.

Global AUD-M0-002 remains a mandatory pre-Release source-rights gate. No Release is authorized.
