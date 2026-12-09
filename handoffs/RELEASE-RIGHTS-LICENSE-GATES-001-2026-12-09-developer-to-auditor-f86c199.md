# Developer-to-Auditor Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded UTC: 2026-12-09T04:40:57.307Z
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- From role: DEVELOPER
- Next role: independent AUDITOR
- Active candidate branch: `rotator/release-pipeline-gates-20261208`
- PR #9: OPEN / DRAFT / UNMERGED
- Base `main` SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact candidate code SHA: `f86c1993464ba7765e244c796bcc8e1b030f186d`
- Current `rotator-state` parent: `01219bd36f8dce36a995d65cf5c41b0776742cc8`
- PR diff: 14 paths; scope is release packaging, SBOM/license evidence, release authorization, and CI workflow.
- Disposition: requested RGL-031 and RGL-032 remediation implemented in one branch/PR batch; exact-head CI and both non-publishing bundle builds independently verified at the workflow/artifact level; fresh independent audit is required. No merge or release authorization.

## 1. Live GitHub reconciliation

Immediately before this handoff, live refs and PR API confirmed:

- `main`: `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state`: `01219bd36f8dce36a995d65cf5c41b0776742cc8`.
- Active release candidate branch: `f86c1993464ba7765e244c796bcc8e1b030f186d`.
- PR #9 remains OPEN / DRAFT / unmerged, base SHA `8e713ab94963be450059e11098081e382c3ea08a`, head SHA `f86c1993464ba7765e244c796bcc8e1b030f186d`.
- PR #9 contains 14 changed paths:
  - `.github/workflows/release.yml`
  - `bindings/scripts/bounded_scan.py`
  - `bindings/scripts/collect-gradle-license-inventory.py`
  - `bindings/scripts/package-headers-docs.sh`
  - `bindings/scripts/release_license_copy.py`
  - `bindings/scripts/requirements-spdx-validation.txt`
  - `bindings/scripts/spdx_sbom.py`
  - `bindings/scripts/test-gradle-license-inventory.py`
  - `bindings/scripts/test-package-headers-docs.sh`
  - `bindings/scripts/test-release-authorization.py`
  - `bindings/scripts/test-release-license-copy.py`
  - `bindings/scripts/test-spdx-sbom.py`
  - `bindings/scripts/validate-release-authorization.py`
  - `docs/RELEASE_RIGHTS_INVENTORY.md`
- No Rust production crate, Go source baseline, KEEP row, or parity acceptance/matrix file is changed in this PR.
- The retained M6/M7/M8 merged branch refs are historical/retired refs; cleanup remains deferred and is not a gate. No new branch or PR was created.

Main baseline blobs re-read for this round:

- `docs/ROTATOR_AUTOMATION_POLICY.md`: `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`
- `AGENTS.md`: `6c92e2aff221f6f142d807a58de44d1833a7491f`
- `docs/ROADMAP.md`: `f253016efb6e9f028188d860b87def78e515cfff`
- `docs/PARITY_MATRIX.md`: `27354bd84ee3c1fc9a62dee9c90d01c86593638d`
- `docs/PARITY_ACCEPTANCE.md`: `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`
- Candidate `docs/RELEASE_RIGHTS_INVENTORY.md`: `edbed85a8a539a0e261c89db2c049d3b5f0bbbc8`

Relevant exact candidate blobs:

- `.github/workflows/release.yml`: `1212e7594ce5f8ec172007344eee23da1c0fad4e`
- `bindings/scripts/collect-gradle-license-inventory.py`: `6d794066e7b388e08b3fb2841f2842e18580a763`
- `bindings/scripts/test-gradle-license-inventory.py`: `fbbb547d8427d08d7494f013dbc1d3f41cb9f054`
- `bindings/scripts/package-headers-docs.sh`: `7bdc161c1cff2c3f1d3753828d1193d06e659067`
- `bindings/scripts/release_license_copy.py`: `ec87a669f5ebdf44a9590f2b3088ad9ad682dcf0`
- `bindings/scripts/test-release-license-copy.py`: `aaac2a614eef9ae69f1caeaf650244663db0b2c0`
- `bindings/scripts/test-package-headers-docs.sh`: `b385ba536d4e7fc7579fd507bf91f09ef797550c`

