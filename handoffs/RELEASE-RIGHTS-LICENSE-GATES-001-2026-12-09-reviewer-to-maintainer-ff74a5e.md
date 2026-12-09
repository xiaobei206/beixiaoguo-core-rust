# REVIEWER → MAINTAINER Handoff — Release Authorization Pending

- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- PR #9: CLOSED / MERGED
- Candidate code SHA: `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`
- Base SHA before merge: `8e713ab94963be450059e11098081e382c3ea08a`
- Verified merge commit / current main SHA: `55bab208bd59d8aa43fa75720f27cc47313eebab`
- Reviewer decision: `APPROVE_FOR_MERGE_WITH_P2_FOLLOW_UP`
- Findings: P0=0, P1=0, P2=1 (RGL-037 remains OPEN)
- Reviewer report: `reviews/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-review-ff74a5e.md`

## Completed
- RGL-038, RGL-039 and RGL-040 remediation audited and accepted on exact candidate SHA.
- RGL-036 live PR status refreshed.
- RGL-031 through RGL-035 prior accepted controls retained.
- All required exact-head CI runs succeeded; expected publication guards were skipped.
- Both non-publishing bundles and their 20 payload hashes/nested archives were independently verified by the Auditor.
- PR #9 merged; `main` HEAD was re-read and equals the PR merge SHA.

## Required before any public publication
1. Resolve RGL-037 by configuring `main` branch protection: >=1 approving review, dismiss stale reviews, require latest-push approval, enforce administrators. Re-read the branch and protection endpoints to verify.
2. Select the specific source SHA and semantic tag; invoke `build-candidate` from `main` only after those inputs are authorized.
3. Create the exact-bundle `docs/RELEASE_LICENSE_DISPOSITION.json` as `OWNER_ACCEPTED_UNVERIFIED`, bound to source SHA, tag, build run, artifact ID/digest, bundle-manifest SHA-256 and all evidence-file SHA-256 values.
4. Create `docs/RELEASE_RIGHTS_APPROVAL.md` binding the exact source SHA/tag, authorizing owner, scope and substantive evidence. These per-release records must not claim independent legal/license clearance.
5. Verify the exact tag and guarded `publish-only` workflow, then compare the actual published asset set and every asset SHA-256 with the immutable bundle. Only after all final assets are verified may the state become DONE.

The four project-wide rights/license gates are CLOSED only as owner-accepted UNVERIFIED risk. RGL-001/RGL-002/RGL-004 and unresolved Cargo/Android evidence remain explicitly unverified. No tag, publish-only dispatch, public Release, SDK distribution or DONE is authorized by the merge.

No next Milestone branch is opened. The release-remediation branch is retired after merge; historical remote refs and undeleted refs are not gates. No background worker is running.
