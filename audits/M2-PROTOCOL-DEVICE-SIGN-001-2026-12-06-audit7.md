# M2-PROTOCOL-DEVICE-SIGN-001 — Independent AUDITOR report #7

- Role: **AUDITOR**; read-only review. No production code or test files were modified.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Live `main` HEAD and candidate base: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Live `rotator-state` HEAD at audit start: `539456818066c22840adfad8014df0a1a0a9e95b`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Exact candidate code SHA / PR #2 head: `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- PR #2: open, draft, unmerged; base is `main` at exact SHA `261827bf45fe4e018c10a03d35f90d1c5f690f0e`; head exactly matches candidate.
- Compare main to candidate: 19 commits ahead / 0 behind. Exactly five changed paths:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`
  All five remain inside the state-authorized M2 paths; no unauthorized crate, shared-write path, Cargo manifest, workflow, or license file changed.
- Relative to the previous audited candidate `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`, this candidate is two commits ahead / zero behind. The exact incremental diff changes only `crates/core-protocol/src/signing.rs` (+101 / -0): one functional fix commit `5c2ebca6ca3a85949aae51bd7f8be1bfe37e58f0` and one rustfmt-only commit `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.

## AUD-M2-011 — VERIFIED_FIXED

### Independent Go compatibility check

Pinned business baseline: `xiaobei206/beixiaoguo-core`, code/test checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`.

- `v103_signer.go`, blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`, was read at that exact checkpoint. `V103Signer.Sign` parses and validates the HTTPS URL, then rejects a DeviceID that is empty, differs from `strings.TrimSpace(DeviceID)`, exceeds 128 bytes, or contains a Unicode control rune before selecting a signing route or invoking a signing backend.
- The referenced Go helper `hasControlChars` is in `device.go`, blob `6526a709dd4b05ff8e6ef15bcbc8b2a45fef4c3c`; it delegates to `unicode.IsControl`.
- No `lvguo-core` source was accessed.

### Rust implementation review

At candidate SHA `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`, `V103Signer::sign` performs the corresponding checks after HTTPS URL validation and before route-family classification, timestamp validation, and `SignatureBackend::sign`:

- empty ID is rejected;
- leading/trailing Unicode whitespace is rejected through `str::trim()`, matching the Go `strings.TrimSpace` contract;
- `str::len()` counts UTF-8 bytes, matching Go `len(string)`; values over 128 bytes are rejected and exactly 128 bytes are not rejected by this condition;
- `char::is_control` rejects Unicode control characters, matching the Go `unicode.IsControl` helper;
- failure is returned as redacted typed `SignatureInvalid` with source `signer.device_id`; the backend is not invoked.

The precondition is intentionally limited to the signer. The M1 DeviceProfile model still represents a valid anonymous pre-registration profile with both registered identity fields absent; model validation was not tightened or changed.

### Regression review

The exact candidate contains:
- `signer_rejects_valid_anonymous_profile_before_backend_invocation`: parses a synthetic anonymous profile, verifies `profile.validate()` succeeds and both identity fields are empty, then proves signing rejects it with zero backend calls.
- `signer_rejects_invalid_registered_device_ids_before_backend_invocation`: covers leading whitespace, trailing whitespace, newline, tab, 129-byte ASCII and 129-byte multibyte input; all are rejected with zero backend calls.
- `signer_accepts_valid_registered_profile_and_invokes_backend`: uses a valid synthetic registered identity and proves exactly one backend call.
- The changed tests are formatted at the exact candidate SHA. The follow-up candidate commit only applies rustfmt changes to these expressions; it does not alter behavior.

The full M2 fixture `fixtures/m2/signing_vectors.json` was inspected at the candidate. Its routes, identifiers and timestamps use `example.invalid` and synthetic values; no live credential, token, device identity, private signing key, or DRM key material was observed. The fixture was unchanged from the previous audited candidate. Existing audit #6 evidence remains applicable to the unchanged device, transport, routing, verification and fixture behavior.

## Exact-head GitHub Actions evidence

Rust Fast CI run [47691757865](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47691757865):
- Event: `pull_request`; status/conclusion: `completed / success`.
- Run `head_sha`: `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`, exactly equal to live candidate branch and PR #2 head.
- Required job `146215639907`: completed/success.
- Verified steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency advisories, bans, licenses and sources all completed/success.
- Actual test log: core-model 17 passed; core-protocol 38 passed; parity-cli unit 1 passed; CLI integration 5 passed. Total: **61 passed, 0 failed**.
- CLI integration output confirms default M1/M2 fixture-directory verification and explicit M1/M2 fixture-directory verification. Cargo-deny output: advisories, bans, licenses and sources all OK.
- This proves the automated checks and synthetic/Fake Transport tests only. It is not live-upstream or physical-device verification.

The immediately preceding functional candidate `5c2ebca6ca3a85949aae51bd7f8be1bfe37e58f0` had Rust Fast CI run `47691669631` fail at Format due only to rustfmt differences in the three new test expressions. The rustfmt-only follow-up is candidate `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`; its exact-head run above completed successfully. The state-preserved counters remain `root_attempt_count=22`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`. This audit adds no failure and resets no historical counter.

## Scope and findings

- Rechecked the candidate/base refs, PR metadata, the complete main-to-candidate changed-path list, the incremental diff from the prior audited SHA, the precise signer implementation and tests, pinned Go behavior, the checked-in M2 fixture, and exact-head workflow/job/log evidence.
- No unauthorized path, dependency, license, workflow, or KEEP change was found.
- No M2-scoped P0, P1, or open P2 finding remains.
- `AUD-M2-011`: **VERIFIED_FIXED** on exact candidate SHA `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- Global `AUD-M0-002`: **OPEN_RELEASE_GATE** (P2). Source-rights/re-licensing review remains mandatory before any public Release.

**AUDIT PASS — PENDING INDEPENDENT REVIEWER.** This report is not Reviewer approval, M2 acceptance, PR merge authorization, Tag or Release authorization. Keep PR #2 open/draft/unmerged pending the separate REVIEWER's independent disposition.
