# Independent AUDITOR Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-09
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure_group_id: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: independent AUDITOR
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9 — OPEN / DRAFT / UNMERGED
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact reviewed candidate SHA: `ad7a9af8e6c85a78bf806df840a542dff89fca9a`
- P0: **0**
- P1: **1**
- P2: **1**
- Disposition: **RETURN TO DEVELOPER FOR ONE REMEDIATION BATCH ON THE EXISTING BRANCH AND PR**

## 1. Executive result

The exact candidate CI is green and the two non-publishing candidate bundles independently verify. The previous findings RGL-026 and RGL-027 are remediated in the current code and their new regression cases are present.

A distinct P1 remains in the Cargo third-party license packaging path. The Cargo packager's portable-path predicate accepts components ending in ASCII spaces, including a component named `".. "`. On Linux this is an ordinary directory name; when the emitted ZIP is extracted through normal Win32 path handling, trailing spaces are removed and the component can become `..`. The manifest `license-file` path is validated for POSIX containment but bypasses the stronger portable-path policy. A crafted dependency can therefore cause a ZIP member to escape the selected extraction directory. This is release-package path traversal, not a legal-rights finding.

A separate P2 remains in Gradle cache evidence enumeration: symlinked archive files/directories are silently skipped without marking the license/NOTICE collection incomplete. If other ordinary archives contribute some texts, the inventory can report a complete copy while omitting evidence behind the symlink.

No production Rust code, KEEP, Go implementation, Fixture or parity acceptance baseline is modified by the candidate. No merge, approval record, tag, publication or DONE transition is authorized. Return both findings to DEVELOPER as one batch; keep PR #9 Draft.

## 2. Live GitHub reconciliation

Immediately before persisting this report, live GitHub reads showed:

- `main` HEAD: `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state` HEAD before this audit commit: `f07c08a8682723396a499943cc156e9cd62940aa`.
- Candidate branch HEAD: `ad7a9af8e6c85a78bf806df840a542dff89fca9a`.
- PR #9: OPEN / DRAFT / unmerged; base SHA `8e713ab94963be450059e11098081e382c3ea08a`; head SHA `ad7a9af8e6c85a78bf806df840a542dff89fca9a`; 12 changed files, +5,125 / -29.
- PR #9 is the only open PR returned by the repository query.
- Permanent refs are `main` and `rotator-state`. `rotator/release-pipeline-gates-20261208` is the only active release-remediation branch. Retained M6/M7/M8 refs are historical/retired; cleanup is deferred and is not a gate.
- The PR description retains stale narrative SHA text; the live branch ref and PR API `head.sha` above are authoritative.

The 12 changed paths are limited to the Release workflow, bounded scanners, Cargo/Gradle license collectors, SDK packaging, SPDX/release authorization validators and tests, plus `docs/RELEASE_RIGHTS_INVENTORY.md`. No Rust production crate, Go baseline, KEEP, Fixture, `docs/PARITY_MATRIX.md` or `docs/PARITY_ACCEPTANCE.md` is changed in the PR diff.

## 3. Exact-SHA CI and bundle evidence

All queried workflow-run heads equal `ad7a9af8e6c85a78bf806df840a542dff89fca9a`. Every required job and step completed successfully:

| Workflow / event | Run | Required jobs | Result |
|---|---:|---|---|
| Rust Fast CI / pull_request | 48209383827 | 147981431019 | SUCCESS |
| Release Core SDK / pull_request | 48209383696 | verify 147981430667; iOS 147982429829; Android 147982429883; freeze 147983912108 | SUCCESS; PR publish guard 147981433054 was expectedly skipped |
| Mobile Bindings CI / pull_request | 48209383657 | Android 147981429908; iOS 147981429515 | SUCCESS |
| Release Core SDK / push | 48209377225 | verify 147981408098; Android 147982617493; iOS 147982617640; freeze 147984386117 | SUCCESS; branch-push publish guard 147981410419 was expectedly skipped |

I independently downloaded both `release-candidate-bundle` artifacts and recomputed their outer ZIP SHA-256 values:

- PR run 48209383696, artifact 16239903064: 36,570,041 bytes; SHA-256 `8c0c99898f62a289c05def254832edeb988ddf56e3a86b564b4693ae64c1b0f2`.
- Branch-push run 48209377225, artifact 16239843297: 36,570,004 bytes; SHA-256 `ab1cb88085361279aed6ae4a2ac4d74a8b89656a6690997bb29d9d79c7dff2e4`.

For both archives: outer ZIP integrity passed; exactly 21 entries were present (20 payloads plus `SHA256SUMS.txt`); the manifest contained exactly the 20 payload paths; every payload SHA-256 recomputed successfully. Nested Android AAR (12 members), iOS XCFramework ZIP (12), SDK docs ZIP (8), third-party notices ZIP (76), and Android component-license ZIP (74) all passed ZIP integrity checks.

