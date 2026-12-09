# Developer-to-Auditor Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded UTC: 2026-12-09T02:54:13Z
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- From role: DEVELOPER
- Next role: independent AUDITOR
- Active candidate branch: `rotator/release-pipeline-gates-20261208`
- PR #9: OPEN / DRAFT / UNMERGED
- Base `main` SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact candidate code SHA: `101fe89845d910382e44676607468da5964fe60e`
- Current `rotator-state` parent: `b9fe3cf21c23207ec23c4a42e74b227134884f3f`
- PR diff: 12 files, +5,294 / -29, 46 commits.
- Disposition: developer remediation batch and exact-SHA CI/artifact verification complete; independent audit required. No merge or release authorization.

## 1. Live GitHub reconciliation

Immediately before this handoff, live refs and PR API confirmed:

- `main`: `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state`: `b9fe3cf21c23207ec23c4a42e74b227134884f3f`.
- Active release candidate branch: `101fe89845d910382e44676607468da5964fe60e`.
- PR #9 remains OPEN / DRAFT / unmerged, base SHA as above, head SHA exactly `101fe89845d910382e44676607468da5964fe60e`.
- PR #9 is the only open PR. M6/M7/M8 refs are historical/retired; cleanup remains deferred and is not a gate.
- PR body contains stale candidate text; the live PR API head and branch ref above are authoritative.
- The 12-file PR diff is confined to release workflow, release validation/packaging/evidence scripts and `docs/RELEASE_RIGHTS_INVENTORY.md`. It does not modify Rust production crates, Go baseline, Fixtures, KEEP rows, `docs/PARITY_MATRIX.md`, or `docs/PARITY_ACCEPTANCE.md`.

Candidate remediation commits:
- `556a07e90f4aa139f75dc1725030e164459a1f1d` — `fix(release): close Cargo ZIP and Gradle symlink audit findings`.
- `101fe89845d910382e44676607468da5964fe60e` — `fix(release): correct bounded symlink scan diagnostics`.

Remediation code paths:
- `bindings/scripts/bounded_scan.py`
- `bindings/scripts/package-headers-docs.sh`
- `bindings/scripts/test-package-headers-docs.sh`
- `bindings/scripts/collect-gradle-license-inventory.py`
- `bindings/scripts/test-gradle-license-inventory.py`

## 2. Developer remediation summary — RGL-028 / RGL-029

This section records implementation and CI evidence only; it is not an independent closure decision.

### RGL-028 — prior P1 — Cargo NOTICE ZIP Win32 path alias

The Cargo packager now imports the shared `safe_portable_relative_path` policy from `bounded_scan.py`, the same portable POSIX/Win32 path policy used by the Gradle collector. The validator rejects non-canonical paths, backslashes, absolute paths, empty/dot/dot-dot segments, control characters, trailing ASCII spaces/dots, Win32-invalid component characters, drive/ADS forms through colon rejection, and reserved DOS device basenames including COM/LPT aliases.

The packager applies that policy to explicit Cargo manifest `license_file` values, nested scanner directory/file paths, copied destination-relative paths, and final ZIP member names. Unsafe declared candidates are not copied; rejection remains an unresolved/incomplete inventory diagnostic. Final ZIP member creation revalidates the exact archive path.

Synthetic regression coverage includes the explicit manifest bypass using repeated components named `".. "` in `.. /.. /.. /.. /LICENSE`, nested scan cases, final destination join validation, and negative assertions that rejected content does not appear in the output ZIP. The deterministic shared Win32-normalization policy is exercised on the Linux CI runner; no native Windows extraction test is claimed.

Developer disposition: implementation present and applicable CI tests green; **pending fresh independent AUDITOR re-review**.

### RGL-029 — prior P2 — Gradle cached symlink omissions

The Gradle cache enumerator does not follow symlink files/directories. Instead, it emits bounded omission evidence for each observed symlink; the collector tracks the omission count and capped path samples and sets archive-scan completeness false. A scan that copied an ordinary archive's LICENSE text but skipped a symlinked archive or cache directory therefore reports a partial/incomplete status rather than an unqualified copied status.

A synthetic regression includes an ordinary JAR LICENSE plus a symlinked archive containing a distinct NOTICE and a symlinked cache directory. It asserts that neither external NOTICE is followed/copied, the regular LICENSE remains, the result is explicitly incomplete, omission paths/count are retained, and independent disposition remains required.

Developer disposition: implementation present and applicable CI tests green; **pending fresh independent AUDITOR re-review**.

