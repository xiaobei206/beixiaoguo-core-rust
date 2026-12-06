# M0-SEED-BASELINE-001 — Independent AUDITOR Report

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Role: AUDITOR (read-only; no production or test files changed)
- Milestone / work item: M0 / `M0-SEED-BASELINE-001`
- Base SHA: `5089f6e569fdb4d3732474178408f5597fdb962b`
- Audited code SHA: `dab91c5b333481443a3abc4815652ef610ec1872`
- Main HEAD observed: `25a2664a5efd5e043c77e5bb919ee7946e482a3f`
- Main commits after code SHA: `10195103298256dafc78c05db99a2da7f0fbd873`, `25a2664a5efd5e043c77e5bb919ee7946e482a3f`. GitHub compare confirms the post-code changes are documentation-only (`docs/PARITY_ACCEPTANCE.md`, `docs/SEED_WRITE_CHECK.md`); the audited production-code SHA has not drifted.
- Source baseline: Go Core code/test checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`; matrix records Go main `023eb853e2c784ea23429d25418d7b3a0ae93537). The tree at the stated code/test checkpoint has 233 entries, consistent with the matrix inventory claim. The checkpoint-to-main comparison contains documentation changes only.
- Audit disposition: **M0 exit not yet supported; one P1 finding remains open.** No P0 was identified. This report does not authorize a Milestone advance or certify business parity.

## Exact-SHA CI evidence

GitHub Actions run [47655349891](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47655349891) is `completed/success` with `head_sha=dab91c5b333481443a3abc4815652ef610ec1872`. The only job, ID `146100404675`, completed successfully. Verified successful steps: Format, Clippy, Build, Test, and Dependency license and advisory checks. The earlier run `47655236028` failed on `bdcc5e1727110f5a93b8fc2979891b08a6a67136` because the virtual-only workspace had no Cargo targets; that failure is recorded in state and the buildable root-package anchor fixes it. These results prove the workspace/policy CI only, not business parity, live-upstream behavior, or physical-device acceptance.

## Controls reviewed

- The diff from base to audited code adds the Cargo root package/workspace anchor, lockfile entry, deny policy, baseline documentation, and a six-line library anchor. The library explicitly says that no business API is implemented at M0.
- Root `LICENSE` is a full MIT license; `Cargo.toml` declares `license = "MIT"`; `deny.toml` permits only MIT and currently the lockfile contains no third-party dependencies.
- Workspace Rust lint denies `unsafe_code`; Clippy denies `unwrap_used`, `expect_used`, `panic`, `todo`, and `unimplemented`; Release panic strategy is explicitly `unwind`. The root anchor itself uses `#![forbid(unsafe_code)]`.
- `docs/TECH_REFERENCE.md` records the lvguo-core snapshot SHA, GPL-3.0 observation, source blob identifiers and an explicit clean-room boundary. Its visible contents are high-level engineering constraints and independent acceptance criteria, not copied source or test vectors. I did not read lvguo-core source during this audit.
- No claim is made that any Go business behavior has migrated.

## Findings

### AUD-M0-001 — P1 — Go KEEP/API inventory does not prove complete exported-contract coverage

**Evidence**
- `docs/PARITY_MATRIX.md:47-49` groups playback, key material, and identity under broad descriptions. The matrix states that Go exports and critical state machines are its coverage target, but it lacks a mechanically checked export inventory that proves every exported contract is either mapped or explicitly classified.
- At the stated Go checkpoint, `playback.go:105-138` exposes `PlaybackKeyMaterial`, `NewPlaybackKeyMaterial`, `IsZero`, `Encoded`, and redacted formatting; `playback.go:266-308` exposes `PlaybackSelection.KeyMaterial`, `PlaybackDerivedKey.Hex`, `PlaybackDerivedKey.Version`, and `PlaybackSelection.DeriveContentKey`. Matrix row PM-PLAYBACK-024 captures stream association/redaction, but does not name the derived-key API or its behavior/error/security contract.
- Other root-package exported protocol methods (for example `V103DeviceProtocol.BuildRegistrationRequest/BuildHeartbeatRequest/ParseRegistrationResponse/BuildActivationRequest` in `v103_device.go`, and request-builder/response-parser methods in `catalog_v103.go`) also lack an explicit signature-by-signature inventory. Higher-level rows may cover some semantics, but no evidence currently establishes exhaustive coverage.

**Reproduction**
1. Read Go Core `playback.go` at commit `b4e4685d1f41246b2d418c68322853c4b88a3541`, especially lines 105-138 and 266-308.
2. Compare the exported key/derived-key contract with PM-PLAYBACK-024 in the matrix.
3. Compare exported root-package protocol methods in `v103_device.go` and `catalog_v103.go` with the matrix rows.
4. Observe that neither a complete exported-symbol inventory nor an explicit classification table is present.

**Impact**
A future crate could omit or change a public KEEP contract—particularly content-key derivation and its error/redaction behavior—without the matrix making the compatibility break visible. CI for the empty workspace cannot detect this.

**Required remediation**
Before M0 is frozen, add a source-backed inventory at the stated Go checkpoint for every exported root-package and mobile-binding API/type/method, including signature/source path, KEEP classification, target milestone, observable JSON/error/lifecycle/security contract, and the matrix row that owns it. Explicitly map the key-material and derived-key APIs above, with synthetic-only fixture requirements and no real key material or copied upstream vectors. Any proposed exclusion must be explicit and must not silently remove a KEEP item. Re-run independent audit on the updated matrix SHA.

### AUD-M0-002 — P2 — Go Core source-license status is not established in the captured source baseline

**Evidence**
- The Go Core repository root tree at `b4e4685d1f41246b2d418c68322853c4b88a3541` contains no root `LICENSE` file. This audit found no evidence in the captured baseline that grants permission to copy Go implementation code or tests.
- The audited Rust diff does not add Go implementation code or copied fixtures, and the Rust dependency set is empty; therefore this is a release-preparation risk, not an assertion that the audited diff infringes a license.
- `AGENTS.md` requires a separate source-rights review before public Release.

**Required handling**
Keep implementation and test-vector copying prohibited unless rights are established. Record the Go source-license/permission disposition in the Release rights audit; if any permission is still unresolved at Release time, do not publish and transition to `BLOCKED_ON_RIGHTS` as required by project policy.

## Finding summary

| Severity | Count | IDs |
|---|---:|---|
| P0 | 0 | — |
| P1 | 1 | AUD-M0-001 |
| P2 | 1 | AUD-M0-002 |
| Open | 2 | AUD-M0-001, AUD-M0-002 |

## Handoff

The next role is REVIEWER. Independently verify this report against the precise code SHA, report commit, source matrix, and exact-SHA CI evidence. Do not close AUD-M0-001 or advance M0 while the P1 gap remains. If confirmed, return the same failure group to DEVELOPER for a bounded documentation-only matrix/inventory repair, retaining KEEP and the current attempt counters. Keep the Go source-rights question as an explicit pre-Release gate.