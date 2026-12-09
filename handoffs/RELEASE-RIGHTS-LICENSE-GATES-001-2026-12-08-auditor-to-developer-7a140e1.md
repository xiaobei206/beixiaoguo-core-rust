# Auditor-to-Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Handoff timestamp (UTC): 2026-12-09T00:21:35Z
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: RELEASE-RIGHTS-LICENSE-GATES-001
- Role transition: independent AUDITOR → DEVELOPER
- Decision: RETURN_TO_DEVELOPER_FOR_P1_REMEDIATION
- Audited candidate SHA: 7a140e176c15d15cd770862b0c43eea859711f0a
- Main/base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Branch / PR: rotator/release-pipeline-gates-20261208 / PR #9
- PR state: OPEN / DRAFT / unmerged
- Findings: P0=0, P1=1 (RGL-026), P2=1 (RGL-027)

## Live evidence

Exact candidate CI is green:
- Rust Fast CI PR run 48192161240, job 147922510367.
- Release Core SDK PR run 48192161376: verify 147922510481, Android 147923753859, iOS 147923753293, freeze 147925899962.
- Mobile Bindings CI PR run 48192161243: Android 147922673718, iOS 147922674040.
- Release Core SDK branch-push run 48192149912: verify 147922474738, Android 147923821908, iOS 147923821785, freeze 147925658363.
All applicable jobs/steps completed successfully on exact head 7a140e176c15d15cd770862b0c43eea859711f0a. Publish guards were skipped as expected for PR/push events.

Candidate artifact evidence independently verified:
- PR artifact 16232660587, run 48192161376, 36,570,034 bytes, SHA-256 sha256:939e60f0f2b9d956bf80b31a99f9aacf07044b4948a3fdaab88e4d6b280949fb.
- Branch-push artifact 16232397404, run 48192149912, 36,570,004 bytes, SHA-256 sha256:7f5de2653663be980270456cb52c365caf2c46bd76ff47f685acdd73223ce246.
Both have 21 entries, exactly 20 payloads plus SHA256SUMS.txt; manifest/payload path sets match and all payload hashes verify. Nested AAR, XCFramework, docs, Cargo license and Android component license ZIPs pass integrity checks. These artifacts remain non-publishing candidates; neither came from a successful workflow_dispatch build of main at the selected source SHA.

## Required remediation batch

1. RGL-026 (P1): expand safe_archive_member_path in bindings/scripts/collect-gradle-license-inventory.py to reject Windows trailing-space/dot aliases and any component that normalizes to empty, "." or "..". Revalidate the complete final outer ZIP member path under that policy, not POSIX semantics alone. Add synthetic candidate LICENSE/NOTICE members containing repeated ".. " components and trailing-dot variants; assert they are never emitted and are recorded as unsafe/unresolved. Preserve the prior backslash, literal traversal, absolute, drive, empty/dot, controls and benign-name tests.

2. RGL-027 (P2): in bindings/scripts/package-headers-docs.sh, keep symlink directories no-follow, but record arbitrary-named symlink directories as incomplete/unresolved instead of only flagging links whose own names are recognizable license directories. Add a root LICENSE + non-license-named symlink directory whose external target contains NOTICE; assert no external file is copied, the package is incomplete/NOT_FOUND, and the skipped symlink path is visible in unresolved diagnostics.

Preserve all resource limits and fail-closed behavior. Do not delete/relax tests, weaken assertions, change KEEPs, close rights gates, create approval/disposition files, merge, tag or publish. Commit one complete batch on the same branch/PR, then independently verify the new exact head, full current diff, all applicable exact-SHA jobs/steps, and a fresh candidate artifact. Only then hand the new SHA to independent AUDITOR.

## Retained non-code blockers

All four external gates remain OPEN: AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE, PM-FIXTURE-029_GLOBAL_AUDIT, resolved_build_tool_license_gate, and NOTICE_ATTRIBUTION_GATE. RGL-001 and RGL-002 remain external P1 findings; RGL-004 remains external P2. Current live GitHub settings report main protected=false and protection.enabled=false; configure and verify required main protection before any publication attempt, without weakening the publish validator. No approval or legal authorization is inferred.

Historical counters stay unchanged: root_attempt_count=221; strategy_switch_count=36; infra_failure_count=3; same_root_failure_streak=0. Retired branch cleanup is deferred and not a gate. Local Rust/Cargo/Gradle/Xcode commands are not claimed.
