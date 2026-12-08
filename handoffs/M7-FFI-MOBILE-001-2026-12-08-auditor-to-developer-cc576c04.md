# M7-FFI-MOBILE-001 — Auditor to Developer remediation handoff

Timestamp: 2026-12-08T02:43:00Z  
Previous role: AUDITOR  
Next role: DEVELOPER  
Decision: REMEDIATION_REQUIRED  
Candidate branch: rotator/m7-ffi-mobile-bindings-20261207  
PR: #7 (OPEN DRAFT)  
Base SHA: 94bfada8ee78ce58521bb6b51f028b1546f7f006  
Audited code / PR head SHA: cc576c045a9f420fc5bf1b2e16a1f30a821a1a11  
Audit report: audits/M7-FFI-MOBILE-001-2026-12-08-audit-cc576c04.md

## Independent Auditor findings

P0=0, P1=2, P2=2. Reviewer handoff, merge and Release are not authorized.

### P1 — must fix before M7 audit can pass

1. AUD-M7-009 — RU-005 asset verification is incomplete. The manifest validator checks SHA-256 syntax but has no contract to compare declared digest with a host-computed digest/actual length; arbitrary non-empty architectures pass regardless of platform. Implement a bounded asset-verification interface with digest/length/target/ABI comparisons; add synthetic mismatch and valid-case tests; update verifier/docs.
2. AUD-M7-010 — raw C ABI Close is not a full call-drain boundary. A call that already obtained the client Arc and passed the dispatch closed check can still run non-Runtime work after Close returns. ProfileJSON can re-create profile state after Close clears it. Add client-level call admission and drain for every C ABI operation (apart from Close), then cancel/drain and clear profile; add deterministic raw C ABI call/Close concurrency tests.

### P2 — resolve in the same batch

3. AUD-M7-011 — guarded catches panics, but no current ffi.rs unit test deliberately panics through that boundary and verifies the returned error envelope/allocator behavior. Add a test without weakening production panic/unsafe policy.
4. AUD-M7-012 — CI archives/inspects Release AAR but runs connectedDebugAndroidTest. Add an emulator smoke that installs/loads the exact generated Release AAR (or equivalent release instrumentation) and exercises ABI version, create, ProfileJSON and close.

The full evidence, affected paths/lines, impact, reproduction and fix criteria are in the audit report. Re-fetch the report from rotator-state before using it.

## Batch constraints

- Complete all four findings in one consolidated remediation batch on the existing M7 branch and PR #7. Do not split them into separate candidate work items, commits, branches or PRs.
- Preserve all KEEP rows and the current M7 scope. Do not modify docs/PARITY_MATRIX.md. Keep AUD-M6-007 as the M8 follow-up; do not describe it as fixed.
- Preserve the retired M6 ref as CLEANUP_DEFERRED if deletion tooling is unavailable; it is not a gate and no cleanup is required before continuing.
- After the code batch, run the full available Rust Fast and Mobile Bindings CI on the exact new PR-head SHA, inspect every relevant job/step/log and artifact hash/head metadata, then return to the independent AUDITOR.
- Do not self-audit, self-approve, merge, tag or release. Reviewer handoff is only after a fresh independent audit has P0=0 and P1=0.
- Preserve counters: root_attempt_count=155; strategy_switch_count=20; infra_failure_count=1; same_root_failure_streak=1. These are code/acceptance findings, not infrastructure failures.
- PM-FIXTURE-029 global audit and AUD-M0-002 pre-public-Release source-rights/NOTICE/license gate remain open. No live-upstream, production playback, or physical-device claim is authorized by CI.
- Rotator is a per-call execution node; no background worker has been started.

