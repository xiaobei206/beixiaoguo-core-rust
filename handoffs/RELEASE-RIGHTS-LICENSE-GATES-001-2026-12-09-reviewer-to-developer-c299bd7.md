# REVIEWER → DEVELOPER Handoff — Release Rights/License Gate Remediation — c299bd7

- Recorded UTC: 2026-12-09T08:29:02.788Z
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Reviewed SHA: `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Existing branch / PR: `rotator/release-pipeline-gates-20261208` / #9
- PR status: OPEN / DRAFT / UNMERGED; sole open PR and sole active remediation branch
- Decision: **RETURN_TO_DEVELOPER — P0=0, P1=2, P2=3.**
- Reviewer report: `reviews/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-review-c299bd7.md`

## One remediation batch on the existing branch and PR

**RGL-038 — P1 — Cargo `NONE` bypass.**  
The SPDX parser accepts `NONE`, but `validate_cargo_inventory()` only marks blank and `NOASSERTION` unresolved. Treat Cargo `NONE` as unresolved for the independent release-approval path, and add synthetic tests with/without `license_files`. Keep SPDX schema support intact. Owner acceptance must remain clearly UNVERIFIED.

**RGL-039 — P1 — ZIP symlink LICENSE/NOTICE accepted as ordinary file.**  
In the Gradle ZIP scanner, inspect ZIP creator platform and Unix mode bits before reading candidate LICENSE/NOTICE entries. Reject symlinks and non-regular special entries without following them; mark the component incomplete/unresolved. Add separate synthetic LICENSE and NOTICE symlink tests proving target strings are not copied. Preserve normal regular-file behavior.

**RGL-040 — P2 — Gradle cache hash variant collisions.**  
The output path drops the enclosing Gradle cache hash directory and `archive_entries.setdefault()` silently discards differing bytes. `find_pom()` also takes the first matching POM. Preserve hash/repository identity or fail closed on differing duplicate entries; detect competing POMs. Add two-hash tests with different LICENSE/NOTICE contents.

## Retained P2s

- **RGL-036:** PR #9 body is stale (it still claims `775f705...`, 49 commits and 12 files). Refresh the leading live-status section after the new candidate SHA, CI and audit are available.
- **RGL-037:** live `main` branch response is `protected=false`, and detailed protection endpoint returns 403. Publish-only requires review count >=1, stale-review dismissal, last-push approval and enforce_admins. Do not weaken the validator; retain as a fail-closed external release prerequisite.

## Required constraints

1. Fix all three new findings in one batch on the existing branch/PR #9. No new branch, PR, internal slice or work item.
2. Preserve all resource bounds, existing assertions, test suites, KEEP records, parity contracts and fixture corpus. Do not suppress tests or soften validation.
3. RGL-031 through RGL-035 remain closed for their audited cases; RGL-038 is a newly exposed `NONE` edge case, not a reason to erase prior audit history.
4. Keep all four external rights/license gates CLOSED / OWNER-ACCEPTED UNVERIFIED. Retain RGL-001, RGL-002 and RGL-004 as explicitly unverified. Do not claim source-rights or third-party license clearance.
5. Keep Android inventory OPEN_PENDING_INDEPENDENT_REVIEW.
6. Run format, clippy, locked build/test, parity M1–M8, cargo-deny, ABI/header, SPDX, packaging, Gradle inventory, authorization and mobile platform CI as applicable. Verify the new exact head for every run/job/step and independently recheck the PR and branch-push candidate bundle manifests and artifact digests.
7. Update the PR live-status section to the new candidate SHA and CI evidence; preserve older SHA history as historical.
8. Commit the developer-to-auditor handoff and updated rotator-state checkpoint. Then hand the completed new candidate to an independent AUDITOR, not directly to REVIEWER.

No merge, tag, publish-only dispatch, public Release, asset distribution or DONE is authorized. Keep PR #9 DRAFT. Current failure counters remain 228 / 36 / 3 / 0; do not reset or reclassify them.
