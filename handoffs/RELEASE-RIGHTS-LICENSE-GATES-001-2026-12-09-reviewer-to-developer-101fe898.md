# Reviewer-to-Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-09T03:08:04.403Z
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure_group_id: `RELEASE-RIGHTS-LICENSE-GATES-001`
- From role: independent REVIEWER
- Next role: DEVELOPER
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9 — OPEN / DRAFT / UNMERGED
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Reviewed candidate SHA: `101fe89845d910382e44676607468da5964fe60e`
- Review disposition: **RETURN_TO_DEVELOPER — one RGL-030 remediation batch**
- Reviewer report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-review-101fe898.md`

## Required remediation

RGL-030 (P2): Gradle cache coordinate-ancestor symlinks bypass the collector's no-follow checks.

Current relevant candidate locations:

- `bindings/scripts/collect-gradle-license-inventory.py:123-134` — coordinate path construction and POM lookup.
- `bindings/scripts/collect-gradle-license-inventory.py:180-200` — POM parse after lookup.
- `bindings/scripts/collect-gradle-license-inventory.py:377-389` — only checks the final version directory for symlink.
- `bindings/scripts/collect-gradle-license-inventory.py:455-460` — archive/license scan entry.
- `bindings/scripts/test-gradle-license-inventory.py:628-672` — tests only links beneath the final version directory.

Required outcome:

1. Establish a trusted Gradle cache root; no-follow/lstat each coordinate component (group, artifact, version) and verify containment before POM or archive traversal.
2. Use the same safe resolution path in both POM and archive/license collection, including inherited/parent POM traversal.
3. Add synthetic group-ancestor and artifact-ancestor symlink cases with external POM/JAR/AAR/ZIP fixtures carrying distinct LICENSE/NOTICE content. Verify no external file is read or copied.
4. Record bounded omission diagnostics and explicit incomplete/NOASSERTION license evidence; preserve current budgets and all existing tests.
5. Keep RGL-026/027/028/029 regression controls intact; do not change KEEP, weaken assertions, remove tests, or use mock success.

## Execution constraints

- Continue on the existing `rotator/release-pipeline-gates-20261208` and PR #9. Do not create a replacement branch, slice branch or second PR.
- Complete the full remediation batch before pushing one new candidate SHA.
- Re-run all applicable exact-head CI and inspect every failed job/step/log if any fail.
- Then hand the exact new SHA to an independent AUDITOR. Do not self-audit or mark the findings closed.
- PR #9 remains DRAFT. Keep the four external rights/license gates OPEN; do not merge, tag, publish, add approval/disposition documents, or mark DONE.
- Preserve counters: `root_attempt_count=222`, `strategy_switch_count=36`, `infra_failure_count=3`, `same_root_failure_streak=0`. No failure-counter increment is justified by this Reviewer finding.
- Retired M6/M7/M8 branch refs are cleanup-deferred only; deletion is not a gate.
- `background_worker=NONE`; Rotator remains a per-call execution node.

