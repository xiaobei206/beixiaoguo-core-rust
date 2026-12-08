# Developer progress handoff — Android assets verified, iOS CI pending

Recorded UTC: 2026-12-08T20:44:18.169Z

## Live ownership

- Repo: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role remains DEVELOPER; next role remains DEVELOPER until required iOS jobs finish.
- Main: `8e713ab94963be450059e11098081e382c3ea08a`
- Existing active branch: `rotator/release-pipeline-gates-20261208`
- Exact current code SHA: `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`
- Existing PR #9: OPEN / DRAFT, base `8e713ab94963be450059e11098081e382c3ea08a`, head `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`; eight files. No other active PR or branch was created.
- Prior audit remains only for `9977ed38736cd5e0aa8b56167c6317fc0f6204bc`; report SHA `52edd1bbcc43e02940c914a4b0b388fec9112476`. It is not an audit of the current candidate.

## RGL remediation in the existing batch

- RGL-014: canonical relative path validation at Cargo package ancestor, file and final ZIP boundaries; unsafe paths remain unresolved; synthetic literal-backslash/dot-dot ancestor fixture added.
- RGL-015: consumer review identity matches producer `sha256(component_type\0coordinate\0version\0scope)`; full source inventory bytes are independently SHA-256 bound; real producer-to-validator integration and evidence-tamper test added.
- RGL-016: unchanged 512 KiB/file, 24 files/component, 2 MiB/component resource limits; each cap produces explicit reason counts with up to 16 path samples plus one bounded summary; partial/omitted statuses remain unresolved; tests exercise all three caps and bounded diagnostics.
- Six implementation/test paths changed in the PR. No KEEP or configured bound was lowered.

## Exact-SHA CI

All runs below use head SHA `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`.

| Run / workflow | Job | Current result |
|---|---|---|
| 48155480481 Rust Fast CI PR | 147793532027 Format, Clippy, Build, Test and License | SUCCESS |
| 48155480504 Release Core SDK PR | 147793532756 exact-source / parity / headers / docs / SBOM | SUCCESS |
| 48155480504 Release Core SDK PR | 147794918255 Build Android AAR | SUCCESS |
| 48155480504 Release Core SDK PR | 147794918239 Build iOS 15 XCFramework | IN_PROGRESS |
| 48155480504 Release Core SDK PR | 147793535491 Publish | SKIPPED by PR guard, expected |
| 48155480460 Mobile Bindings CI PR | 147793713214 Android AAR + emulator smoke | SUCCESS |
| 48155480460 Mobile Bindings CI PR | 147793712695 iOS XCFramework + simulator ABI/client lifecycle smoke | IN_PROGRESS |
| 48155466073 Release Core SDK push | 147793486081 exact-source / parity / headers / docs / SBOM | SUCCESS |
| 48155466073 Release Core SDK push | 147794867130 Build Android AAR | SUCCESS |
| 48155466073 Release Core SDK push | 147794867170 Build iOS 15 XCFramework | IN_PROGRESS |
| 48155466073 Release Core SDK push | 147793489461 Publish | SKIPPED by non-tag guard, expected |

Release verification job 147793532756 passed the complete workspace build/test, M1–M8 parity, advisory/ban/license/source checks, generated header/ABI checks, Cargo package generation, Gradle inventory tests (9/9), and fail-closed release authorization tests (29/29). The 29-test run includes `test_real_collector_inventory_is_accepted_by_release_validator`. The Gradle suite includes per-file, file-count, aggregate-byte and bounded-omission tests. The package test job reports success, including the synthetic nested LICENSE/NOTICE fixture. SPDX SBOM and SDK docs were generated. Publish is not enabled by this PR and was skipped as expected.

### Exact-SHA Android asset evidence

Release Core SDK PR run 48155480504 uploaded `release-android-assets` artifact ID `16212882031`, size 2,198,671 bytes, digest `sha256:be240f09a9674effdb813808029f5ec29d875df4b5ffe6511f5381e5582a2b72`.

The inspected artifact contains the Android AAR, resolved Gradle license inventory/report/summary, toolchain inventory and collected license texts. Measurements:
- AAR SHA-256: `991d57a8b83147c6289755154d127a949889870756e336ae0e52747638a423a4`.
- License inventory: 185 rows; computed four-field review keys match all 185/185 and are unique.
- Summary algorithm: `sha256(component_type\0coordinate\0version\0scope)`.
- 125 unresolved review keys and 115 unresolved items; review status remains `OPEN_PENDING_INDEPENDENT_REVIEW`.
- 81 cached license/NOTICE texts copied; 111 resolved modules without copied license text; 18 rows carry NOASSERTION metadata.
- All 5 expected Android SDK packages were found; no missing SDK package.
- Component license-text ZIP has 82 entries, with 0 unsafe/nonportable member paths observed.
- Inventory SHA-256: `cf2e199d4aa940aaa7e77f7bd4492cc5f03a890e08976c854ec71c72077fe814`.
- License-text bundle SHA-256: `e587a3222fbcca5899e52888679a3bb1b337e8266c1f7f9f6e006e808d526d93`.

The release metadata artifact ID `16214075061` (SHA-256 `761276af428ce8f2be5ffbd031207e5a6ab4fc02ff35e281b3ba644d72ba0732`) reports source rights `OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`, 44 Cargo packages, 73 copied Cargo license files, 40 unresolved Cargo items, SPDX 2.3 with 44 packages, and 76 Cargo LICENSE/NOTICE ZIP entries with 0 unsafe/nonportable names observed.

These are build/test evidence only. The independent source-rights and license dispositions are still outstanding. No actual release bundle is authorized for public distribution.

## Gates and restrictions

Still OPEN: `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, `NOTICE_ATTRIBUTION_GATE`. No approval/disposition/permission has been created. No merge, tag, publish or DONE decision has been made. Retired M6/M7/M8 refs remain deferred cleanup and do not gate progress. Local toolchain tests are not claimed; the listed results are from GitHub Actions/artifact inspection.

## Next task

Continue DEVELOPER role by polling the three remaining iOS-related jobs on exact SHA `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`: Release Core SDK PR job 147794918239, Mobile Bindings CI PR job 147793712695, and Release Core SDK push job 147794867170. Fetch all job/step conclusions and logs. When all applicable jobs succeed, recheck PR #9 and write the final developer-to-AUDITOR handoff/checkpoint for the exact SHA. On failure, batch-fix only on the same branch and PR and rerun exact-SHA CI. Do not self-audit, merge, tag, publish, or close any rights gate.