## 2. Developer implementation summary — RGL-031 / RGL-032

This section records implementation and exact-CI evidence only. It does not close either finding; the independent AUDITOR must re-read the code and regressions at the exact candidate SHA.

### RGL-031 — Gradle cached POM descriptor and read bounds

- Added `MAX_POM_FILE_BYTES = 1 MiB`.
- The cache POM open path now requests no-follow, nonblocking leaf access (`O_NOFOLLOW | O_NONBLOCK`) and validates the opened descriptor with `fstat`, requiring a regular file and checking the descriptor's size before hashing or XML parsing.
- The parser reads at most the configured limit plus one byte from that same open handle. Oversize or concurrent growth returns fail-closed `NOASSERTION` / `POM_SCAN_INCOMPLETE`; hashing and XML parsing operate on the bounded byte buffer (`ET.fromstring`), not an unbounded path reopen.
- Added a sparse oversized POM regression and a deterministic regular-file-to-FIFO replacement regression that checks nonblocking open behavior and descriptor closure.
- Updated the existing parent-POM chain symlink regression to instrument `ET.fromstring`, which is now the bounded parser API; the underlying anti-symlink chain assertion remains in the test.

### RGL-032 — Cargo package license/NOTICE descriptor-bound copying

- Added `bindings/scripts/release_license_copy.py`. It opens the package root by walking its absolute lexical path from `/` with directory/no-follow flags and descriptor checks; it does not resolve the package root through a possible symlink.
- Each relative parent is traversed with no-follow directory opens. Each LICENSE/NOTICE leaf is opened once with no-follow/nonblocking flags; regular-file type and size are checked by `fstat` on that exact descriptor.
- Copying streams from that same already-open handle, with separate per-file and aggregate actual-byte limits, a temporary destination and atomic replacement. Errors fail closed and temporary files/descriptors are cleaned up.
- The packager now retains validated relative paths rather than resolved source file paths, opens one package-root descriptor and routes every copy through the helper.
- Added deterministic regression tests for leaf symlink replacement to an external sentinel, package-root symlink swap, replacement of a path with a larger file after the descriptor has opened, regular-to-FIFO replacement/nonblocking behavior, and growth over per-file and aggregate byte budgets.
- The new race suite is wired into the existing release package test script. The new helper was added to the release workflow's immutable publish-code identity list.
- Existing KEEP, package scan limits, archive/entry/byte caps, unresolved-evidence behavior and fail-closed release status were not intentionally relaxed. AUDITOR must independently compare the full diff against the previous exact-candidate baseline and all prior accepted controls.

## 3. Exact SHA CI — all required runs completed successfully

Every listed run was re-queried after completion. Each run's `head_sha` is exactly `f86c1993464ba7765e244c796bcc8e1b030f186d`. Job and step APIs show no failed or pending steps.

### Release Core SDK — PR run

- Run `48229075625`: COMPLETED / SUCCESS, exact head `f86c1993464ba7765e244c796bcc8e1b030f186d`.
- Verify job `148048011314`: SUCCESS; 29 steps, all completed. Format, Clippy, workspace build/test, M1–M8 parity verifiers, dependency advisories/bans/licenses/sources, C header/ABI, SPDX validation, package tests, Gradle license inventory collector tests, fail-closed authorization tests and generation of docs/license inventory/SBOM all passed.
- Android AAR job `148049080861`: SUCCESS; 14 steps, including AAR build/inspection, resolved Android dependency/tool inventory and exact Gradle/Maven component license evidence.
- iOS 15 XCFramework job `148049080980`: SUCCESS; 8 steps, including device/simulator XCFramework build/validation and resolved Apple tool inventory.
- Non-publishing freeze job `148050603496`: SUCCESS; 10 steps, including immutable source/run binding, package-output validation and exact asset SHA-256 generation.
- Publish guard `148048013700`: SKIPPED by the expected PR non-publication guard; no publication occurred.

