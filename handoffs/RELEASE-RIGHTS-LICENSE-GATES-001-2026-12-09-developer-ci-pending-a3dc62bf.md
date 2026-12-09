# DEVELOPER → DEVELOPER Handoff — Release Rights/License remediation CI pending — a3dc62bf

- Recorded at (UTC): 2026-12-09T07:02:29.687Z
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Existing branch / PR: `rotator/release-pipeline-gates-20261208` / PR #9
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Previous audited candidate: `d9d2ac8f8dc2adbd613a14e794304d2671817c7b`
- New remediation candidate: `a3dc62bf948f8cf7732cdaa3f808108655a19bb3`
- PR state: OPEN / DRAFT / UNMERGED. No replacement branch or PR was created.

## Single remediation batch pushed

Changed five files in one commit:
- `bindings/scripts/validate-release-authorization.py`
- `bindings/scripts/test-release-authorization.py`
- `bindings/scripts/collect-gradle-license-inventory.py`
- `bindings/scripts/test-gradle-license-inventory.py`
- `docs/RELEASE_RIGHTS_INVENTORY.md`

RGL-033: the Cargo validator now returns unresolved rows (missing/NOASSERTION license declaration and missing/NOT_FOUND registry/Git license/NOTICE text). The independent APPROVED path rejects any such unresolved Cargo evidence. The OWNER_ACCEPTED_UNVERIFIED path retains its exact evidence-hash binding and is still explicitly UNVERIFIED, without claiming per-package independent review. Regression tests cover both modes.

RGL-034: archive opening now explicitly uses MAX_COMPRESSED_ARCHIVE_BYTES while POM calls retain the 1 MiB default. No-follow/nonblocking descriptor checks, per-archive and aggregate archive caps, and bounded ZIP-member/license handling remain. Added synthetic tests for a >1 MiB valid archive under the archive cap and an archive above a configured cap; existing symlink/FIFO and POM-size tests remain.

Developer source checks verified the intended five-file delta and unique replacement anchors. This Rotator environment has no local repository checkout/Rust/Cargo/Gradle/Xcode toolchains; no local test execution is claimed.

## Exact-head CI currently in progress

Every listed run reports head SHA `a3dc62bf948f8cf7732cdaa3f808108655a19bb3`:
- Rust Fast CI / pull_request: run `48248403708`, job `148112478603` — IN_PROGRESS.
- Release Core SDK / pull_request: run `48248403814`, verify job `148112478891` — IN_PROGRESS; publish guard job `148112481443` — SKIPPED as expected for a PR.
- Mobile Bindings CI / pull_request: run `48248403848`, Android job `148112480012` and iOS job `148112480350` — IN_PROGRESS.
- Release Core SDK / push: run `48248395903`, verify job `148112454277` — IN_PROGRESS; publish guard job `148112456331` — SKIPPED as expected for a non-tag branch push.

No failures were present at the last live job/step read. Exact-head CI and the two new non-publishing candidate bundles are NOT YET VERIFIED COMPLETE. Do not hand to AUDITOR until all required jobs/steps pass and both bundles are independently checked.

## Preserved disposition and controls

- Four rights/license gates remain CLOSED / OWNER-ACCEPTED UNVERIFIED.
- Independent rights/license verification is not claimed.
- No merge, tag, public Release, publication, or DONE is authorized.
- Prior audit on d9d2ac8: blob `39843efadaa0e59dc9dfe29263a6c343467df9e4`; it is not an audit of this new SHA.
- Failure counters preserved: root_attempt_count=227; strategy_switch_count=36; infra_failure_count=3; same_root_failure_streak=0; failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001.
- Retired M6/M7/M8 refs remain cleanup-deferred and are not a gate.
- No background worker.

## Next action

DEVELOPER: re-read the live PR, exact-SHA workflow runs/jobs/steps and both candidate artifacts for `a3dc62bf948f8cf7732cdaa3f808108655a19bb3`. Collect complete logs for every failed job/step and remediate as one batch if needed. Only after all exact-SHA required checks pass and both non-publishing bundles are hash-verified should the exact candidate be handed to an independent AUDITOR. Do not merge, tag or publish.
