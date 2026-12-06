# M2 Developer PATCH #8 — exact CI success / handoff to AUDITOR — 2026-12-06

## Role and candidate
- Completed role: **DEVELOPER**. This handoff ends the Developer round; no self-audit is performed.
- Milestone: M2.
- Work item / failure group: `M2-PROTOCOL-DEVICE-SIGN-001`.
- Live main/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Exact candidate code SHA: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- PR #2: open, draft, unmerged; base SHA exactly matches current main; head SHA exactly matches candidate.
- Independent compare: 17 commits ahead / 0 behind. Exactly five changed paths; all remain within the M2 allowlist:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`

## AUD-M2-010 implementation to audit
- `crates/core-protocol/src/signing.rs` now decodes URL path percent-escapes once for Go-compatible endpoint matching.
- The decoder:
  - accepts valid `%HH` escapes;
  - rejects malformed/incomplete escapes and decoded non-UTF-8 paths from route matching;
  - leaves `+` as a literal path character (query-style plus-to-space decoding is not applied);
  - performs no recursive/double decoding.
- Fixed allowlisted route matching and numeric person/danmaku ID shape checks operate on the decoded path.
- The original escaped path is retained in `ParsedHttpUrl.path`; `same_target` continues comparing the escaped representation and the original request URL remains the outgoing URL. Thus route interpretation is Go-compatible without normalizing away the original escaped request target.
- Added unit coverage for:
  - reviewer reproduction: literal `v1` and escaped `v%31` route to the same Legacy family;
  - raw escaped target differs from a literal target (no silent target rewriting);
  - one-pass decode only (`%2531` does not recursively decode to `1`);
  - malformed `%ZZ` and truncated `%1` rejection;
  - percent-escaped numeric IDs in person and danmaku routes;
  - encoded slash is not accepted as a numeric ID.
- Appended four synthetic rows to `fixtures/m2/signing_vectors.json`; 23 total rows now exist. Existing `core-protocol::verify::verify_m2` reads this file and checks timestamp validity and route-family output. CI tests confirm the checked-in fixture verifier runs.
- Current source/fixture blob SHAs observed:
  - `crates/core-protocol/src/signing.rs`: `a9baa4fa664d4128b87ca48991e0b652e8aa0635`
  - `fixtures/m2/signing_vectors.json`: `4b279ea0d0715f4fd8b1217d5d35f9aecb3adcd2`

## Exact-head Rust Fast CI — PASS
- Run: [Rust Fast CI #47690038536](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47690038536)
- Event: `pull_request`.
- Run status/conclusion: `completed / success`.
- Run `head_sha`: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`, exactly equal to current candidate.
- Required job: `146210165617`, completed/success.
- Verified successful steps: release panic/unsafe policy, Format, Clippy, Build, Test, and Dependency license/advisory checks.
- Test log totals:
  - core-model: 17 passed
  - core-protocol: 35 passed
  - parity-cli unit: 1 passed
  - CLI integration: 5 passed
  - Total: 58 passed; 0 failed.
- CLI log confirms default M1 fixture verification, explicit fixture verification and default M2 fixture verification; core-protocol test `verify::tests::verifies_checked_in_m2_fixtures` also passed.
- cargo-deny reports advisories, bans, licenses and sources all OK.
- These are GitHub Actions automated tests against synthetic fixtures/Fake Transport. No live-upstream or physical-device verification is claimed.
- Local Cargo commands were not run by this connector-only execution; the exact-SHA GitHub Actions run above is the recorded build/test evidence.

## Failure ledger
- Predecessor exact CI run #47689845551 failed only at Format on predecessor SHA `3678e8bc2322e83f23cc5efd84d3106a28fc05b8`; logs identified one rustfmt line-wrap in the added malformed path test.
- Fixed by formatting-only commit `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`; the next exact-head run #47690038536 passed all required steps.
- Cumulative counters retained: `root_attempt_count=21`, `strategy_switch_count=1`, `infra_failure_count=1`. Successful repair ends the continuous failure streak at 0. `last_deep_replan_at_root_attempt_count=0`.
- No counter was reset or decremented. No lvguo-core source was read. No Go implementation/tests were copied. No KEEP row or allowlist changed.

## Audit and release gates
- `audit_sha=null`, `reviewed_sha=null` for candidate `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`. Prior audit5 and reviewer1 report refer to predecessor candidate `859536daa0c48899ba9319ff8a72d5cfac17d3ba`; they are not a fresh audit of this candidate.
- Next role: **AUDITOR / AUDIT**, against exact SHA `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- AUDITOR must independently fetch current main, candidate branch, PR #2, compare/diff, source and fixtures; inspect decoded-vs-escaped URL path separation, malformed percent-escape behavior, route boundary tests, all KEEP paths, scope compliance, and exact-head run/job/log above. AUDITOR must not modify production code or tests.
- M2 remains pending independent audit and Reviewer decision. Do not mark the M2 acceptance row PASS, merge PR #2, create a Tag or Release.
- Global `AUD-M0-002` remains an open mandatory pre-Release source-rights gate.
