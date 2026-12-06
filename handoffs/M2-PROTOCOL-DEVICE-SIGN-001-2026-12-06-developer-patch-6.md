# M2 Developer PATCH #6 — handoff / CI wait — 2026-12-06

## Role and scope
- Role: DEVELOPER only. Milestone M2; work item and failure group remain `M2-PROTOCOL-DEVICE-SIGN-001`.
- Live main/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate code SHA: `3678e8bc2322e83f23cc5efd84d3106a28fc05b8`.
- PR #2 remains open, draft, unmerged; base SHA remains `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Compare: 16 commits ahead / 0 behind. Exactly five changed paths, all inside the existing M2 allowlist:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`

## AUD-M2-010 patch
- Added a single-pass percent-decoder for URL paths. It decodes `%HH`, rejects malformed/incomplete escapes, leaves `+` unchanged as a path character, and rejects non-UTF-8 decoded paths from route matching.
- Route classification now uses the decoded path for fixed endpoint matching and person/danmaku numeric route-shape checks.
- `ParsedHttpUrl.path` remains the original escaped path. `same_target` continues comparing that raw escaped representation, so a signer cannot silently rewrite an escaped path to a literal spelling. The original URL is retained for the outgoing request.
- Added unit regressions for the reviewer reproduction (`v%31` vs `v1`), malformed escapes (`%ZZ`, incomplete `%1`), one-pass decoding, escaped numeric person/danmaku IDs and encoded slash rejection in a numeric ID.
- Appended four synthetic rows to `fixtures/m2/signing_vectors.json`; the existing `verify_m2` loop consumes that file and verifies both timestamp validity and route-family results. Fixture rows remain synthetic and contain no credentials or key material.
- Patch commits:
  - `258ea4482a17d01fc0bbb2a5dc7358f8de534acb` — route decoder and unit tests.
  - `3678e8bc2322e83f23cc5efd84d3106a28fc05b8` — M2 fixture vectors.
- No Go implementation or test was copied. No lvguo-core source was read. No KEEP row or allowlist was changed.

## Exact candidate CI
- Workflow: Rust Fast CI; run #47689845551.
- URL: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47689845551
- Event: `pull_request`.
- Run `head_sha`: `3678e8bc2322e83f23cc5efd84d3106a28fc05b8`, exactly the candidate SHA.
- Latest observed state: `in_progress`; required job `146209701781` is in progress. Format, Clippy, Build, Test and dependency checks have not yet reported completion.
- This handoff does not claim a CI pass or local test pass. Local Cargo commands were not executed in this connector-only round.
- Next DEVELOPER session must re-read the live refs and poll this exact run/job. If completed/success on the same SHA, update state and hand to an independent AUDITOR. If it fails, classify the actual failing step, preserve the counters and repair on the same candidate branch before requesting audit.

## State and gates
- Counters remain unchanged: `root_attempt_count=20`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`.
- Active `audit_sha=null`; `reviewed_sha=null`. Previous audit5/reviewer1 evidence is historical for candidate `859536daa0c48899ba9319ff8a72d5cfac17d3ba` and does not audit this new candidate.
- AUD-M2-010 is patched but remains pending independent audit.
- M2 remains unaccepted. Do not mark the M2 acceptance row PASS, merge PR #2, tag, or release.
- Global AUD-M0-002 remains an open mandatory pre-Release source-rights gate.

Next role: **DEVELOPER / CI_WAIT** (continue same role only until exact-head CI is complete; then hand off to independent AUDITOR).
