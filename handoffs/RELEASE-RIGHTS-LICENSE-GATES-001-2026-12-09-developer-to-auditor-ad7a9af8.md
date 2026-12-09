# Developer-to-Auditor Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-09T02:09:22Z
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure_group_id: RELEASE-RIGHTS-LICENSE-GATES-001
- From role: DEVELOPER
- Next role: independent AUDITOR
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9, OPEN / DRAFT / UNMERGED
- Base: `main` at 8e713ab94963be450059e11098081e382c3ea08a
- Exact candidate code SHA: ad7a9af8e6c85a78bf806df840a542dff89fca9a
- Candidate diff against base: 12 files, 44 commits ahead, +5,125 / -29
- rotator-state HEAD before this handoff checkpoint: 867bb1fe2546b8a6c86391cd7d120c78f78fd385

## 1. Live branch / PR reconciliation

The live GitHub branch ref and PR API both report candidate head `ad7a9af8e6c85a78bf806df840a542dff89fca9a`, base `8e713ab94963be450059e11098081e382c3ea08a`, PR #9 OPEN/DRAFT and not merged. The PR description still contains stale narrative text naming `579d8a113f3002dbd2dc1f766ab3339e81d212be` as its current head. That body text is not authoritative; use the live branch ref, PR `head.sha`, exact-head workflow runs and exact candidate artifacts.

The only open PR found is #9. Permanent refs are `main` and `rotator-state`; `rotator/release-pipeline-gates-20261208` is the sole active release-remediation branch. M6/M7/M8 PRs #6/#7/#8 are closed/merged and their retained refs are historical/retired. Cleanup remains `CLEANUP_DEFERRED` and is not a gate. No second active Milestone branch or internal slice branch was created.

Changed paths in the complete PR diff:
1. `.github/workflows/release.yml`
2. `bindings/scripts/bounded_scan.py`
3. `bindings/scripts/collect-gradle-license-inventory.py`
4. `bindings/scripts/package-headers-docs.sh`
5. `bindings/scripts/requirements-spdx-validation.txt`
6. `bindings/scripts/spdx_sbom.py`
7. `bindings/scripts/test-gradle-license-inventory.py`
8. `bindings/scripts/test-package-headers-docs.sh`
9. `bindings/scripts/test-release-authorization.py`
10. `bindings/scripts/test-spdx-sbom.py`
11. `bindings/scripts/validate-release-authorization.py`
12. `docs/RELEASE_RIGHTS_INVENTORY.md`

No production Rust crate, API contract, fixture or KEEP file is changed in this PR diff. The most recent Developer remediation commit changes four files: the Gradle inventory collector and tests, plus the SDK package generator and tests.

## 2. Remediation batch handed to the Auditor

Previous exact-SHA audit: `7a140e176c15d15cd770862b0c43eea859711f0a`, report `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-7a140e1.md`, report blob SHA `86e72261bd9a0ea57fed8bf25963bb040aaabadc`. That audit returned P0=0, P1=1, P2=1:
- RGL-026 (P1): Windows path normalization aliases in the Android license evidence ZIP.
- RGL-027 (P2): omitted non-excluded Cargo symlink directories not consistently marked incomplete.

The current candidate implements the requested remediation in the same branch/PR:
- RGL-026: rejects Windows trailing-space/dot aliases, invalid portable path components and reserved device names; validates the final joined outer ZIP member path; adds synthetic malformed-path archive cases, including trailing-dot/space aliases and joined-root aliases.
- RGL-027: never follows symlink directories; marks non-excluded symlink directories as collection-incomplete and records the omitted path; adds a synthetic root-LICENSE plus vendor-symlink-to-external-NOTICE case proving the external content is not copied.
- Existing resource caps, prior KEEP scope and previously added regression tests were retained according to the Developer diff checkpoint.

These are Developer implementation statements only, not independent audit conclusions. The new candidate's P0/P1/P2 counts remain UNKNOWN until the Auditor examines the exact `ad7a9af8e6c85a78bf806df840a542dff89fca9a` diff and blobs.

## 3. Exact-head CI evidence

All four run heads were checked against `ad7a9af8e6c85a78bf806df840a542dff89fca9a`; every required job/step completed successfully. The only skips are the expected non-publishing guards.

| Workflow | Run | Required jobs | Result |
|---|---:|---|---|
| Rust Fast CI (PR) | 48209383827 | job 147981431019 | SUCCESS; release panic/unsafe policy, format, Clippy, build, test, M8 fixture/package contract and dependency advisory steps passed |
| Release Core SDK (PR) | 48209383696 | verify 147981430667; iOS 147982429829; Android 147982429883; freeze 147983912108 | SUCCESS; publish-only guard 147981433054 skipped by expected PR guard |
| Mobile Bindings CI (PR) | 48209383657 | Android 147981429908; iOS 147981429515 | SUCCESS; Android emulator/minified Release smoke and iOS 15 framework plus simulator ABI/client-lifecycle smoke completed |
| Release Core SDK (branch push) | 48209377225 | verify 147981408098; Android 147982617493; iOS 147982617640; freeze 147984386117 | SUCCESS; publish-only guard 147981410419 skipped by expected non-tag branch-push guard |

