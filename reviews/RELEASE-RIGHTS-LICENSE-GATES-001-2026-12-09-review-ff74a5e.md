# Independent REVIEWER Decision — Release Rights/License Gate Remediation — ff74a5e

- Recorded: 2026-12-09 (after the live merge verification)
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: independent REVIEWER
- Candidate branch / PR: `rotator/release-pipeline-gates-20261208` / PR #9
- Base SHA before merge: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact reviewed code SHA: `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`
- Auditor report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-ff74a5e.md`
- Auditor report blob SHA: `47b712a1b5ea195706132a2dd0c79cf71407e4f1`
- Decision: **APPROVE_FOR_MERGE_WITH_P2_FOLLOW_UP** — P0=0, P1=0, P2=1.
- Merge: PR #9 merged successfully; merge commit SHA `55bab208bd59d8aa43fa75720f27cc47313eebab`; immediately re-read `main` and confirmed its HEAD equals that merge SHA.

## 1. Independent live refresh and merge verification

Immediately before the Reviewer transition:
- `main` HEAD was `8e713ab94963be450059e11098081e382c3ea08a`.
- PR #9 was OPEN / DRAFT / UNMERGED, mergeable, base `main@8e713ab94963be450059e11098081e382c3ea08a`, head `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`, 15 paths (+6,900/-48), 67 commits ahead and 0 behind.
- `rotator-state` HEAD before this Reviewer checkpoint was `b12443d67d77251012a3b3efe4a654bb52a4df57`.
- The release-remediation branch was the only active post-M8 work branch. M6/M7/M8 refs correspond to already merged PRs and were classified as historical retired refs.

PR #9 was marked ready for review and merged using the exact expected head SHA `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`. GitHub returned merged=true and merge SHA `55bab208bd59d8aa43fa75720f27cc47313eebab`. Post-merge reads confirmed:
- PR #9: CLOSED / MERGED, merged_at `2026-12-09T09:11:52Z`, merge_commit_sha `55bab208bd59d8aa43fa75720f27cc47313eebab`.
- `main` HEAD: `55bab208bd59d8aa43fa75720f27cc47313eebab`, exactly equal to the PR merge SHA.
- Candidate head remains `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`.
- No other open PR was observed at the pre-merge enumeration; the release remediation PR is complete.
- The M6/M7/M8 and release-remediation refs remain in the remote list. They are historical/retired; deletion is cleanup only and no deletion was attempted or required.

## 2. Scope and exact candidate delta

The full 15-path PR diff was retrieved and reviewed. The preceding Reviewer decision on `c299bd7f91aedbfe5b50f992cb1ba84b638a0037` was a RETURN_TO_DEVELOPER with RGL-038 and RGL-039 P1 findings plus RGL-040 P2. Comparing the exact old and new candidates shows `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3` is exactly one commit ahead, zero behind, with only these four changed paths:
- `bindings/scripts/collect-gradle-license-inventory.py` (+84/-22)
- `bindings/scripts/test-gradle-license-inventory.py` (+75/-1)
- `bindings/scripts/test-release-authorization.py` (+56)
- `bindings/scripts/validate-release-authorization.py` (+2/-2)

No production Rust crate, Go baseline, fixture corpus, KEEP, `docs/PARITY_MATRIX.md` or `docs/PARITY_ACCEPTANCE.md` path changed. The exact branch changes preserve the established M0–M8 technical acceptance baseline, prior RGL-031 through RGL-035 controls and existing limits. The complete Auditor report re-reviewed all paths, retained controls and the precise delta.

## 3. Findings and decision

### Closed findings

- **RGL-038 — CLOSED / FIX VERIFIED (former P1):** Cargo `NONE` now joins blank and `NOASSERTION` in unresolved license declarations. Independent APPROVED disposition rejects it even when a copied LICENSE path exists. Synthetic tests cover with/without copied path, rejection of independent approval, and retention of the owner-accepted `UNVERIFIED` behavior.
- **RGL-039 — CLOSED / FIX VERIFIED (former P1):** Unix ZIP symlink and other non-regular LICENSE/NOTICE entries are rejected before member bytes are read; scan incompleteness and omissions force unresolved/independent disposition. Separate LICENSE and NOTICE regressions ensure link-target bytes are not copied. Existing scan bounds remain.
- **RGL-040 — CLOSED / FIX VERIFIED (former P2):** Multiple competing expected/fallback POM candidates fail closed with `POM_SCAN_INCOMPLETE`; different license/NOTICE bytes colliding across Gradle cache hash variants are explicitly unresolved and marked `_WITH_CACHE_COLLISION`. Synthetic regressions cover ambiguity and collision.
- **RGL-036 — CLOSED:** the PR leading live-status section was stale before this remediation; the Auditor verified it had been refreshed for the exact live candidate. After merge, the PR body was updated again with the final Reviewer disposition and merge SHA.
- **RGL-031 through RGL-035 — remain CLOSED** on the previously audited controls. The current delta does not weaken or alter them.

### Retained P2 follow-up

- **RGL-037 — OPEN / P2 / external publication prerequisite.** The live branches API reports `main.protected=false` and protection disabled. The detailed protection endpoint returns HTTP 403 to the integration, so the full settings could not be read. The candidate validator requires at least one approving review, stale-review dismissal, approval of the latest reviewable push and administrator enforcement. The publish-only workflow re-fetches this protection configuration and exact-main approval/disposition snapshot; it remains fail-closed.
- This P2 does **not** require returning an otherwise technically audited remediation candidate or withholding its merge. The issue concerns the later act of publication, not the correctness of the merged fail-closed remediation. Accept it as an owner/maintainer follow-up due before any tag or publish-only dispatch. Do not describe it as fixed or closed.

## 4. Exact-head CI and immutable bundle evidence

I independently re-read the Auditor's exact-head run/job/step evidence and verified the direct workflow-run records. All four runs' `head_sha` values equal `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`:
- Rust Fast CI / pull_request: run `48262470650`, job `148159534356` — completed/success; release panic/unsafe policy, Format, Clippy, Build, Test, M8 fixture/package verifier and dependency license/advisory steps passed.
- Mobile Bindings CI / pull_request: run `48262470741`; Android job `148159535103` and iOS job `148159535614` — completed/success; Android AAR plus emulator/minified Release-AAR smoke, iOS 15 XCFramework plus simulator ABI/client-lifecycle smoke passed.
- Release Core SDK / pull_request: run `48262470701`, attempt 2; verify `148166301332`, Android retry `148166300713`, iOS `148166303409`, freeze `148168057436` — completed/success. Format, Clippy, locked build/test, M1–M8 verifiers, cargo-deny, C header/ABI, SPDX, package generator, Gradle inventory, fail-closed authorization tests, docs/SBOM and bundle freeze passed.
- Release Core SDK / push: run `48262459714`; verify `148159494808`, Android `148160998220`, iOS `148160998036`, freeze `148163303352` — completed/success.

Expected publish-only guards were skipped for pull-request and non-tag branch-push events. The first PR Android attempt (`148161095719`) failed on a Maven Central HTTP 429 while fetching `jsr305-3.0.2.pom`; a job-only retry on the unchanged exact candidate succeeded as `148166300713`. This is the recorded infrastructure event (`infra_failure_count=4`), not a source/test failure. No required failed step remains.

The Auditor independently downloaded and verified both non-publishing candidate bundles:
- PR run `48262470701`, artifact `16265021076`, 36,569,850 bytes, outer SHA-256 `37167301124431a9ee21249fc0e69fa8e155d82d0fe6c7d7984a0dbd5481b563`.
- Branch push run `48262459714`, artifact `16263996303`, 36,569,824 bytes, outer SHA-256 `6e79a70d7e2ea430ee7ea26f5ef501ac5c75cb14b052818764ff29aa9843e374`.

For both: outer archive integrity, unique entry set, exactly 20 manifest payload paths, all 20 payload hashes and nested AAR/XCFramework/SDK docs/Cargo notices/Android license evidence archives passed. Provenance binds the exact source SHA and corresponding build run. These are non-publishing bundles, not public assets or a release authorization.

## 5. Rights/license disposition and publication boundary

The four broad internal gates remain `CLOSED / OWNER-ACCEPTED UNVERIFIED`:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

This is the maintainer's explicit risk disposition, not an independent legal, source-similarity, fixture-origin, third-party-license or NOTICE review. RGL-001/RGL-002/RGL-004 remain unverified. Cargo evidence has 44 package rows and 40 unresolved diagnostics. Android evidence has 168 resolved coordinates, 182 inventory rows, 73 copied texts, 15 NOASSERTION rows, 112 modules without copied text and 128 unresolved items; it remains `OPEN_PENDING_INDEPENDENT_REVIEW`. The collector does not self-approve the results.

The exact per-release files `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json` are absent from `main`. Their absence is appropriate until a specific source SHA, release tag, build run, immutable artifact and evidence digest are selected and authorized. No tag, publish-only dispatch, public Release, SDK distribution or DONE status is approved by this Reviewer decision or by this merge.

## 6. Verification limits

The Rotator node did not have local Rust/Cargo/Rustfmt/Gradle/Xcode toolchains. No local build/test/Clippy or physical-device validation is claimed. The cited CI, synthetic fixtures, Android emulator and iOS simulator evidence do not prove live-upstream parity, physical-device operation, production credentials/signing, DRM operation, production performance/RSS or redistribution rights.

## 7. Final decision and next role

**APPROVE_FOR_MERGE_WITH_P2_FOLLOW_UP. P0=0; P1=0; P2=1 (RGL-037). PR #9 merged and post-merge main HEAD verified.**

Next role: **MAINTAINER**. Before any public release:
1. Configure and verify `main` branch protection with at least one required approving review, stale-approval dismissal, latest-push approval and administrator enforcement.
2. Select the exact intended source SHA and semantic release tag, then run the authorized `build-candidate` workflow from `main`.
3. After the immutable build finishes, record `docs/RELEASE_LICENSE_DISPOSITION.json` as `OWNER_ACCEPTED_UNVERIFIED`, bound to exact source SHA/tag/build run/artifact ID/digest/bundle manifest/evidence hashes, and record `docs/RELEASE_RIGHTS_APPROVAL.md` with exact source SHA/tag/owner/scope/evidence. Do not fabricate independent review or license verification.
4. Only then create/verify the exact tag and invoke guarded `publish-only`; verify published asset set and byte-for-byte SHA-256 before any DONE status.

No next Milestone branch is created: M0–M8 technical work is complete and this post-M8 release remediation is merged. Retained remote refs are historical and cleanup-deferred, not gates.
