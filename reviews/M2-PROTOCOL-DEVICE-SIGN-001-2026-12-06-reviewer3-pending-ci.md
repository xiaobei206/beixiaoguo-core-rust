# M2-PROTOCOL-DEVICE-SIGN-001 — REVIEWER independent decision #3

- Role: **REVIEWER**; independent review of the exact candidate and AUDITOR evidence. No production code or tests were modified by this Reviewer.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Reviewed base main SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch / PR #2 head: `rotator/m2-go-compat-transport-20261206` / `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- Merge result: PR #2 marked ready, successfully squash-merged; PR state closed/merged. Resulting main SHA: `09389e7eba680838db6587e457ea9b970df9bbb4`. Live main was re-read and matched this SHA; PR `merge_commit_sha` matched it.

## Scope and exact diff

- Live main-to-candidate compare before merge: 19 commits ahead / 0 behind; exactly five changed paths:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`
- All paths were within state-authorized M2 paths. No Cargo manifest/lockfile, dependency, workflow, license, unrelated crate or unauthorized path changed.
- Incremental compare from prior Reviewer-reviewed candidate `83b6dedbcf8ebd39bccb372665bf907f6e560b3c` to candidate `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`: two commits ahead / zero behind; only `crates/core-protocol/src/signing.rs` changed (+101 / -0). One commit adds the DeviceID functional guard and three counting-backend regressions; the follow-up commit changes rustfmt layout only.
- Previously reviewed M2 transport/device/routing/fixture files remained unchanged relative to that prior candidate. Current M2 patch preserves all KEEP items and the MIT-only project configuration.

## Independent verification of AUD-M2-011

Pinned Go Core code/test checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`.
At that checkpoint, `v103_signer.go` blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac` validates an absolute HTTPS URL, then requires a non-empty DeviceID equal to `strings.TrimSpace(DeviceID)`, no longer than 128 bytes, and without Unicode control runes before signing route dispatch/backend work. `hasControlChars` in `device.go` delegates to `unicode.IsControl`.

At candidate SHA `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`, Rust `V103Signer::sign` applies equivalent checks before route-family classification and `SignatureBackend::sign`:
- rejects empty DeviceID;
- rejects leading/trailing Unicode whitespace using `str::trim()`;
- rejects more than 128 UTF-8 bytes using `str::len()` (Go `len(string)` is also bytes);
- rejects Unicode control characters using `char::is_control`.

The guard remains signer-scoped; it does not invalidate the M1-valid anonymous pre-registration DeviceProfile model. Tests prove (1) a model-valid anonymous profile is rejected before any backend call, (2) leading/trailing whitespace, newline, tab, 129-byte ASCII and 129-byte multibyte IDs are rejected with zero backend calls, and (3) a valid registered synthetic profile is accepted and invokes the backend exactly once. Valid route and timestamp input is used by these tests.

## Independent AUDITOR and CI verification

- AUDITOR report: `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit7.md`, report commit `c1950d34a02fd28d64f12311f573557f9b5fbf78`, audited candidate `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- AUDITOR result: `AUDIT PASS`; `AUD-M2-011=VERIFIED_FIXED`; M2-scoped P0=0, P1=0, open P2=0. Global `AUD-M0-002` remains OPEN as a mandatory pre-Release source-rights gate.
- Candidate exact-head Rust Fast CI run `47691757865`: completed/success, run head SHA exactly equals candidate; job `146215639907` completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test and cargo-deny advisories/bans/licenses/sources succeeded. Test totals: core-model 17, core-protocol 38, parity-cli unit 1, CLI integration 5; 61 passed / 0 failed. Default and explicit M1/M2 fixture verification passed.
- Post-merge main Rust Fast CI run `47692830541`: event `push`, completed/success, run `head_sha=09389e7eba680838db6587e457ea9b970df9bbb4`, exactly matching live main at verification. Job `146219002353` completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all completed/success; actual test totals again 17 + 38 + 1 + 5 = 61 passed / 0 failed; cargo-deny advisories, bans, licenses and sources all OK.
- CI establishes automated synthetic/Fake Transport behavior only. No live-upstream or physical-device verification is claimed.

## Decision

**M2 TECHNICAL ACCEPTANCE: PASS.** All M2-scoped P0/P1/open P2 findings are closed; AUD-M2-011 is fixed; independent AUDITOR report is PASS; candidate and post-merge main SHA each have successful exact-head Rust Fast CI; the PR is merged. M2 is accepted in ROADMAP order.

The M2 acceptance row is appended to `docs/PARITY_ACCEPTANCE.md` with candidate SHA, merged SHA, exact CI runs, report evidence and limitations. That acceptance-row commit is documentation-only and paths-ignore excludes it from push CI. The available GitHub connector has contents write and Actions read operations but no workflow_dispatch trigger operation; therefore no CI is claimed on the documentation commit itself. The code/test tree being accepted is unchanged from the exact-main green SHA `09389e7eba680838db6587e457ea9b970df9bbb4`. The next substantive M3 code commit will trigger Rust Fast CI on its new main SHA.

Global `AUD-M0-002` remains OPEN and is a pre-Release-only gate. It does not block technical M3 development. No Tag or Release is authorized.

Counter ledger preserved: `root_attempt_count=22`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`. No counter reset or increment occurred in this review.

Next role: **DEVELOPER / BUILD**, milestone M3, work item `M3-PROTOCOL-API-PARITY-001`.