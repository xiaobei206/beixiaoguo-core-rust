# M2 candidate audit handoff — 2026-12-06

## Authoritative refs at handoff
- Repository: xiaobei206/beixiaoguo-core-rust
- Main/base HEAD: 261827bf45fe4e018c10a03d35f90d1c5f690f0e
- Developer branch: rotator/m2-go-compat-transport-20261206
- Immutable candidate SHA: 26f3526cd7f9287f59b61e2e17c8a784c485e307
- PR #2: https://github.com/xiaobei206/beixiaoguo-core-rust/pull/2 (open, draft, mergeable; base main at 261827...)
- PR head was re-read as 26f3526cd7f9287f59b61e2e17c8a784c485e307.
- Exact-head CI: Rust Fast CI run 47683246903, URL https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47683246903, event pull_request, status completed, conclusion success, head_sha exactly 26f3526cd7f9287f59b61e2e17c8a784c485e307.

## Exact-head CI evidence
All steps passed on the exact candidate SHA:
- release panic and unsafe policy
- Format
- Clippy
- Build
- Test
- Dependency license and advisory checks

Test evidence from job 146188903852:
- core-model: 17 passed, 0 failed
- core-protocol: 23 passed, 0 failed; includes device activation QueryEscape vector, V103 signing family route tests, bounded transport/redirect tests, and verifies_checked_in_m2_fixtures
- parity-cli unit: 1 passed; verifies_checked_in_m1_golden_fixtures
- CLI integration: 5 passed, explicitly including cli_verifies_default_m1_fixture_directory, cli_verifies_default_m2_fixture_directory, cli_verifies_an_explicit_m2_fixture_directory, and cli_verifies_an_explicit_fixture_directory
No local/on-device runtime or live external upstream service test is claimed.

## Candidate diff
Compare base 261827bf45fe4e018c10a03d35f90d1c5f690f0e...candidate 26f3526cd7f9287f59b61e2e17c8a784c485e307:
- 8 commits ahead, 0 behind
- Only three changed production paths:
  - crates/core-protocol/src/device.rs (+7/-3)
  - crates/core-protocol/src/signing.rs (+30/-1)
  - crates/core-protocol/src/transport.rs (+317/-91)
- Device protocol now uses Go QueryEscape semantics for spaces (+) and literal plus (%2B), with a regression test.
- Signing route maps POST /novel/commentapi/comment/list/{numeric-id}/v1/ to PlaybackV5 and rejects nonnumeric IDs/wrong method through tests.
- Transport hardening validates HTTP(S) requests and headers, establishes an overflow-checked absolute deadline, enforces concurrency/request/body budgets, rejects ambiguous Location and adapter-followed redirects, and permits only same-origin unsigned read-only bodyless redirects. It includes adversarial Fake Transport tests.

## Failure history — preserve counters
Existing remote root_attempt_count baseline was 10. Four candidate runs failed before this pass:
- 47682821802 / SHA 34cba13d632a2d279bec3121174ff4ec5b43e563 — Format
- 47682921429 / SHA faef64bd86ddb1db8ed600a95f1b857e87e1aaff — Format
- 47683044998 / SHA 673f6bb99517b5b33f9b0719506dfc7c02f13db2 — Clippy after Format passed
- 47683155478 / SHA 629aed849c0cd70ffe6646e2feb9a82051646501 — Format
Current ledger: root_attempt_count=14; strategy_switch_count=1; infra_failure_count=1; same_root_failure_streak=1 (failure-root sequence Format, Format, Clippy, Format); last_deep_replan_at_root_attempt_count=0. Do not clear or rewrite history.

## Required AUDITOR work
1. Independently read latest main, PR #2 metadata/diff and exact candidate commit (do not rely only on this summary).
2. Audit candidate 26f3526cd7f9287f59b61e2e17c8a784c485e307 against the Go Core compatibility baseline, all M2 KEEP rows, AGENTS.md and ROADMAP.md. Review redirect origin/path resolution, URL parser bounds/canonicalization, request slot/budget semantics, and signing family allowlist carefully. Review for privacy/secrets and MIT-only constraints; do not read lvguo-core.
3. Verify run 47683246903 head_sha equals the immutable candidate and all required steps above are green. Decide whether the M2 audit passes or request exact, minimal repairs; AUDITOR must not modify production code/tests.
4. Do not approve/review/merge as REVIEWER until the independent audit is recorded. Do not change docs/PARITY_ACCEPTANCE.md from PENDING as AUDITOR. On audit PASS, record an audit report and hand off to REVIEWER.
5. Global pre-Release rights gate AUD-M0-002 remains a blocker. There is no Release or DONE declaration.
