# M2 DEVELOPER handoff to AUDITOR — 2026-12-06

## Authoritative refs

- Live `main` SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate code SHA / PR #2 head: `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- Candidate base: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`; base must remain live main.
- PR #2: open, draft=true, merged=false; head matches candidate.
- Compare from live main: 19 commits ahead / 0 behind; five paths, all within the authorized M2 allowlist:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`
- This Developer patch changed only `crates/core-protocol/src/signing.rs`.

## AUD-M2-011 implementation

The pinned Go Core compatibility baseline is `xiaobei206/beixiaoguo-core`, code/test checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`, file `v103_signer.go`, blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`.

Go `V103Signer.Sign` rejects an empty registered DeviceID, leading/trailing whitespace, a value longer than 128 bytes, or control characters before signing. At candidate SHA `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`, Rust `V103Signer::sign` now enforces the same precondition after URL validation and before route dispatch/backend invocation. It returns a redacted typed `SignatureInvalid` error with source `signer.device_id`.

The M1 `DeviceProfile` model remains capable of representing a valid anonymous pre-registration profile. No model semantics or route allowlists were changed.

## Regression coverage

Added to `crates/core-protocol/src/signing.rs`:
- `signer_rejects_valid_anonymous_profile_before_backend_invocation`: parses a valid anonymous profile, confirms model validation, rejects signing and proves zero backend calls.
- `signer_rejects_invalid_registered_device_ids_before_backend_invocation`: tests leading/trailing whitespace, newline, tab, 129-byte ASCII, and 129-byte multibyte DeviceID; proves zero backend calls.
- `signer_accepts_valid_registered_profile_and_invokes_backend`: verifies a registered synthetic identity pair is accepted and backend is called exactly once.

## Exact-head CI evidence

Rust Fast CI run [47691757865](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47691757865):
- Event: `pull_request`; status/conclusion: `completed / success`.
- `head_sha`: `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`, exactly equal to branch and PR #2 head.
- Job `146215639907`: completed/success.
- All required steps passed: release panic/unsafe policy, Format, Clippy, Build, Test, dependency advisories, bans, licenses and sources.
- Actual test output: core-model 17 passed; core-protocol 38 passed; parity-cli unit 1 passed; CLI integration 5 passed. Integration output includes default M1 and M2 fixture verification and explicit M1/M2 fixture-directory verification. Total: 61 passed, 0 failed.
- No live-upstream or physical-device acceptance is claimed.

## Failed attempt and counters

The immediately preceding candidate `5c2ebca6ca3a85949aae51bd7f8be1bfe37e58f0` had exact-head Rust Fast CI run `47691669631` completed/failure solely at Format: rustfmt reported formatting-only differences in three newly added test expressions. The formatting correction is in `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`; run `47691757865` verifies the corrected candidate. This was one engineering failure, not an infrastructure failure.

Cumulative counters after recording the failure: `root_attempt_count=22`, `strategy_switch_count=1`, `infra_failure_count=1`. The successful exact-head CI closes the consecutive failure streak to zero; the failed attempt remains recorded in state/history. No counters were cleared or strategy switch fabricated.

## AUDITOR instructions

Independently inspect the precise candidate SHA `9c3dece32bb0e1ff4367044a27662a4dc396f1fe` and its diff from `261827bf45fe4e018c10a03d35f90d1c5f690f0e`; verify the Go precondition and byte-length/whitespace/control-character behavior, preserve anonymous profile semantics, inspect the counting-backend tests and checked-in M1/M2 fixtures, and confirm CI run/job exact SHA and logs. Do not modify production code or tests.

M2 is **not yet accepted**. `audit_sha` remains null pending this independent audit. PR #2 remains draft/open/unmerged. Global `AUD-M0-002` remains an open mandatory pre-Release source-rights gate. Do not tag or release.

- Completed role: DEVELOPER.
- Next role: AUDITOR.
- Next mode: AUDIT.
