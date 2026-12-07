# M3-PROTOCOL-API-PARITY-001 — Final independent REVIEWER decision

- Role: **REVIEWER** / mode **REVIEW**.
- Decision: **M3 TECHNICAL ACCEPTANCE PASS; PR #3 MERGED**.
- Main before review: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- Candidate code SHA: `bc3e674501736d8474cfd0d78c54b21ec2faf0cf`.
- Candidate/PR verified head: `500f773c4f9b26a5b5a4be5bd538b21582751f3c`.
- AUDITOR report commit: `20755e99fbeba2b5dc58b65bdae12c46a6369ebf`; report `audits/M3-PROTOCOL-API-PARITY-001-2026-12-06-reaudit-bc3e674.md`.
- Latest rotator-state HEAD at review start: `e352807559bd4e4a56f10caa4f7b444f0dcdf8cc`.

## Independent verification

1. Re-fetched live `main`, `rotator-state`, PR #3, the audit report, the audit handoff, the acceptance ledger, ROADMAP/MATRIX, root Cargo manifest and LICENSE. The required active role was REVIEWER.
2. Compared `a8c33445...` to the final PR head `500f773c...`: 90 commits ahead / 0 behind, 83 changed paths. Every path is under `crates/core-protocol/**`, `crates/parity-cli/**`, `fixtures/m3/**`, or the authorized append-only `docs/PARITY_ACCEPTANCE.md`. No workflow, dependency, lockfile, license or unauthorized path change.
3. Verified candidate code SHA `bc3e674...` and the final PR head `500f773...` are the intended parent/patch chain; the final PR-head delta after the code SHA is the append-only M3 acceptance evidence already included before this decision.
4. Independently inspected the Danmaku parser, fixture-driven verifier, and pinned Go Core `danmaku.go` at `b4e4685d1f41246b2d418c68322853c4b88a3541`. Null/missing comment behavior remains distinct from malformed typed rows; malformed non-null row shapes and wrong typed text are rejected; invalid `comment_id` conversion skips only the affected row, retaining the adjacent valid row. The verifier reads the checked-in positive, malformed-ID and six malformed-type fixtures and compares the complete parsed result to the expected JSON.
5. The repository still declares `license = "MIT"`; root LICENSE is the full MIT license. No second license or new dependency was introduced. Go Core remains the compatibility source. No lvguo-core source use is evidenced in this M3 work.

## Audit and KEEP decision

The independent AUDITOR result is `AUDIT_PASS_WITH_P2_FOLLOW_UPS`: P0=0, P1=0, one open P2 (`AUD-M3-003)). Findings AUD-M3-001/002/004/005/006 are verified fixed.

I accept `AUD-M3-003` only as an explicit M6-owned integration gate, not as completed M3 behavior. `PM-CATALOG-017` remains **KEEP** and is not downgraded: M6 must wire one non-resettable request budget across device preflight, every chunk and every fallback attempt, with a Fake-Transport integration test proving the aggregate cap. The global `AUD-M0-002` source-rights gate remains OPEN and mandatory before any public Release. Neither gate is waived by this M3 technical acceptance.

## Exact CI evidence

- Candidate code: Rust Fast CI run **47729117653**, event `pull_request`, `head_sha=bc3e674501736d8474cfd0d78c54b21ec2faf0cf`, completed/success; job **146334134934** completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory steps succeeded. Test log confirms 113 passed / 0 failed, including default and explicit `verify-m3` CLI tests.
- Final PR head: Rust Fast CI run **47729257993**, event `pull_request`, `head_sha=500f773c4f9b26a5b5a4be5bd538b21582751f3c`, completed/success; job **146334598507** completed/success with the same required steps and 113 passed / 0 failed.
- The intermediate code SHA `69ba357...` had a Format-only failure; the exact rustfmt correction is in `bc3e674...`. It is retained in history/counters and is not used as passing evidence.
- PR #3 was merged with expected head SHA `500f773c...`. Merge commit and new live main HEAD: **`cb43301f2655d391210a92c4b8a24c63e6bcb60f`**. The merge commit tree SHA **`8efd73721d95f3cd0c6a2c417e46d8278086b64a`** exactly equals the CI-verified final PR-head tree. No separate post-merge `push` workflow run was returned by the Actions API query; this report does not claim one. The identical tree is covered by the exact PR-head successful run above.

## Decision and next stage

M3 is technically accepted on the audited code and exact successful candidate/PR-head CI, with the explicit M6 KEEP gate above. PR #3 is closed/merged at the expected reviewed head. This is synthetic/offline protocol evidence only; there is no live-upstream or physical-device verification claim.

Next role: **DEVELOPER**, M4 / `M4-PLAYBACK-DRM-001`. Work is limited to `core-playback`, `parity-cli`, and `fixtures/m4/**`, plus the shared append-only acceptance ledger. M4 must first append the final M3 Reviewer evidence row to `docs/PARITY_ACCEPTANCE.md` in the same code-bearing M4 change (not a docs-only commit), then proceed with playback routes, Dynamic/DASH parsing, playback identity, DRM/KeyMaterial association and diagnostics per ROADMAP. Preserve PM-CATALOG-017 as an M6 gate and AUD-M0-002 as the pre-Release rights gate.

Failure counters remain unchanged: `root_attempt_count=84`, `strategy_switch_count=4`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=50`.