### Release Core SDK — branch push run

- Run `48229070029`: COMPLETED / SUCCESS, exact head `f86c1993464ba7765e244c796bcc8e1b030f186d`.
- Verify job `148047992952`: SUCCESS; 29 steps, same required format/Clippy/build/test, M1–M8, dependency, ABI, SPDX, package, Gradle, authorization and bundle-generation steps.
- Android AAR job `148049087854`: SUCCESS; 14 steps including resolved Android dependency/tool inventory and Gradle/Maven license evidence.
- iOS 15 XCFramework job `148049087878`: SUCCESS; 8 steps including the XCFramework build/validation and resolved Apple tool inventory.
- Non-publishing freeze job `148050739167`: SUCCESS; 10 steps including source/run binding and full package-output validation.
- Publish guard `148047995825`: SKIPPED by the expected non-tag branch-push guard; no publication occurred.

### Additional exact-head CI

- Rust Fast CI PR run `48229075653`: COMPLETED / SUCCESS; job `148048011841` has 17 completed steps. Format, Clippy, build, test, M8 fixture provenance/package contract verifier and dependency license/advisory checks all passed. The M0 seed-only report step was skipped by its normal condition.
- Mobile Bindings CI PR run `48229075627`: COMPLETED / SUCCESS.
  - iOS job `148048166808`: SUCCESS; native/M8 contract tests, iOS 15 XCFramework build, simulator ABI/client-lifecycle smoke and artifact upload all passed.
  - Android job `148048167039`: SUCCESS; AAR build, KVM enablement, Android emulator library/minified Release AAR smoke and artifact upload all passed.

### Prior candidate CI failure and counter treatment

The superseded candidate `c71e8fd48346e12c721a05f0725d66ba6efabf90` had a test-step failure on both PR and push runs (`48228713707`, `48228705910`) caused by two test assertion/API instrumentation mismatches after bounded POM parsing was introduced: the sparse-POM test expected a different diagnostic substring, and the parent-chain test mocked `ET.parse` while the bounded implementation uses `ET.fromstring`. Logs were read; these were engineering/test failures, not runner, GitHub API, network or service failures. Both assertions were corrected on the next exact candidate. No infrastructure failure or strategy switch is claimed for this event.

## 4. Non-publishing candidate bundle verification

Both Release Core SDK workflows completed their freeze-and-validate job successfully and emitted a `release-candidate-bundle` artifact. Both bundle ZIPs were downloaded and independently inspected in the runtime.

### PR build bundle

- Run: `48229075625`
- Artifact ID: `16248622774`
- Size: `36,567,023` bytes
- Downloaded outer ZIP SHA-256: `0467279d2792fe0b942f54f74cb131e1ddcce25b25e809b11586c9f9e41fcc27`
- Outer archive: 21 entries, no duplicate names.
- `SHA256SUMS.txt`: 20 payload rows; every member hash matched (20/20).
- Provenance: `source_sha=f86c1993464ba7765e244c796bcc8e1b030f186d`, `build_run_id=48229075625`, `build_event=pull_request`, `build_ref=refs/pull/9/merge`, `build_sha=7da41e2febadd73333fdb216a89a6631967c5882`. The source SHA is the PR candidate; the build SHA is the PR merge ref SHA as recorded by the workflow.
- Release workflow blob SHA in provenance: `1212e7594ce5f8ec172007344eee23da1c0fad4e`; authorization validator blob SHA: `5e98606b19b2c3eb730678c704dce121331a9b8a`.

### Branch-push build bundle

