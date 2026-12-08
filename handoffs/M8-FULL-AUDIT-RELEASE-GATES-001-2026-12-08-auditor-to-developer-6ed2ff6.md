# M8 Independent Auditor → Developer Handoff

- Work item: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Decision: **RETURN_TO_DEVELOPER — P1 blocker; one remediation batch required**
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Existing branch/PR: `rotator/m8-full-audit-release-gates-20261208` / PR #8 (OPEN, not merged)
- Base SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Audited code SHA: `6ed2ff6c4b167315e3d8128f9245118a62d727c8`
- Independent audit report: `audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-audit-6ed2ff6.md`
- Audit report blob SHA: `57a356831cf636f9b086f10290be269c1e22f78c`
- Findings: P0=0, P1=1, P2=2
- Audit report was committed to `rotator-state`; this handoff is not a merge, release, or Reviewer decision.

## Required remediation batch

1. **P1 AUD-M8-001 — fail-open URL scan**  
   Fix `crates/parity-cli/src/main.rs:916-950`. The reserved-host scanner misses uppercase schemes, JSON-escaped slashes and wrapper-prefixed URL tokens because it recognizes only literal lowercase `http://` / `https://` token prefixes and treats unrecognized tokens as safe. Add negative regression tests for all three representations plus reserved-host positive tests. Ensure malformed HTTP(S)-like tokens fail closed.

2. **P2 AUD-M8-002 — manifest/base provenance mismatch**  
   Correct `fixtures/m8/PROVENANCE.md:3-4` and the manifest/source map to distinguish 116 files inherited from `5bf7a6325001b95307760f2cfc32022947fa1570` from the four M8-created supplement documents `m1/PROVENANCE.md`, `m2/PROVENANCE.md`, `m3/PROVENANCE.md`, and `m7/PROVENANCE.md`. Do not claim the new files existed in the base commit.

3. **P2 AUD-M8-003 — helper-only semicolon case**  
   Clarify `fixtures/m8/guest_cookie_cases.json:30-32` and the test in `crates/core-runtime/src/lib.rs:1774-1840`. The case currently checks `valid_guest_cookie_value("bad;value")` directly but not the merge path, which splits raw `Set-Cookie` values at the first semicolon. Label it as a parsed-value helper test, or add a separate raw-header test with expected behavior aligned to the pinned Go parser; do not alter production semantics simply to force an impossible parsed value.

Keep the fix on this existing M8 branch and PR; do not create a slice branch or another PR. Do not delete retained M6/M7 refs as a gate. Do not weaken existing tests/KEEPs, modify unrelated production behavior, or reset historical counters.

## Revalidation after the batch

- Update the acceptance ledger and provenance/verifier evidence for the exact new candidate SHA.
- Run/re-read Rust Fast CI and both Android/iOS Mobile Bindings jobs on that exact SHA. Confirm all jobs/steps, emulator and simulator smoke and artifact uploads.
- Then request an independent AUDITOR re-review of the exact new code SHA and its complete diff. Do not route directly to REVIEWER while P1 remains.
- Retain `PM-FIXTURE-029_GLOBAL_AUDIT` and `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` as open; source-rights authorization must not be inferred.
- Keep `AUD-M6-007` and `AUD-M7-018` pending Reviewer disposition despite the technical remediation evidence recorded in the audit.
- Preserve counters: `root_attempt_count=201`, `strategy_switch_count=33`, `infra_failure_count=1`, `same_root_failure_streak=0`. No new infrastructure failure was observed.
- `release_authorized=false`, `tag_authorized=false`, `done_authorized=false`.

Audit report controls severity and acceptance criteria. Read it in full before implementing the batch.
