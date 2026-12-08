# Developer-to-Auditor Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role completed: DEVELOPER
- Next role: independent AUDITOR
- Recorded UTC: 2026-12-08T20:56:00Z
- Exact candidate code SHA: `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`
- Main/base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Active branch: `rotator/release-pipeline-gates-20261208`
- PR: #9, OPEN / DRAFT / unmerged; base `main`, head `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`; 8 changed files.
- Latest commit: `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd` — `fix(release): bound license omission diagnostics`.

## Developer remediation delivered

The complete RGL-014/015/016 remediation batch was pushed to the existing release-remediation branch and PR. No second branch, internal slice, audit branch or stacked PR was created.

- **RGL-014:** Cargo package license/NOTICE collection validates complete relative paths including ancestor components, and validates final ZIP member paths before writing. A synthetic POSIX directory fixture with backslash/dot-dot ancestors exercises rejection; unsafe paths are recorded unresolved rather than copied.
- **RGL-015:** Collector and publish validator use the same stable four-field review identity: `sha256(component_type\0coordinate\0version\0scope)`. Source evidence remains independently covered by exact evidence-file hashes. A real producer-to-validator integration test and evidence-tamper coverage are included.
- **RGL-016:** Unchanged per-file (512 KiB), per-component file-count (24) and aggregate-byte (2 MiB) limits now record omission reason counts, bounded path samples (16) and a summary. Partial/omitted collection states remain unresolved. Tests cover per-file, file-count and aggregate-byte omissions.

Current candidate file blob SHAs:
- `.github/workflows/release.yml`: `6daced485023a0609a4dd11f136376f533b6b15e`
- `bindings/scripts/collect-gradle-license-inventory.py`: `e7f7f13522d1de6cfe525af2efd9ec4a986b476f`
- `bindings/scripts/package-headers-docs.sh`: `ec51bd3dc35360edf4c7276d2796b911736183c5`
- `bindings/scripts/test-gradle-license-inventory.py`: `dbc546b687347ce7efe84303bcc63807e79bda3b`
- `bindings/scripts/test-package-headers-docs.sh`: `960f3ff35459b370586f12b377d1dc28a089853c`
- `bindings/scripts/test-release-authorization.py`: `2d78c83169a80b1662ec026e46b7e7ea0493efdd`
- `bindings/scripts/validate-release-authorization.py`: `5e98606b19b2c3eb730678c704dce121331a9b8a`
- `docs/RELEASE_RIGHTS_INVENTORY.md`: `8f18290c4c5e4b52f0c6f27839a5d04f21cc1580`

## Exact-SHA CI evidence

Fresh live GitHub queries confirmed every applicable workflow on exact SHA `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd` completed successfully:

| Workflow | Run | Jobs | Result |
|---|---:|---|---|
| Rust Fast CI (PR) | `48155480481` | `147793532027` | success |
| Mobile Bindings CI (PR) | `48155480460` | Android `147793713214`; iOS `147793712695` | both success |
| Release Core SDK (PR) | `48155480504` | verify `147793532756`; Android `147794918255`; iOS `147794918239`; freeze `147800070453` | all success |
| Release Core SDK (push) | `48155466073` | verify `147793486081`; Android `147794867130`; iOS `147794867170`; freeze `147800293228` | all success |

Step-level evidence was checked for the Release Core SDK PR and push runs. Format, Clippy, workspace build/test, M1–M8 parity, dependency checks, ABI/header checks, package tests, Gradle inventory tests, authorization tests, documentation/SBOM generation, Android AAR build and Gradle license collection, iOS XCFramework build/toolchain capture and immutable bundle freeze all passed. Mobile Bindings Android emulator/minified Release AAR smoke and iOS simulator ABI/client-lifecycle smoke passed. PR publish job `147793535491` was skipped by the PR guard; push publish job `147793489461` was skipped by the non-tag guard. These skips are expected and are not release authorization. No exact-head CI failure was observed.

