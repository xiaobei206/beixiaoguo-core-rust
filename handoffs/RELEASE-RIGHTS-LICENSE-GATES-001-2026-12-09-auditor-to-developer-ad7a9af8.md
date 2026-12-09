# Auditor-to-Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-09
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure_group_id: RELEASE-RIGHTS-LICENSE-GATES-001
- From role: AUDITOR
- Next role: DEVELOPER
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9, OPEN / DRAFT / UNMERGED
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact reviewed code SHA: `ad7a9af8e6c85a78bf806df840a542dff89fca9a`
- Main HEAD: `8e713ab94963be450059e11098081e382c3ea08a`
- rotator-state parent HEAD: `f07c08a8682723396a499943cc156e9cd62940aa`
- Audit disposition: P0=0, P1=1, P2=1; remediation required.

## 1. Live status and evidence

The live candidate branch and PR #9 both point to `ad7a9af8e6c85a78bf806df840a542dff89fca9a`; base is `8e713ab94963be450059e11098081e382c3ea08a`. PR #9 is the only open PR. Existing M6/M7/M8 refs are historical/retired. Do not create another branch or PR. Do not merge or change PR #9 out of Draft.

Exact candidate CI:
- Rust Fast CI PR run 48209383827 — SUCCESS; job 147981431019.
- Release Core SDK PR run 48209383696 — SUCCESS; verify 147981430667, iOS 147982429829, Android 147982429883, freeze 147983912108; expected publish guard 147981433054 skipped.
- Mobile Bindings CI PR run 48209383657 — SUCCESS; Android 147981429908, iOS 147981429515.
- Release Core SDK push run 48209377225 — SUCCESS; verify 147981408098, Android 147982617493, iOS 147982617640, freeze 147984386117; expected non-tag publish guard 147981410419 skipped.

Both exact-sha candidate artifacts were downloaded and verified:
- PR artifact 16239903064, 36,570,041 bytes, SHA-256 `8c0c99898f62a289c05def254832edeb988ddf56e3a86b564b4693ae64c1b0f2`.
- Push artifact 16239843297, 36,570,004 bytes, SHA-256 `ab1cb88085361279aed6ae4a2ac4d74a8b89656a6690997bb29d9d79c7dff2e4`.
Both have exactly 20 payload entries plus SHA256SUMS; all payload and nested archive integrity/hash checks pass. These are non-publishing CI bundles only.

## 2. Remediation batch

### RGL-028 — P1 — Cargo NOTICE ZIP Win32 path traversal alias

Fix the portable path boundary in `bindings/scripts/package-headers-docs.sh`:
- `safe_portable_relative_path` currently accepts components ending in spaces/dots, including `".. "`.
- `safe_declared_license_path` does not apply the same portable path validator; a malicious explicit `license-file` path with repeated `".. "` components can pass POSIX containment on Linux.
- `write_zip_entry` uses the weak same predicate and does not independently reject the final unsafe ZIP member name.
- A crafted path such as `.. /.. /.. /.. /LICENSE` can become parent-directory components under Win32 trailing-space normalization and escape the extraction directory.

Required:
1. Share one strict portable member validator with the Gradle collector (or rigorously keep both implementations equivalent).
2. Reject Windows-trimmed empty/dot/dot-dot components, invalid Win32 chars, drive/UNC/ADS forms and reserved device names.
3. Validate explicit Cargo `license-file` paths, nested scan paths, destination paths and final joined ZIP member paths.
4. Never copy an unsafe explicit candidate even if the nested scan separately marks collection incomplete.
5. Preserve an unresolved/incomplete diagnostic on omission.
6. Add synthetic tests for the explicit `license-file` alias bypass, repeated trailing-space parent aliases, nested scanner paths and final ZIP path validation; test real Windows extraction or deterministic Win32 normalization behavior.

### RGL-029 — P2 — Gradle cache symlink omission is invisible

In `bindings/scripts/collect-gradle-license-inventory.py:398-443`, `iter_cached_archive_paths` silently skips symlink archive files/directories. Do not follow them, but emit a bounded omission record and mark the archive scan incomplete so the collector cannot return a fully copied status when another ordinary archive contributed some text. Add a synthetic regular-JAR LICENSE plus symlinked-archive NOTICE regression.

## 3. Findings confirmed closed

- RGL-026 is remediated: hardened Gradle archive member validation, final joined-path revalidation and tests at `test-gradle-license-inventory.py:165-223`.
- RGL-027 is remediated: non-excluded Cargo symlink directories are not followed and are marked incomplete with a diagnostic; external NOTICE fixture asserts no copying at `test-package-headers-docs.sh:103-107,215-245`.

Preserve both fixes and all prior RGL-011 through RGL-025 controls, resource caps, fail-closed release authorization, SPDX checks, exact artifact binding and all KEEP requirements.

## 4. External gates and constraints

Keep all four external gates OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

RGL-001 upstream source rights, RGL-002 fixture provenance/rights and RGL-004 build-tool license/NOTICE remain open. The required maintainer rights approval and independent license disposition files are absent on main. A current `/branches/main` response says `protected=false` / `protection.enabled=false`; the protected-main publishing guard will therefore reject release. Do not weaken that guard or create approval/disposition records.

Keep PR #9 OPEN / DRAFT. Do not create a new branch/PR, do not force-push, do not merge, tag or publish. Use the same branch and PR; after the single remediation batch, update to a new exact SHA, run all required CI for that SHA, and hand it to AUDITOR. Do not cite old SHA CI/artifacts as proof for changed code.

Counters are preserved: root_attempt_count=222, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0.