Both bundles' package metadata and provenance bind to source SHA `ad7a9af8e6c85a78bf806df840a542dff89fca9a`. The PR bundle provenance correctly identifies event `pull_request`, ref `refs/pull/9/merge`, and merge-build SHA `836786c1eaaa8c3013806330dfac371c23c13d1e`; the branch bundle identifies event `push` and the candidate branch. These are non-publishing CI artifacts only, not the required manually dispatched main build and not publishable assets.

Observed inventory evidence in both bundles:
- Android/Gradle: 182 rows / 168 resolved coordinates; review status `OPEN_PENDING_INDEPENDENT_REVIEW`; 128 unresolved items; 15 rows with `NOASSERTION`; 112 resolved modules without copied license/NOTICE text.
- Cargo: 44 rows; the current bundle has one row with `license_files=NOT_FOUND`, which remains visible in the generated review data.

CI green does not close the findings below or any external rights/license gate.

## 4. Previous audit findings rechecked

### RGL-026 — CLOSED / REMEDIATED

The Gradle archive-member validator now rejects Windows trailing-space and trailing-dot components, normalized empty/dot/dot-dot components, invalid Win32 filename characters, common reserved device names and the previously reported joined-root alias. The final outer ZIP member path is revalidated after joining the trusted prefix and the candidate member path.

Evidence:
- `bindings/scripts/collect-gradle-license-inventory.py:238-264`
- `bindings/scripts/collect-gradle-license-inventory.py:612-625`
- `bindings/scripts/test-gradle-license-inventory.py:165-223`

The synthetic test covers trailing-space and trailing-dot traversal variants plus a path whose package-derived prefix becomes unsafe after joining. The current implementation rejects these cases and does not copy the unsafe member.

### RGL-027 — CLOSED / REMEDIATED

The Cargo package scanner detects non-excluded symlink directories, does not follow them, marks collection incomplete and records the omitted relative path. The test combines a root LICENSE with a symlink to an external NOTICE and verifies the external NOTICE is neither copied nor represented as complete inventory evidence.

Evidence:
- `bindings/scripts/package-headers-docs.sh:309-327`
- `bindings/scripts/package-headers-docs.sh:388-399`
- `bindings/scripts/test-package-headers-docs.sh:103-107`
- `bindings/scripts/test-package-headers-docs.sh:215-245`

The prior bounded archive/resource limits, streamed member reads, fail-closed archive-read handling, component review-key identity, legacy SPDX normalization and pinned SPDX validation remain present in the inspected candidate paths. No regression to those previously reported controls was identified in this pass.

## 5. Current findings

### RGL-028 — P1 — Cargo NOTICE ZIP path policy permits Win32 parent-directory aliases

**Locations**
- `bindings/scripts/package-headers-docs.sh:161-176` — `safe_portable_relative_path`.
- `bindings/scripts/package-headers-docs.sh:179-190` — `write_zip_entry`.
- `bindings/scripts/package-headers-docs.sh:208-235` — `safe_declared_license_path`.
- `bindings/scripts/package-headers-docs.sh:272-285` — explicit Cargo `license_file` candidate insertion.
- `bindings/scripts/package-headers-docs.sh:411-427` — copying candidate paths into the package output.
- `bindings/scripts/package-headers-docs.sh:555-563` — writing the third-party NOTICE ZIP.

**Evidence**
- The current portable-path predicate rejects literal `..`, slash/backslash traversal, control characters and a drive prefix, but does not reject path components whose Win32-normalized value after `rstrip(" .")` is empty, `.` or `..`. It also does not reject all invalid Win32 component characters or reserved device-name forms.
- The same predicate is reused by `write_zip_entry`, so ZIP emission does not add a stronger final-path check.
- `safe_declared_license_path` checks POSIX path containment and symlink traversal, but does not apply the portable ZIP path predicate. On Linux a directory literally named `".. "` remains a normal in-tree component, so `Path.resolve(strict=True)` can accept it as contained.
- The nested scan can mark such a directory as non-portable, but an explicit `license-file` candidate may already have been inserted before that scan. The candidate is still copied and later passed to ZIP creation; the inventory's incomplete marker does not remove the unsafe ZIP member.
- The current predicate accepts the relative path `.. /.. /.. /.. /LICENSE` (four parent-alias components and a file). Under Windows path handling those trailing spaces are removed and the four aliases can traverse from `licenses/cargo/<package>` above the extraction root.

**Impact**
A crafted Cargo dependency package can make the published `THIRD_PARTY_LICENSES_AND_NOTICES.zip` contain a path that escapes the directory chosen by a Windows user/tool when extracting the evidence archive. This can place or overwrite a file outside the intended extraction tree. The archive is generated from third-party dependency contents, so the path is untrusted input. The defect is in the evidence/package path boundary and must be closed before this candidate can pass independent audit.

**Reproduction**
Create a synthetic registry package whose manifest declares `license-file = ".. /.. /.. /.. /LICENSE"`, with matching literal directories named `".. "` beneath the package root and a LICENSE file at the resulting path. Run the current packager on Linux and inspect `THIRD_PARTY_LICENSES_AND_NOTICES.zip`. The current POSIX containment check and path predicate accept this path; a Windows extraction test should verify that the resulting ZIP entry cannot escape the selected destination directory. This report did not execute a Windows-host extraction; the finding is based on the current source predicate, the direct predicate check and Win32 trailing-space path semantics.

