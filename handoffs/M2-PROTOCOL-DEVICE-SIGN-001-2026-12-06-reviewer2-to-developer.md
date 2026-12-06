# M2 REVIEWER handoff to DEVELOPER — 2026-12-06

## Authoritative review snapshot

- Live main SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate code SHA / PR #2 head: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- PR #2 remains open, draft, and unmerged; base equals live main.
- Exact candidate compare: 17 commits ahead / 0 behind; five changed paths, all within M2 allowed paths.
- AUDITOR audit6 report commit: `1a6a7fdd1357575b303dd67c10e9a34f618a8b9f`.
- Independent REVIEWER decision report commit: `3975fc6a10f7b5737c4beec9ed3bf0958dc251f9`.
- Exact-head Rust Fast CI run `47690038536`, head SHA `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`, job `146210165617`: completed/success; 58 passed / 0 failed.

## Reviewer decision

M2 is **not accepted**. `AUD-M2-010` is independently confirmed fixed, but a new P2 `AUD-M2-011` is open. Keep PR #2 open/draft/unmerged. Do not update M2 acceptance to PASS; do not tag or release.

## Required patch — AUD-M2-011

In `crates/core-protocol/src/signing.rs`, `V103Signer::sign` currently calls the injected `SignatureBackend::sign` without enforcing Go Core's registered-device-ID precondition. The M1 model intentionally permits a valid anonymous profile with both registration IDs empty, so an HTTPS allowlisted request with that profile reaches the backend. Pinned Go Core `v103_signer.go` rejects before signing when DeviceID is empty, has surrounding whitespace, exceeds 128 bytes, or contains control characters.

Patch only the authorized M2 implementation/test paths:
- Reject those invalid DeviceID cases before backend invocation, matching the pinned Go observable contract.
- Add a valid-anonymous-profile regression test with a counting backend that proves zero backend calls; retain/add a positive registered-profile test.
- Preserve anonymous-profile model semantics, route allowlists, query order/decoding, and the existing escaped-target fix.
- Run `parity-cli verify-m1`, `parity-cli verify-m2`, and exact-candidate Rust Fast CI.
- Commit a new candidate on the existing candidate branch and update PR #2. Hand off to independent AUDITOR; do not self-audit.

## Counters / boundaries

Preserve: `root_attempt_count=21`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`. This Reviewer finding did not represent a failed Developer attempt, so no counter is incremented. Keep `failure_group_id=M2-PROTOCOL-DEVICE-SIGN-001`.

No production code or tests were modified by REVIEWER. Global `AUD-M0-002` remains OPEN as a mandatory pre-Release rights gate. Do not read lvguo-core source.
