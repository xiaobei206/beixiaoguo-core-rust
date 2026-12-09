# Developer exact-head CI handoff — RGL-030

Recorded at: 2026-12-09T03:27:56.585Z

## Current candidate
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Branch: `rotator/release-pipeline-gates-20261208`
- PR: #9, OPEN / DRAFT / UNMERGED; base `main` at `8e713ab94963be450059e11098081e382c3ea08a`.
- Exact candidate SHA: `775f70598db88c1ca869bd033ac11e129fdd1a13`.
- Candidate commits in this remediation attempt:
  - `112c0c6338efe698f0ebc02c5aec544f0418abe2` — reject Maven Gradle cache group/artifact/version ancestor symlinks; add synthetic group/artifact/version and parent-POM inheritance regressions.
  - `761a4f206540b1ddbbe856f83714ed56aeff893e` — fix the Cargo nested scan consumer to classify every symlink before directory/file decisions; fail closed and mark inventory incomplete when a symlink entry is present.
  - `775f70598db88c1ca869bd033ac11e129fdd1a13` — restore `zip_archive_member_count` compatibility for both `Path` and already-open binary handles; Path input is opened with `O_NOFOLLOW`, while production archive scans keep using the already-open no-follow handle.
- Current PR file set: 12 paths, +5675/-29 lines. Full paths: `.github/workflows/release.yml`, `bindings/scripts/bounded_scan.py`, `bindings/scripts/collect-gradle-license-inventory.py`, `bindings/scripts/package-headers-docs.sh`, `bindings/scripts/requirements-spdx-validation.txt`, `bindings/scripts/spdx_sbom.py`, `bindings/scripts/test-gradle-license-inventory.py`, `bindings/scripts/test-package-headers-docs.sh`, `bindings/scripts/test-release-authorization.py`, `bindings/scripts/test-spdx-sbom.py`, `bindings/scripts/validate-release-authorization.py`, `docs/RELEASE_RIGHTS_INVENTORY.md`.

## CI root-cause remediation history
1. Candidate `112c0c6`: Release Core SDK PR run `48219896905` / verify job `148017088478` and branch-push run `48219888801` / verify job `148017061751` failed at step 23, `Test release package generator`. The failure was an existing Cargo nested-symlink fixture: no-follow directory metadata made a symlink directory neither a directory nor a file, and the package generator only checked `is_symlink` inside its directory branch. It therefore failed to mark the package scan incomplete and exposed the root LICENSE entry. This was an engineering compatibility failure, not infrastructure.
2. Candidate `761a4f2`: Release Core SDK PR run `48220439248` / verify job `148018935483` and branch-push run `48220432780` / verify job `148018913688` failed at step 24, `Test Android/Gradle license inventory collector`. The release package generator regression step 23 passed. The Gradle suite ran 24 tests: 23 passed, including both new RGL-030 ancestor-symlink regressions and parent-POM inheritance rejection; one existing helper test errored because `zip_archive_member_count` had been changed to require a file handle while its tested API also accepts a `Path`. Exact failure: `AttributeError: 'PosixPath' object has no attribute 'fileno'` in `test_member_count_preflight_does_not_trust_forged_eocd_count`. This was an engineering API-compatibility failure, not infrastructure.
3. Candidate `761a4f2` Mobile Bindings CI run `48220439220` was cancelled when the branch advanced to the replacement candidate; do not use it as an acceptance result.
4. The remediation commits are all on the same original branch/PR. No force-push, branch deletion, new branch, or new PR was used.

## Current exact-SHA GitHub Actions observations
All current runs below report head SHA `775f70598db88c1ca869bd033ac11e129fdd1a13`.
- pull_request / Release Core SDK: run `48220775104`, status `in_progress`, conclusion `PENDING`.
- pull_request / Mobile Bindings CI: run `48220775164`, status `in_progress`, conclusion `PENDING`.
- pull_request / Rust Fast CI: run `48220775107`, status `completed`, conclusion `success`.
- push / Release Core SDK: run `48220766957`, status `in_progress`, conclusion `PENDING`.
- Rust Fast CI PR run `48220775107`: completed SUCCESS; job `148020079346`.
- Release Core SDK PR run `48220775104`: IN_PROGRESS; verification job `148020078862`, active at `Verify M1`; publish-only guard job `148020081272` SKIPPED as expected for a pull request.
- Release Core SDK branch-push run `48220766957`: IN_PROGRESS; verification job `148020048398`, active at `Verify M1`; publish-only guard job `148020050265` SKIPPED as expected for a non-tag branch push.
- Mobile Bindings CI PR run `48220775164`: IN_PROGRESS; Android job `148020200539` (last observed `Configure Android SDK/NDK/CMake`), iOS job `148020201038` (last observed `Run native and M8 fixture contract tests`).
- No required failure is currently observed on `775f70598db88c1ca869bd033ac11e129fdd1a13`. Do not treat IN_PROGRESS as success. Re-fetch all four run heads, jobs, steps and conclusions before handing off.
- On candidate `761a4f2`, Release step 23 passed; the Gradle suite reached the new RGL-030 tests and both passed. Candidate `775f705` re-runs the full release package, Gradle, mobile and Rust pipelines, including the Path compatibility regression.

## External rights / license boundaries
- Current inventory blob: `edbed85a8a539a0e261c89db2c049d3b5f0bbbc8`.
- All four gates remain OPEN: `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, `NOTICE_ATTRIBUTION_GATE`.
- Retained findings remain: RGL-001 OPEN P1 upstream source rights; RGL-002 OPEN P1 fixture provenance rights; RGL-004 OPEN P2 build-tool license/NOTICE disposition.
- This engineering work creates no release-rights approval or license-disposition file, approves no component, closes no gate, changes no branch protection, merges no PR, creates no tag, and publishes no release.
- Retired M6/M7/M8 refs remain retained; cleanup is deferred and is not a gate.

## Preserved history and local validation
- Counters retained: `root_attempt_count=222`, `strategy_switch_count=36`, `infra_failure_count=3`, `same_root_failure_streak=0`, `failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001`.
- The two observed CI failures were distinct engineering roots within this same Developer remediation attempt. Neither was an infrastructure failure; no counter was reset or fabricated.
- Local Rust/Cargo/Gradle/Xcode checks were not run. The CI observations above are the available machine evidence; do not claim local commands passed.
- `background_worker=NONE`.

## Next action
Continue DEVELOPER exact-head CI recheck on `775f70598db88c1ca869bd033ac11e129fdd1a13`. Collect all remaining job/step/log evidence. If a required job fails, fix all findings from the current candidate in one batch on the same branch/PR and rerun exact-SHA CI. After Rust Fast CI, both Release PR and Release branch-push verification jobs, and Mobile Android/iOS jobs complete successfully, confirm any non-publishing freeze/artifact evidence emitted by the workflow and hand the exact candidate plus evidence to an independent AUDITOR. Do not audit, approve, merge, tag, publish, close gates or mark DONE in the Developer role.
