# M2 exact-candidate re-audit handoff — 2026-12-06

## Live evidence
- Live main/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate / PR #2 head: `3879864e5519ea9315f597d394e347f2d4318d88`; PR #2 remains open/draft, based on main, not merged.
- Independent compare: 10 commits ahead, 0 behind; only `device.rs`, `signing.rs`, `transport.rs`, `verify.rs`, and `fixtures/m2/signing_vectors.json` changed, all within the current M2 allowlist.
- Exact Rust Fast CI: [run 47684908062](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47684908062), `completed/success`, with `head_sha` exactly equal to the candidate. Required job `146194139137` passed release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks. Tests: core-model 17, core-protocol 25, parity-cli unit 1, CLI integration 5.
- These are automated, synthetic/Fake Transport checks; no live-upstream or physical-device verification is claimed.

## Audit report and outcome
- New independent report: `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-reaudit.md`.
- Report commit SHA: `2a049cac7d214be1eefccf328181e33ec291c358`.
- Prior findings `AUD-M2-001` (decoded query routing), `AUD-M2-002` (duplicate/malformed timestamps), and `AUD-M2-003` (bracketed IP validation) appear fixed in the exact candidate.
- The re-audit identifies new open findings:
  - `AUD-M2-004` P1: HTTP URLs can enter signing and signed requests are not blocked from cleartext transport.
  - `AUD-M2-005` P1: a slash inside a query can be mistaken for the path, producing a signer allowlist/target parsing mismatch.
  - `AUD-M2-006` P2: method names are uppercased although Go dispatch is exact-case.
  - `AUD-M2-007` P2: duplicate matching ShortRank `cell_id` pairs are accepted where Go requires exactly one match.
  - `AUD-M2-008` P2: caller-supplied request-body and redirect limits can exceed the Go Core hard ceilings.
- Global `AUD-M0-002` remains open as a mandatory pre-Release rights gate.
- M2 is not accepted. Do not merge PR #2 or release.

## Counter ledger and next role
- Preserve historical counters. This failed engineering acceptance attempt is recorded as `root_attempt_count=17`; `strategy_switch_count=1`; `infra_failure_count=1`; `same_root_failure_streak=1`; `last_deep_replan_at_root_attempt_count=0`. No counters were cleared or reduced.
- Next role: **REVIEWER / REVIEW**. Independently verify the live refs, this report commit, exact candidate diff, and exact-head CI. Since P1 findings remain open, return the same M2 work item to **DEVELOPER / PATCH** with the precise findings, without merge or acceptance.
- Next developer repair requirements: enforce HTTPS-only signed requests both at signer and transport boundaries; parse URL delimiters consistently before classifying route or comparing target; reject non-canonical method case; match Go exactly-one ShortRank pair semantics; enforce the request-body and redirect hard ceilings. Keep all KEEP rows, the MIT-only policy, and the M0–M8 sequence. Do not read `lvguo-core`.