## Candidate artifact inspection

PR-run `release-candidate-bundle` artifact:
- Run `48155480504`, artifact ID `16213212204`.
- Size `36,591,519` bytes; GitHub digest and recomputed outer SHA-256: `4096fdfa8e7c058f6cd5f1fb1274aa4f986150222768092bd055b464d25cfec0`.
- Outer ZIP integrity passed; 21 entries comprise 20 payloads plus `SHA256SUMS.txt`.
- Manifest contains exactly the 20 payload paths; all 20 payload SHA-256 values recomputed successfully.
- Nested ZIP integrity passed: Android AAR (12 entries), iOS XCFramework (12), SDK docs (8), Cargo LICENSE/NOTICE archive (76), Android/Gradle license evidence archive (82).
- SPDX is 2.3 with 44 packages.
- Release metadata artifact ID `16214075061`, SHA-256 `761276af428ce8f2be5ffbd031207e5a6ab4fc02ff35e281b3ba644d72ba0732`: 44 Cargo packages, 73 copied Cargo license files, 40 unresolved Cargo scan items, 44 SPDX packages, 76 Cargo notice ZIP entries.
- Android license evidence artifact ID `16212882031`, SHA-256 `be240f09a9674effdb813808029f5ec29d875df4b5ffe6511f5381e5582a2b72`: 185 inventory rows, 171 resolved Maven/Gradle coordinates, 81 cached license/NOTICE texts, 18 NOASSERTION rows, 111 modules without copied license text, 5/5 Android SDK package metadata entries found. The collector leaves review status OPEN_PENDING_INDEPENDENT_REVIEW.
- The candidate bundle provenance is a PR event (`build_event=pull_request`, `build_ref=refs/pull/9/merge`); it is non-publishing review evidence, not a main-branch workflow_dispatch release artifact.

## External gates and restrictions

All four canonical external rights/license gates remain OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Main `docs/RELEASE_RIGHTS_INVENTORY.md` retains `OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION`. The main-branch files `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json` are absent (404). No source-rights grant, fixture clearance, independent license disposition, maintainer tag approval, merge authorization, tag authorization, publication authorization or DONE authorization was created by this Developer role.

Branch-protection API access remains NOT_VERIFIED because the integration previously received 403 `RESOURCE_NOT_ACCESSIBLE_BY_INTEGRATION`; no successful protection response is inferred. This does not block the technical handoff; the publish workflow must still fail closed if its required policy token/API access is unavailable.

The PR body previously pointed to superseded head `9977ed38736cd5e0aa8b56167c6317fc0f6204bc`. It has now been updated with a current live block for SHA `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`; the older 9977 run/artifact sections are explicitly labelled historical. PR remains OPEN / DRAFT.

## Counters and environment

- `root_attempt_count=216`
- `strategy_switch_count=35`
- `infra_failure_count=3`
- `same_root_failure_streak=0`
- No counter was reset or incremented in this checkpoint.
- Local Rust/Cargo/Gradle/Xcode toolchain execution is unavailable/not claimed; reported technical results are exact-SHA GitHub Actions evidence plus candidate artifact byte/hash/ZIP inspection.
- Retired M6/M7/M8 branch cleanup remains `CLEANUP_DEFERRED`; retained refs do not block this work item.
- No background worker or persistent loop was started.

## Auditor task

Independently re-read current main and rotator-state; re-enumerate refs, open PRs, exact branch/head/base SHAs and complete PR diff; inspect every current source/test/document blob; verify all exact-SHA workflow runs, jobs, steps, logs and candidate artifacts; independently re-evaluate RGL-014/015/016 closure and prior RGL-005–013; inspect KEEP/resource/security/rights/ABI boundaries; report P0/P1/P2 findings with IDs, line references, evidence, impact, reproduction and closure criteria. The Auditor must not modify production code/tests or merge. Keep PR #9 DRAFT and all four external rights/license gates OPEN. Do not tag, publish or mark DONE.
