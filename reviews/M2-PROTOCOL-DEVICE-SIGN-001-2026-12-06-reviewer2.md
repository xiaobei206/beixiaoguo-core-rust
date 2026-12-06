# M2-PROTOCOL-DEVICE-SIGN-001 — REVIEWER independent decision #2

- Role: **REVIEWER**; independent review of the exact candidate. No production code or tests were modified.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Live `main` HEAD: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Live `rotator-state` HEAD at review start: `67156b373d6b065b426557cace51373a21e3b9a7`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate / PR #2 head SHA: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- PR #2: open, draft, unmerged; base SHA equals live `main`; head SHA equals the reviewed candidate.
- Compare live main to candidate: 17 commits ahead / 0 behind; exactly five paths changed:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`
- All five paths are within the M2 authorized paths. No shared-write file, unrelated crate, workflow, dependency manifest/lockfile, license file or parity KEEP row changed.
- The AUDITOR report `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit6.md` is at report commit `1a6a7fdd1357575b303dd67c10e9a34f618a8b9f`; its target code SHA equals this reviewed candidate.

## Independent verification

- Re-read live `main`, `rotator-state`, the candidate branch, PR #2 metadata, exact compare, changed source files, M2 fixtures, audit6 report and audit6 handoff.
- Independently checked the current path decoder and routing repair: valid percent escapes are decoded once for route matching; malformed escapes are rejected; the original escaped path is retained for signature-target comparison. The allowlist remains explicit.
- Rechecked query decoding and timestamp shape rules, exact method matching, ShortRank duplicate-pair handling, HTTPS-only signing, transport request/redirect ceilings, same-origin read-only redirect checks, transactional profile replacement and the M2 fixture verifier.
- Independently fetched the pinned Go Core compatibility source at checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`; `v103_signer.go` blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac` confirms the V103 signer has a registered-device-ID precondition before invoking the signature-family implementation.
- No lvguo-core source was read. No live credentials, real device IDs, private signing keys or real DRM key material were observed in the M2 fixture inspected. No KEEP item was removed, skipped, downgraded or reclassified.

## Exact-head CI independently verified

Rust Fast CI run [47690038536](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47690038536):
- Event: `pull_request`; run status/conclusion: `completed / success`.
- Run head SHA: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`, exactly equal to PR #2 and candidate branch head.
- Required job `146210165617`: `completed / success`.
- Verified steps: release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks all succeeded. The M0-only seed-report step was skipped as expected.
- Job log test totals: core-model 17 passed; core-protocol 35 passed; parity-cli unit 1 passed; CLI integration 5 passed — 58 passed / 0 failed.
- Cargo-deny and checked-in M1/M2 fixture verification succeeded. This is CI evidence using synthetic fixtures and Fake Transport only; it is not live-upstream or physical-device verification.

## AUD-M2-011 — P2 — signer does not enforce the registered-device precondition — OPEN

**Affected Rust code**
- `crates/core-protocol/src/signing.rs:120-149`: `V103Signer::sign` validates cancellation, HTTPS URL, route family and timestamp query, then calls `self.backend.sign(input, cancel)`; it does not validate `input.profile.device_id` before invoking the backend.
- `crates/core-model/src/device.rs:196-238`: `DeviceProfile::validate` allows an anonymous profile when both `device_id` and `install_id` are empty (it rejects only a mismatched empty/non-empty pair at that point).
- The current signer test `signer_rejects_http_before_backend_invocation` only proves HTTP is rejected before the backend; it does not cover a valid HTTPS request using an otherwise valid anonymous profile.

**Pinned Go baseline**
- Go Core checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`.
- `v103_signer.go` blob: `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`.
- `V103Signer.Sign` rejects an empty device ID, surrounding whitespace, IDs longer than 128 bytes, and control characters before signature-family dispatch/backend work.

**Reproduction**
Use a valid anonymous `DeviceProfile` with both registration IDs empty, and a syntactically valid HTTPS allowlisted request, for example:
`GET https://api.example.invalid/reading/bookapi/search/cue/v1/?ts=1796292672&_rticket=1796292672345`.
The Rust model permits that anonymous profile. `V103Signer::sign` reaches the injected `SignatureBackend::sign` with the empty device ID because it has no registered-ID guard. The pinned Go signer returns an error before invoking its signing implementation for the same identity state. The observable precondition therefore diverges from the Go KEEP contract and allows downstream signing work to run without a registered device identity.

**Required repair**
- Before calling the backend, reject an empty device ID, a value with leading/trailing whitespace, a value longer than 128 bytes, or control characters, matching the pinned Go signer precondition.
- Add a focused test with a valid anonymous profile and counting backend proving the backend is not invoked; retain a positive registered-profile case.
- Do not broaden routes, alter timestamp/query compatibility, change the model's legitimate anonymous-profile representation, or modify unrelated paths.
- Run `parity-cli verify-m1` and `parity-cli verify-m2`, obtain Rust Fast CI on the exact repaired candidate SHA, and return to an independent AUDITOR.

## Findings and decision

- P0: 0.
- P1: 0.
- M2-scoped open P2: 1 (`AUD-M2-011`).
- `AUD-M2-010`: independently confirmed fixed on candidate `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- Global `AUD-M0-002`: remains OPEN as a mandatory pre-Release source-rights gate.

**RETURN_TO_DEVELOPER / PATCH.** M2 is not accepted. Keep PR #2 open/draft/unmerged. Do not merge, tag, release, or mark M2 acceptance PASS. This Reviewer finding supplements, and does not rewrite, the independent AUDITOR report; audit6 remains an accurate report of the scope it audited. The Developer must patch AUD-M2-011, then hand the exact new candidate to an independent AUDITOR.

## Counter and scope preservation

- `root_attempt_count=21`
- `strategy_switch_count=1`
- `infra_failure_count=1`
- `same_root_failure_streak=0`
- `last_deep_replan_at_root_attempt_count=0`
- No counter was reset or incremented by this review; no failed Developer attempt occurred in this round.
- No production code/tests were modified by REVIEWER.
- Next role: **DEVELOPER / PATCH**, same M2 work item and failure group.
