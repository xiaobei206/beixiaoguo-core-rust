# M2 independent AUDITOR handoff to REVIEWER — 2026-12-06

## Authoritative candidate snapshot

- Live main/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate SHA / PR #2 head: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- PR #2 is open, draft, and unmerged; base equals live main.
- Compare: 17 commits ahead / 0 behind; the five changed files are exactly the M2-authorized paths `device.rs`, `signing.rs`, `transport.rs`, `verify.rs`, and `fixtures/m2/signing_vectors.json`.
- Relative to predecessor candidate `859536daa0c48899ba9319ff8a72d5cfac17d3ba`, the current candidate is 3 commits ahead / 0 behind and changes only `signing.rs` and `fixtures/m2/signing_vectors.json`.

## Exact-head CI

- Rust Fast CI run [47690038536](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47690038536): `completed/success`, event `pull_request`.
- Run `head_sha` exactly equals `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- Required job `146210165617`: completed/success; release panic/unsafe policy, Format, Clippy, Build, Test and cargo-deny steps all succeeded.
- Test totals: core-model 17, core-protocol 35, parity-cli unit 1, CLI integration 5; 58 passed / 0 failed.
- Evidence is GitHub Actions with synthetic fixtures and Fake Transport; no live-upstream or physical-device claim.

## Audit outcome

- Independent report: `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit6.md`.
- `AUD-M2-010` is VERIFIED_FIXED on exact candidate SHA `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`: decoded path drives Go-compatible route and numeric-ID matching; malformed paths are rejected; decoding is single-pass; original escaped path remains the outgoing/signature target.
- M2-scoped P0=0, P1=0, open P2=0. Prior AUD-M2-001..009 fixes remain present and their earlier independent evidence is retained.
- Global `AUD-M0-002` remains OPEN as a mandatory pre-Release source-rights gate.
- No production code or test files were modified by this AUDITOR. No KEEP row or allowlist changed. No `lvguo-core` source was read.

## Counter ledger

Preserve unchanged: `root_attempt_count=21`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`. No failure counter was reset or incremented in this audit.

## Next role: REVIEWER / REVIEW

Independently re-read current main, rotator-state, candidate branch, PR #2, compare/diff, this audit report and exact-head run/job/log. Confirm the candidate SHA and the AUD-M2-010 fix; independently decide M2 acceptance and whether to merge PR #2. Do not treat AUDIT PASS as Reviewer approval. Do not change any KEEP or clear global AUD-M0-002. If accepted, update the M2 acceptance evidence and state, then create the next M3 DEVELOPER work item in ROADMAP order. No Tag or Release is authorized by this handoff.