### Preserved prior findings and controls

The previous independent report on SHA `ad7a9af8e6c85a78bf806df840a542dff89fca9a` recorded RGL-026 and RGL-027 as remediated and RGL-028/RGL-029 as open. This batch preserves the prior RGL-026/RGL-027 code and regression tests. No prior tests, KEEP entries, resource limits, error assertions, package-verification or fail-closed publication checks were intentionally removed or weakened in the developer diff. The AUDITOR must independently verify these claims against the full current diff and exact candidate.

## 3. Exact-candidate CI — SHA `101fe89845d910382e44676607468da5964fe60e`

All required workflow runs below were independently re-read from GitHub. Their `head_sha` matches the exact candidate code SHA.

| Workflow / event | Run ID | Required job IDs | Result |
|---|---:|---|---|
| Rust Fast CI / pull_request | `48215717805` | `147981431019` | COMPLETED / SUCCESS |
| Mobile Bindings CI / pull_request | `48215717779` | Android `148002998840`; iOS `148002999394` | COMPLETED / SUCCESS |
| Release Core SDK / pull_request | `48215717953` | verify `148002874064`; Android `148004110074`; iOS `148004110156`; freeze `148005905280` | COMPLETED / SUCCESS |
| Release Core SDK / branch push | `48215709683` | verify `148002846305`; Android `148003656147`; iOS `148003656248`; freeze `148005513619` | COMPLETED / SUCCESS |

Expected non-publishing skips:
- PR publish guard job `148002876371`: SKIPPED by pull-request guard.
- Branch-push publish guard job `148002847652`: SKIPPED by non-tag branch-push guard.
- Rust Fast CI M0 seed reporting and immutable-release-input checks in branch/PR verification contexts were skipped as expected. These are not failed required checks and do not authorize publishing.

Exact job/step reads confirmed:
- Rust Fast CI: release panic/unsafe policy, Format, Clippy, Build, Test, M8 fixture/package contract verifier, dependency license/advisory checks all SUCCESS.
- Mobile Android: generated-header checks, native/M8 fixture tests, AAR build/inspection, emulator and minified Release AAR smoke, artifact upload all SUCCESS.
- Mobile iOS: generated-header checks, native/M8 fixture tests, iOS 15 device/simulator XCFramework build, simulator ABI/client lifecycle smoke, artifact upload all SUCCESS.
- Release Core SDK verify (PR and push): Format, Clippy, locked workspace build/test, `parity-cli verify-m1` through `verify-m8`, dependency advisories/bans/licenses/sources, C header/ABI, SPDX validation, package-generator tests, Gradle inventory tests, fail-closed release authorization tests, docs/SBOM/evidence generation, artifact upload all SUCCESS.
- Both Release Android jobs: AAR build/inspection, Android tool/dependency inventory, Gradle/Maven license-evidence collection, artifact upload all SUCCESS.
- Both Release iOS jobs: iOS 15 device/simulator XCFramework build, Apple toolchain inventory, artifact upload all SUCCESS.
- Both freeze jobs: bind immutable bundle to exact source/build run, validate package outputs and calculate exact asset SHA-256, upload bundle all SUCCESS.

No exact-head CI failure or infrastructure failure was observed. Counters are preserved, not reset. Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this Rotator environment; no local command execution is claimed.

## 4. Independent downloaded candidate bundle verification

Both exact-SHA non-publishing candidate bundles were downloaded and independently inspected from raw ZIP bytes. GitHub's artifact digest was compared with the recomputed outer SHA-256. For each bundle, outer ZIP integrity passed; there were exactly 21 entries (20 payloads plus `SHA256SUMS.txt`), no duplicate paths, the manifest path set exactly matched the payload set, and all 20 payload SHA-256 values recomputed successfully. Nested archive integrity and path checks passed.

### PR-run bundle

- Run: `48215717953`; artifact: `16243995554` (`release-candidate-bundle`).
- Size: 36,570,055 bytes.
- GitHub digest and recomputed outer SHA-256: `1d58591d22513459ff245b5adf7d8c328447169d844bc99e422668b3dec14bc7`.
- Provenance: `source_sha=101fe89845d910382e44676607468da5964fe60e`; `build_run_id=48215717953`; `build_event=pull_request`; `build_ref=refs/pull/9/merge`; PR merge-build SHA `8b9aee8e7632db902d3c15a44d7a3833da410bac`.
- Nested archives: Android AAR 12 members; XCFramework ZIP 12; SDK docs ZIP 8; Cargo notices ZIP 76; Android component-license ZIP 74. All passed integrity checks.

