# M2 Developer PATCH #7 — Format repair / exact CI retry — 2026-12-06

## Role, candidate and scope
- Role: DEVELOPER only. Milestone M2; work item/failure group remain `M2-PROTOCOL-DEVICE-SIGN-001`.
- Live main/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch / PR: `rotator/m2-go-compat-transport-20261206` / #2 (open, draft, unmerged).
- Latest candidate SHA: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`; PR base remains exact current main.
- Compare: 17 commits ahead / 0 behind; changed paths remain the five M2-allowed paths:
  `crates/core-protocol/src/device.rs`, `crates/core-protocol/src/signing.rs`,
  `crates/core-protocol/src/transport.rs`, `crates/core-protocol/src/verify.rs`,
  `fixtures/m2/signing_vectors.json`.

## CI failure and repair evidence
- Rust Fast CI run #47689845551 was completed/failure on predecessor SHA
  `3678e8bc2322e83f23cc5efd84d3106a28fc05b8`.
- Exact failing step: Format (`cargo fmt --all -- --check`). The workflow log identified one rustfmt-only line-wrap difference in the new malformed-path regression assertion in `crates/core-protocol/src/signing.rs`; no compile, Clippy, build, test or dependency step ran because Format failed first.
- Repair commit: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c` (`fix(m2): apply rustfmt to escaped path rejection test`). Only the rustfmt-prescribed assertion layout changed. The original route decoder, behavior, tests and fixtures are retained.
- Root failure accounting: this is engineering attempt 21 in the active M2 failure group; `same_root_failure_streak=1`. `strategy_switch_count` remains 1; no switch threshold is reached. `infra_failure_count` remains 1.
- A fresh exact-SHA workflow run for `83b6dedbcf8ebd39bccb372665bf907f6e560b3c` was not yet returned by the Actions runs API at handoff creation. Do not reuse the predecessor's failed run or its SHA.

## AUD-M2-010 patch content retained
- Single-pass URL path %HH decoding for endpoint matching; plus remains literal in paths.
- Invalid/incomplete path escapes rejected.
- Decoded path used for fixed-route and person/danmaku numeric route matching.
- Original escaped `ParsedHttpUrl.path` retained for signature-target equality and original outgoing URL.
- Unit tests cover literal vs escaped route, malformed/incomplete escape, single-pass decoding, encoded person/danmaku numeric path segments and encoded slash rejection in numeric ID.
- Four synthetic rows were added to `fixtures/m2/signing_vectors.json`; current fixture total is 23 and existing `verify_m2` consumes it.

## Gates / next action
- Active `audit_sha=null`, `reviewed_sha=null`. Prior audit5 only covered predecessor `859536daa0c48899ba9319ff8a72d5cfac17d3ba`; it does not audit this candidate.
- M2 is not accepted. No merge, Tag or Release. Keep AUD-M0-002 open as mandatory pre-Release source-rights gate.
- Next DEVELOPER action: re-read live refs; locate Rust Fast CI on exact head `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`; verify completed/success and all required steps. If a run is absent, continue investigating the trigger path without inventing a result. If it fails, inspect logs and repair the concrete issue. Only after exact-head CI passes hand to independent AUDITOR.
- No local Cargo checks are claimed for this connector-only round.

Next role: **DEVELOPER / CI_WAIT**.
