# M2 independent REVIEWER return — 2026-12-06

## Live refs and verification
- Repository: `xiaobei206/beixiaoguo-core-rust`.
- Live `main` HEAD/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Live `rotator-state` HEAD before this reviewer write: `a41a9ad8b9c10ced71b5a0e32d2c7ec0874a23a5`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`; branch head and PR #2 head both equal `3879864e5519ea9315f597d394e347f2d4318d88`.
- PR #2 remains open/draft, base `main` at `261827bf45fe4e018c10a03d35f90d1c5f690f0e`, not merged.
- Independent compare `261827bf45fe4e018c10a03d35f90d1c5f690f0e...3879864e5519ea9315f597d394e347f2d4318d88`: 10 commits ahead / 0 behind. Changed paths are exactly `crates/core-protocol/src/device.rs`, `signing.rs`, `transport.rs`, `verify.rs`, and `fixtures/m2/signing_vectors.json`; all are within the recorded M2 allowlist.
- Re-read the AUDITOR report commit `2a049cac7d214be1eefccf328181e33ec291c358`, message `audit(m2): re-audit repaired signing and transport candidate`; it modifies only `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-reaudit.md`.
- Re-fetched Rust Fast CI run `47684908062`: completed/success, event `pull_request`, run head SHA exactly `3879864e5519ea9315f597d394e347f2d4318d88`. Required job `146194139137` completed/success; release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks all succeeded. Reported tests: core-model 17, core-protocol 25, parity-cli unit 1, CLI integration 5. This is synthetic/Fake Transport CI, not live-upstream or physical-device verification.
- Independently inspected candidate source and pinned Go Core baseline `b4e4685d1f41246b2d418c68322853c4b88a3541`, including signer blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`, Go client blob `b51d8d45e330ea93a3b271eaac2b10c31b3d5862`, and Go transport blob `d30489deaee151c7b0e92b8e5da9b09cfb7383e2`. No `lvguo-core` source was read.

## Independent reviewer disposition
**RETURN TO DEVELOPER / PATCH. M2 is not accepted. Do not merge PR #2. No public Release is authorized.**

The AUDITOR's report is supported by the current source checks:
1. `AUD-M2-004` P1 — `V103Signer::sign` does not enforce absolute HTTPS/no-userinfo/no-fragment/no-opaque preconditions, while Go's signer checks those conditions. `parse_absolute_url` accepts both HTTP and HTTPS, and `HttpClient::execute` does not reject `request.signed && scheme != https`. Add guards at both signing and transport boundaries, with tests proving the backend/transport is not invoked for signed HTTP.
2. `AUD-M2-005` P1 — `split_url_path_query` and `same_target` search for the first slash across the whole post-scheme remainder rather than ending authority at slash or question mark. The query-slash reproduction can cause route classification/target comparison to disagree with the actual parsed request path. Share strict URL-boundary parsing and reject the reproduction before signing/transport; do not broaden the allowlist.
3. `AUD-M2-006` P2 — `classify_signing_family` uppercases the method; the pinned Go signer dispatches on exact `GET`/`POST` method constants. Reject lower-/mixed-case methods before route selection and add negative tests.
4. `AUD-M2-007` P2 — Rust `query_has_pair` returns true for any matching pair, while Go `v103RawQueryHasPair` returns true only when exactly one decoded match exists. Match Go semantics and add duplicate-`cell_id` negative fixture/test.
5. `AUD-M2-008` P2 — `HttpClient::new` checks that `max_request_body_bytes` is nonzero but does not cap it at Go's 8 MiB configurable maximum; it also accepts `max_redirects > 10`. Enforce hard ceilings and test 8 MiB / 8 MiB+1 and 10 / 11 boundaries while preserving smaller custom limits.

The prior query-decoding/timestamp/IPv6 fixes (`AUD-M2-001/002/003`) remain plausible and are not being re-opened by this decision. Keep all KEEP rows, MIT-only licensing, fixture privacy, allowed paths, and M0–M8 ordering. Global `AUD-M0-002` stays open as a mandatory pre-Release source-rights gate.

## Counter ledger and next work
- Preserve counters unchanged in this reviewer round: `root_attempt_count=17`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=1`, `last_deep_replan_at_root_attempt_count=0`. This is an ordinary repairable engineering defect, not an authentication/permission failure; automatic recovery continues. If the same root cause reaches a three-failure streak, perform a substantive strategy switch per `docs/ROTATOR_AUTOMATION_POLICY.md`; cumulative counters must never be cleared.
- Next role: **DEVELOPER / PATCH**, same work item and failure group `M2-PROTOCOL-DEVICE-SIGN-001`.
- Implement only the targeted fixes and regression coverage above; run local fmt/clippy/build/tests and `parity-cli verify-m1` plus `parity-cli verify-m2`; commit candidate; confirm exact-head Rust Fast CI completed/success; then write a fresh handoff to **AUDITOR**. Do not self-audit, merge, mark M2 accepted, or close `AUD-M0-002`.
