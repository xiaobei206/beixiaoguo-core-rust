# REVIEWER → DEVELOPER Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded UTC: 2026-12-09T04:12:00Z
- Decision: REVIEWER_RETURNED_RGL_031_RGL_032_TO_DEVELOPER_SAME_BRANCH_PR
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9 OPEN / DRAFT / UNMERGED
- Base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Returned exact candidate SHA: 775f70598db88c1ca869bd033ac11e129fdd1a13
- Reviewer report: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-review-775f705.md

## One required remediation batch

DEVELOPER owns both items under the same RELEASE-RIGHTS-LICENSE-GATES-001 work item, existing branch and existing PR #9. Do not create another branch, slice PR, or separate work item.

1. RGL-031 (P2): Bound Gradle POM reads by an explicit file-size limit and validate size on the opened descriptor before hash/XML parse. Add O_NONBLOCK to no-follow opens, retain post-open regular-file validation and descriptor cleanup, fail closed as bounded NOASSERTION / POM_SCAN_INCOMPLETE, and add oversized/sparse POM plus regular-to-FIFO replacement tests.
2. RGL-032 (P2): Replace path-based Cargo license copy with root-anchored no-follow descriptor traversal; open leaf once, fstat the same descriptor, stream from that handle and enforce per-file/aggregate limits on bytes actually copied. Add deterministic symlink-to-external-sentinel and larger-file replacement tests proving external bytes are not copied and limits cannot be raced.

Preserve every existing KEEP, scan cap, static symlink regression, parent-POM behavior, RGL-026/027/028/029/030 protections and all existing tests. Do not weaken assertions or substitute mocks that do not exercise the relevant file-race boundary.

## Required return path

After the whole batch is complete, push one new candidate SHA on the existing branch/PR. Re-read the branch/PR and verify the exact SHA. Run and inspect exact-head Rust Fast CI, Release Core SDK PR + branch-push verification/platform/freeze jobs, and Mobile Bindings Android/iOS CI. Inspect every relevant job/step; if anything fails, collect all failure logs and remediate by root cause before handing off. Re-download and verify the new non-publishing bundle(s) and exact-source provenance. Then hand the exact new SHA to an independent AUDITOR for a fresh full review.

Keep PR #9 DRAFT/unmerged. All four external rights/license gates remain OPEN. No merge, legal approval/disposition, branch-protection change, tag, publication or DONE.

Preserved counters (do not reset): root_attempt_count=222, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0; failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001.

No background worker is running.