**Required closure**
- Use one strict portable-path validator for both Cargo and Gradle ZIP paths.
- Reject every path component whose Windows-normalized trailing-space/dot form is empty, `.` or `..`; also reject Win32 invalid characters, drive/UNC/ADS forms and reserved device-name aliases.
- Apply the validator to explicit manifest `license-file` paths, nested scan paths, the copied destination-relative path and the final joined ZIP member name. Do not copy or archive an unsafe candidate, even if collection is already marked incomplete.
- On rejection, retain an explicit unresolved/incomplete diagnostic.
- Add a synthetic regression covering the explicit `license-file` bypass with repeated `".. "` segments, plus ordinary nested-scan cases and final joined output paths. Test Windows extraction/path normalization or an equivalent deterministic Win32 normalization simulation.
- Re-run all applicable checks on the new exact SHA and return it for a fresh independent audit.

### RGL-029 — P2 — Gradle cache symlink archives are omitted without an incomplete-evidence marker

**Locations**
- `bindings/scripts/collect-gradle-license-inventory.py:398-443` — `iter_cached_archive_paths`, specifically the silent symlink skip at lines 425-427.
- `bindings/scripts/collect-gradle-license-inventory.py:499-503` — archive-enumeration errors are the only iterator omissions propagated into `scan_truncated`.
- `bindings/scripts/collect-gradle-license-inventory.py:663-669` — a non-truncated scan with any copied text is reported as a fully copied result.

**Evidence and reproduction**
`iter_cached_archive_paths` skips any symlink entry with `continue` and does not yield an omission/error. If a normal cached archive contributes a LICENSE while a symlinked archive or symlinked cache directory contains an additional NOTICE, the NOTICE is not inspected and `scan_truncated` remains false. The collector can therefore return `LICENSE_OR_NOTICE_TEXT_COPIED_FROM_CACHED_RESOLVED_ARTIFACT` with no unresolved omission for the skipped subtree.

Reproduce with one regular cached JAR containing LICENSE and a symlinked JAR or cache directory containing a distinct NOTICE. The regular file is copied, the symlink is ignored, and the collector currently has no diagnostic for the omission.

**Impact**
The generated Gradle inventory can overstate completeness of the LICENSE/NOTICE evidence collected from resolved artifacts. The four top-level legal gates remain OPEN, but a reviewer may not know that a resolved artifact subtree was omitted.

**Required follow-up**
Do not follow symlinks. Instead, report every non-excluded symlink archive or directory as an explicit bounded scan omission, set the collection status to incomplete, retain a capped path sample/count, and add a synthetic regression where an ordinary archive and a symlinked archive both contain distinct license/NOTICE evidence. The independent Reviewer may later disposition this P2 only with an explicit owner, target Milestone and validation condition; do not mark it fixed without a new SHA.

## 6. External rights and publication gates — unchanged / OPEN

The four required gates remain OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Retained independent external blockers remain:
- RGL-001 P1 — upstream source reuse/redistribution rights.
- RGL-002 P1 — fixture provenance/authorship/redistribution rights.
- RGL-004 P2 — build-tool licensing and NOTICE disposition.

The source-rights approval file and independent license-disposition file are absent from `main`; no records were created by this audit. A fresh read of `GET /branches/main` reported `protected=false` and `protection.enabled=false`. A separate read of `/branches/main/protection` returned HTTP 403 to this integration. The branch response is direct evidence that main is currently not protected; the denied protection-detail read does not override that branch response. The publishing validator correctly rejects a main branch without the required review/admin-enforcement policy. This is an operational publication blocker, not a reason to close any technical finding or to weaken the fail-closed workflow. No branch protection setting was changed.

No approval/disposition file was created; no gate was closed; no branch protection was modified; no merge, tag, Release, publication or DONE transition is authorized.

## 7. Environment, counters and next role

- Exact candidate CI and artifacts: independently rechecked as above.
- Local Cargo/Rust/Gradle/Xcode toolchains: unavailable in this execution environment; no local Cargo/Rust/Gradle/Xcode command is claimed.
- No infrastructure failure or candidate CI failure occurred in this audit.
- Preserve counters: `root_attempt_count=222`, `strategy_switch_count=36`, `infra_failure_count=3`, `same_root_failure_streak=0`.
- `failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001` remains unchanged.
- Next role: **DEVELOPER**.
- Next task: one remediation batch on `rotator/release-pipeline-gates-20261208` / PR #9, addressing RGL-028 P1 and RGL-029 P2 while preserving RGL-026/RGL-027 and all existing caps, regression tests, KEEP scope, fail-closed publish guards, artifact binding and OPEN external rights gates. PR #9 must remain Draft. Re-run exact-head PR/push Rust/Mobile/Release workflows and independently check the new bundle. Hand the new exact code SHA to AUDITOR for re-review.