No failed job or step was observed on this exact candidate SHA. The combined legacy commit-status contexts were empty; the required evidence is the exact-head Actions run/job/step result above.

## 4. Exact-SHA candidate bundle verification

Both artifacts were downloaded from their exact candidate runs and checked locally.

**PR bundle**
- Run: 48209383696
- Artifact ID: 16239903064
- Size: 36,570,041 bytes
- GitHub artifact digest and recomputed outer SHA-256: `8c0c99898f62a289c05def254832edeb988ddf56e3a86b564b4693ae64c1b0f2`
- Provenance: source SHA `ad7a9af8e6c85a78bf806df840a542dff89fca9a`, run ID 48209383696, event `pull_request`, ref `refs/pull/9/merge`; package metadata source SHA matches. Its merge ref build SHA is `836786c1eaaa8c3013806330dfac371c23c13d1e`, distinct from the source SHA as expected for a PR merge ref.

**Branch-push bundle**
- Run: 48209377225
- Artifact ID: 16239843297
- Size: 36,570,004 bytes
- GitHub artifact digest and recomputed outer SHA-256: `ab1cb88085361279aed6ae4a2ac4d74a8b89656a6690997bb29d9d79c7dff2e4`
- Provenance: source SHA `ad7a9af8e6c85a78bf806df840a542dff89fca9a`, run ID 48209377225, event `push`, ref `refs/heads/rotator/release-pipeline-gates-20261208`, build SHA `ad7a9af8e6c85a78bf806df840a542dff89fca9a`.

For both bundles: outer ZIP integrity passed; 21 entries consist of exactly 20 payloads plus `SHA256SUMS.txt`; manifest contains 20 unique paths exactly matching the payload set; all 20 payload SHA-256 values recomputed successfully; no duplicate outer paths. Nested archives passed integrity and duplicate-path checks: Android AAR (12 entries), iOS XCFramework ZIP (12), SDK docs ZIP (8), third-party notices ZIP (76), Android component license ZIP (74).

Both bundles are non-publishing CI evidence, not publishable release assets or independent legal approval.

## 5. Remaining rights / publication gates

The generated evidence is not a legal disposition. The Android component inventory reports 182 rows across 168 resolved Gradle coordinates, 73 copied license/NOTICE texts, 15 `NOASSERTION` rows, 112 resolved modules without copied license text, and all 5 expected Android SDK package metadata files. The generated review status remains `OPEN_PENDING_INDEPENDENT_REVIEW`. The Cargo package inventory covers 44 packages and preserves unresolved scan/metadata items rather than self-approving them.

The four external gates remain OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Retained external findings remain: RGL-001 upstream source reuse/redistribution rights (P1 open), RGL-002 fixture provenance/redistribution rights (P1 open), and RGL-004 build-tool license/NOTICE disposition (P2 open). On `main`, `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json` were not found (404). The main branch-protection API request in this execution returned 403 `Resource not accessible by integration`; this handoff does not treat that denied read as proof of protection. The previous Auditor checkpoint recorded an unprotected-publication-configuration blocker; re-check with an appropriately authorized source and keep publication fail-closed.

No approval or disposition record was created. No gate was closed. No merge, tag, Release, publication or DONE status is authorized.

## 6. Tooling / counters / next Auditor task

Local Rust/Cargo/Gradle/Xcode toolchains were unavailable in this execution environment; no local cargo command is claimed. CI is the recorded build/test evidence. No infrastructure failure or new candidate CI failure was observed; preserve the latest counters without reset:
- `root_attempt_count=222`
- `strategy_switch_count=36`
- `infra_failure_count=3`
- `same_root_failure_streak=0`
- `failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001`

Next role is independent AUDITOR. Re-fetch live main, rotator-state, candidate branch and PR #9 before review. Audit the complete exact-SHA `ad7a9af8e6c85a78bf806df840a542dff89fca9a` diff, all changed blob contents and the exact run/job/step evidence. Independently re-test RGL-026 and RGL-027; re-check prior RGL-011 through RGL-025 remediations, the complete release build/publish authorization boundary, path/resource/symlink protections, SPDX 2.3 validation, package manifest/headers/docs, dependency/toolchain provenance, all KEEP and the unresolved license/NOTICE evidence. Report each current P0/P1/P2 with ID, path/line, evidence, impact, reproduction and closure criteria. If P0/P1 exists, return one remediation batch to DEVELOPER on this same branch/PR. If none, transition to the separate REVIEWER only after all required acceptance evidence is complete.

Keep all four rights/license gates OPEN. Do not merge, tag, publish, create approval/disposition records, close gates or mark DONE.