- Run: `48229070029`
- Artifact ID: `16249318864`
- Size: `36,567,003` bytes
- Downloaded outer ZIP SHA-256: `d831f7c0e6640a34fc79b0a3377236837e3ab19ae44bc8a8ec51021b39f18835`
- Outer archive: 21 entries, no duplicate names.
- `SHA256SUMS.txt`: 20 payload rows; every member hash matched (20/20).
- Provenance: `source_sha=f86c1993464ba7765e244c796bcc8e1b030f186d`, `build_run_id=48229070029`, `build_event=push`, `build_ref=refs/heads/rotator/release-pipeline-gates-20261208`, `build_sha=f86c1993464ba7765e244c796bcc8e1b030f186d`.
- Release workflow and authorization validator blob SHAs match the PR bundle provenance above.

### Nested archive integrity

The following nested archives were checked inside each bundle; every `ZipFile.testzip()` returned clean, no duplicate member names were present, and no absolute, parent-traversal or backslash path members were found:

- `BeixiaoguoCore.xcframework.zip`: 12 entries
- `THIRD_PARTY_LICENSES_AND_NOTICES.zip`: 76 entries
- `android-component-license-files.zip`: 68 entries
- `beixiaoguo-core-android.aar`: 12 entries
- `beixiaoguo-core-sdk-docs.zip`: 8 entries

The PR and push bundle metadata both identify this source SHA. The Cargo metadata reports 44 packages and 40 unresolved Cargo items. The Android component license summary reports 182 inventory rows, 15 rows with NOASSERTION license metadata, 166 unresolved items and `OPEN_PENDING_INDEPENDENT_REVIEW`. These are explicit unresolved evidence, not a clean legal disposition.

## 5. External rights/license gates remain OPEN

Both release bundles explicitly preserve:

- `source_rights_status=OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE: OPEN`
- `PM-FIXTURE-029_GLOBAL_AUDIT: OPEN`
- `resolved_build_tool_license_gate: OPEN`
- `NOTICE_ATTRIBUTION_GATE: OPEN`

Retained findings remain `RGL-001: OPEN_P1_UPSTREAM_SOURCE_RIGHTS`, `RGL-002: OPEN_P1_FIXTURE_PROVENANCE_RIGHTS`, and `RGL-004: OPEN_P2_BUILD_TOOL_LICENSE_NOTICE`. Main branch protection was previously rechecked as not enabled, and the necessary main-branch approval/disposition files are absent. No approval, legal disposition, main protection change, merge, tag, public release or DONE action was performed or authorized.

## 6. Counters and execution limits

- `root_attempt_count: 223` (prior 222 plus the single superseded candidate CI engineering failure described above)
- `strategy_switch_count: 36` (unchanged; no same-root second failure required a strategy switch)
- `infra_failure_count: 3` (unchanged; no qualifying infrastructure failure occurred)
- `same_root_failure_streak: 0` after the next exact candidate passed the required CI
- `failure_group_id: RELEASE-RIGHTS-LICENSE-GATES-001`
- Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this execution environment; no local toolchain command is claimed. Exact-SHA GitHub Actions provide the recorded validation.
- `background_worker: NONE`; no persistent/background worker was started.
- Branch cleanup: `CLEANUP_DEFERRED`; not a milestone gate.

## 7. AUDITOR instructions

AUDITOR must independently re-fetch live `main`, `rotator-state`, the active branch, PR #9 and its complete diff, current KEEP/baseline/hand-off material, this candidate's exact SHA CI, the two non-publishing build bundles, provenance and all nested evidence. Re-audit the RGL-031 and RGL-032 code and attack regressions, descriptor/path race boundaries, actual-byte caps, nonblocking/no-follow behavior, cleanup and failure semantics, portability, source/rights and third-party license implications. Recheck the complete retained release controls and external open findings.

Report P0/P1/P2 with precise IDs, paths/lines, evidence, impact, reproduction and closure criteria. Do not modify production code/tests and do not merge. RGL-031/032 remain **pending independent audit** until this work is independently reviewed. If P0/P1 remain zero and the exact candidate is acceptable, forward to independent REVIEWER for P2 disposition; otherwise return one complete remediation batch to DEVELOPER.

