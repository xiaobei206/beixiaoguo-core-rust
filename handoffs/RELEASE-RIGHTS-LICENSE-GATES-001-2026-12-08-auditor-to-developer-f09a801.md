# Auditor-to-Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-08T19:29:35Z
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure_group_id: RELEASE-RIGHTS-LICENSE-GATES-001
- From role: independent AUDITOR
- Next role: DEVELOPER
- Candidate branch / PR: rotator/release-pipeline-gates-20261208 / #9 OPEN-DRAFT
- Base main SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Audited code SHA: f09a80131b9778493b4859e40b8c0a3bc7662e51
- Audit report: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-f09a801.md
- Audit report blob SHA: 26b7a1f3caca22c3d5b745a5803c4049c8bc252d
- Decision: RETURN_TO_DEVELOPER
- New exact-candidate findings: P0=0, P1=1, P2=2

## Remediation batch — keep same branch and PR

1. **RGL-011 P1** — Fix Windows ZIP path traversal in bindings/scripts/collect-gradle-license-inventory.py. Reject backslashes and all non-canonical/unsafe ZIP member names, validate the final emitted archive path, and add crafted archive regression cases for backslash/forward-slash traversal, absolute and drive-like names. Ensure unsafe members are not emitted and are recorded as unresolved/unsafe.
2. **RGL-012 P2** — Fix false-complete Cargo license scanning at MAX_LICENSE_SCAN_DEPTH in bindings/scripts/package-headers-docs.sh. Any eligible subtree pruned by the depth cap must mark collection_incomplete and identify the skipped path, even when the directory name is not "licenses"/"legal"/"notice". Add a root LICENSE plus deeper arbitrary-folder NOTICE fixture; keep all existing resource and path-safety bounds.
3. **RGL-013 P2** — Stabilize Gradle inventory review keys. Derive identity from stable component_type/coordinate/version/scope; preserve report path/line/hash separately as run-specific evidence. Add a regression showing report timing/footer changes alter the evidence hash but not the component review key; changes to coordinate/version/scope must still change identity.

Do these as one complete remediation batch; preserve prior tests and all KEEP entries. No test deletion, weakened assertions, mock success or scope reduction. Commit once to the existing branch and update PR #9. Verify the new exact SHA against current main base and run all applicable exact-head CI: Rust Fast, Mobile Bindings, Release Core SDK verification, Android AAR, iOS XCFramework, complete candidate assembly, and package/authorization tests. Capture all current jobs/steps and exact run/head SHAs.

## Retained prior findings and external gates

- RGL-005, RGL-006, RGL-007, RGL-008, RGL-009 and RGL-010 are technically remediated on SHA f09a80131b9778493b4859e40b8c0a3bc7662e51; RGL-012 is a distinct remaining depth-boundary gap in the broadened RGL-010 area.
- RGL-001 P1 upstream source-rights clearance remains OPEN.
- RGL-002 P1 per-file fixture provenance/authorship/redistribution audit remains OPEN.
- RGL-004 P2 resolved build-tool/vendor license and NOTICE/attribution review remains OPEN.
- All four rights/license gates remain OPEN. No legal or maintainer authorization is inferred.

The two downloaded PR/push bundles (artifacts 16201713296 and 16201039969) are evidence only, not publishable workflow_dispatch-from-main artifacts. No merge, tag, Release or DONE is authorized.

Historical counters remain root_attempt_count=215, strategy_switch_count=35, infra_failure_count=3, same_root_failure_streak=1. Do not reset or reclassify them. Local Rust/Cargo/Gradle/Xcode tools were not available to this Auditor; no local command is claimed.

After the single remediation batch is committed and exact CI passes, return to independent AUDITOR on the new SHA. Do not create a new branch, internal slice PR or audit branch. Old merged M6/M7/M8 refs remain retired; cleanup is deferred and is not a gate.