### Branch-push bundle

- Run: `48215709683`; artifact: `16242847522` (`release-candidate-bundle`).
- Size: 36,570,023 bytes.
- GitHub digest and recomputed outer SHA-256: `6486b073d7dd2aace07b26c20e29e3bee6e362354a032b40ab4406d4dc8bd2d3`.
- Provenance: `source_sha=101fe89845d910382e44676607468da5964fe60e`; `build_run_id=48215709683`; `build_event=push`; `build_ref=refs/heads/rotator/release-pipeline-gates-20261208`; build SHA equals candidate code SHA.
- Nested archives: Android AAR 12 members; XCFramework ZIP 12; SDK docs ZIP 8; Cargo notices ZIP 76; Android component-license ZIP 74. All passed integrity checks.

The AAR, SDK docs ZIP and Android component-license ZIP payload bytes are identical across PR and push bundles. The XCFramework ZIP member contents are identical but ZIP entry timestamps differ between the two runs. The SPDX SBOM differs only in its generated `created` timestamp; the Cargo NOTICE archive differs only in the generated UTC line in `THIRD_PARTY_LICENSES_AND_NOTICES.md`. These run-time timestamp deltas explain the affected payload digest differences; each artifact still independently matches its own manifest. The AUDITOR should note these reproducibility observations, not conflate them with payload-hash failures.

Package evidence still deliberately contains open review obligations:
- Cargo: 44 packages, 73 copied license files, 40 unresolved Cargo license-scan items.
- Gradle: 168 resolved coordinates, 182 inventory rows, 73 cached license/NOTICE texts copied, 15 rows with NOASSERTION metadata, 112 resolved modules without copied license text, 5/5 expected Android SDK packages found; unresolved items include host-tool terms and bounded archive-scan omissions.
- `source_rights_status=OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`.
Neither machine-generated inventory nor successful CI self-approves missing license/NOTICE material.

## 5. Independent audit scope requested

The independent AUDITOR must start from live GitHub facts again and audit exact SHA `101fe89845d910382e44676607468da5964fe60e`, not the previous SHA `ad7a9af8...`. Required scope:

1. Read the complete live PR #9 diff, exact base/head refs, every changed script/workflow/document, the current code and test blobs, all KEEPs and shared resource/security boundaries.
2. Re-review RGL-028: shared portable validator semantics, Win32 aliases/device names/invalid characters, explicit manifest `license_file` path boundary, symlink/containment behavior, destination/final ZIP path checks, synthetic evidence and the no-copy/incomplete invariant.
3. Re-review RGL-029: symlink file/directory enumeration, no-follow guarantee, bounded omission count/sample semantics, incomplete status propagation in the presence of other collected texts, and synthetic positive/negative controls.
4. Recheck that RGL-026/RGL-027 and prior RGL-011 through RGL-025 controls, caps, tests and fail-closed release guards remain intact.
5. Verify all exact-head CI jobs and both candidate bundle digests/provenance/manifests/nested archives from GitHub. Inspect the generated timestamp differences described above and the unresolved Cargo/Gradle inventory evidence.
6. Report P0/P1/P2 findings with ID, level, path/function/line, evidence, impact, reproduction and closure criteria. Do not create approval/disposition records, close legal gates, merge, tag or publish.

## 6. Rights, publication and cleanup remain blocked/deferred

All four external gates remain OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Retained external findings remain RGL-001 P1 (upstream source reuse/redistribution rights), RGL-002 P1 (fixture provenance/authorship/redistribution rights), and RGL-004 P2 (build-tool licensing and NOTICE disposition). The required source-rights approval and independent license-disposition documents are absent on `main`. Live branch data says `main.protected=false`; the separate branch-protection detail endpoint returned 403 to this integration. The publication validator's fail-closed behavior must remain intact.

No merge, tag, public Release, publication, external gate closure or DONE is authorized. PR #9 must remain DRAFT pending independent audit and later Reviewer decision. Retired M6/M7/M8 branch deletion remains `CLEANUP_DEFERRED` and is not a gate. No background worker exists.

## 7. Counters and handoff

Preserve:
- `root_attempt_count=222`
- `strategy_switch_count=36`
- `infra_failure_count=3`
- `same_root_failure_streak=0`
- `failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001`

Developer role is complete for this exact candidate. Next role: **independent AUDITOR**. The candidate remains a non-publishing review bundle, not a Release asset or legal approval.
