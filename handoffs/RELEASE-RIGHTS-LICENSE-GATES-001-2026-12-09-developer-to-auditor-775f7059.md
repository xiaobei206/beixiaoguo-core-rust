# Developer-to-Auditor Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-09
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure_group_id: `RELEASE-RIGHTS-LICENSE-GATES-001`
- From role: DEVELOPER
- Next role: independent AUDITOR
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9, OPEN / DRAFT / UNMERGED
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact candidate code SHA: `775f70598db88c1ca869bd033ac11e129fdd1a13`
- Main HEAD: `8e713ab94963be450059e11098081e382c3ea08a`
- rotator-state HEAD before this checkpoint: `fa7354aa53d37c0809f004101ea1a1f1c04584a2`
- PR diff: 12 paths, +5,675 / -29; branch is 49 commits ahead of main.
- Audit disposition before this batch: ad7a9af8 P0=0, P1=1, P2=1; returned for remediation.

## 1. Developer result

The previous audit findings were addressed on the existing branch and PR:

### RGL-028 — P1 — Cargo NOTICE ZIP Win32 path alias traversal

Implemented:
- A shared deterministic portable relative-path policy in `bindings/scripts/bounded_scan.py`, imported by both the Cargo packager and Gradle collector.
- The policy rejects path components whose Windows trailing-space/dot normalization would yield empty, `.` or `..`; it also rejects Win32-invalid component characters, colon/ADS and drive forms, UNC/absolute paths, backslash separators, control characters, DOS device basenames (including COM/LPT superscript aliases), empty/dot segments and non-canonical paths.
- The explicit Cargo manifest `license_file` path now passes this validator before filesystem resolution. Nested scan paths are validated; unsafe symlinks and unsafe paths remain visible as incomplete/unresolved diagnostics.
- The copied destination-relative path is validated after prefix joining and before copying. `write_zip_entry` validates the final ZIP member name again.
- The candidate fixture adds an explicit malicious `license_file` value containing repeated `".. "` segments, a nested Win32 alias directory, and a final-joined-path case whose package-derived component ends in a dot. The packager test asserts these are reported unresolved and are absent from copied inventory/ZIP payloads.
- Shared Gradle tests also exercise Win32 reserved-name, trailing-space/dot, ADS, drive/UNC and traversal aliases.

Relevant paths/functions:
- `bindings/scripts/bounded_scan.py`: `safe_portable_relative_path`
- `bindings/scripts/package-headers-docs.sh`: `safe_declared_license_path`, nested candidate scan, destination-path validation, `write_zip_entry`
- `bindings/scripts/test-package-headers-docs.sh`: synthetic explicit manifest-path and final-join regressions
- `bindings/scripts/test-gradle-license-inventory.py`: shared Win32 alias matrix

### RGL-029 — P2 — Gradle cache symlink evidence omissions

Implemented:
- Shared bounded directory enumeration now inspects entry type without following symlinks.
- `iter_cached_archive_paths` yields a bounded omission for symlink archive files and directories rather than silently skipping them.
- The collector marks the archive scan truncated/incomplete, retains a capped path sample and count, and returns a partial/omitted status when any symlink evidence is skipped. It never follows the link.
- Regression fixture builds one ordinary cached JAR with a LICENSE, a symlinked archive with a distinct external NOTICE, and a symlinked cache directory containing another NOTICE. Assertions verify only the ordinary LICENSE is collected, neither external NOTICE is read/copied, both omissions are visible, and the status is incomplete.

Relevant paths/functions:
- `bindings/scripts/bounded_scan.py`: `bounded_sorted_scandir`
- `bindings/scripts/collect-gradle-license-inventory.py`: `iter_cached_archive_paths`, `_collect_license_texts_from_version_dir`
- `bindings/scripts/test-gradle-license-inventory.py`: `test_symlinked_cache_archives_and_directories_are_bounded_omissions`

Additional no-follow hardening was added to Gradle cache coordinate ancestors, POM reads and archive reads. This must be independently reviewed for symlink/TOCTOU boundaries, descriptor lifetime, portability and resource limits.

## 2. Candidate history and scope

The exact candidate includes five sequential commits already pushed to the existing remediation branch after the previous audited SHA:
- `556a07e90f4aa139f75dc1725030e164459a1f1d`
- `101fe89845d910382e44676607468da5964fe60e`
- `112c0c6338efe698f0ebc02c5aec544f0418abe2`
- `761a4f206540b1ddbbe856f83714ed56aeff893e`
- `775f70598db88c1ca869bd033ac11e129fdd1a13`

This is the existing remote history; no rebase, force-push, new branch or new PR was made in this execution. Review the complete PR diff from main and the complete change range from the previously audited SHA. No Rust production crate, Go baseline, KEEP, fixture set, `docs/PARITY_MATRIX.md` or `docs/PARITY_ACCEPTANCE.md` is changed by the PR. The current PR change set is limited to the Release workflow, release scanners/package generators, their synthetic tests and `docs/RELEASE_RIGHTS_INVENTORY.md`.

## 3. Exact-head CI

Every listed run was fetched from GitHub and its `head_sha` equals `775f70598db88c1ca869bd033ac11e129fdd1a13`. Required jobs and all their steps show completed/success:

| Workflow / event | Run | Jobs | Result |
|---|---:|---|---|
| Rust Fast CI / PR | 48220775107 | 148020079346 | SUCCESS |
| Release Core SDK / PR | 48220775104 | verify 148020078862; iOS 148021325287; Android 148021325291; freeze 148023283293 | SUCCESS |
| Mobile Bindings CI / PR | 48220775164 | Android 148020200539; iOS 148020201038 | SUCCESS |
| Release Core SDK / branch push | 48220766957 | verify 148020048398; Android 148021042047; iOS 148021042142; freeze 148022929056 | SUCCESS |

The PR publish guard job 148020081272 and branch-push non-tag guard job 148020050265 were skipped by the intended non-publishing guards. No exact-candidate CI failure was observed.

## 4. Independently downloaded candidate bundle verification

Both current exact-SHA `release-candidate-bundle` artifacts were downloaded and inspected locally:

- PR run 48220775104, artifact 16245652037: 36,569,856 bytes; outer SHA-256 `519638f0305f4ea9fa39faf923486d576d2067f4591d61a09e0dc95103755c7e`.
- Branch-push run 48220766957, artifact 16245985697: 36,569,841 bytes; outer SHA-256 `f61691b74074370ec6237a13d7979eaa04b5553d362cb6285cbbd951b2efecb8`.

For both:
- Outer ZIP integrity passed; 21 unique entries = 20 payloads + `SHA256SUMS.txt`.
- Manifest path set exactly matched the 20 payloads; all 20 payload SHA-256 values recomputed successfully.
- Nested AAR (12 entries), XCFramework ZIP (12), SDK docs ZIP (8), Cargo notices ZIP (76), and Android component-license ZIP (74) all passed ZIP integrity.
- Both package metadata and provenance bind to source SHA `775f70598db88c1ca869bd033ac11e129fdd1a13` and the corresponding run ID.
- PR bundle provenance is `pull_request` / `refs/pull/9/merge`; push bundle provenance is the branch-push event.
- Both are non-publishing candidate bundles, not authorized public Release assets.

## 5. Rights / publication gates remain open

All four external gates remain OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

RGL-001 upstream source reuse/redistribution rights, RGL-002 fixture provenance/redistribution rights and RGL-004 build-tool license/NOTICE disposition remain open. The required approval/disposition files are absent from main. Current `main` branch metadata reports `protected=false`; the protection-detail endpoint returns 403 to this integration. Do not weaken the fail-closed publish guard or create approval/disposition records. No merge, tag, publication or DONE is authorized.

## 6. Environment and next action

- Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this Rotator environment; all reported build/test results above are GitHub CI evidence. No local toolchain command is claimed.
- Counters preserved without reset: `root_attempt_count=222`, `strategy_switch_count=36`, `infra_failure_count=3`; no new infrastructure or exact-candidate CI failure occurred in this Developer pass.
- Branch cleanup for retired merged M6/M7/M8 refs remains deferred and is not a gate.
- No background worker is running.

**AUDITOR:** independently inspect the complete diff and exact SHA `775f70598db88c1ca869bd033ac11e129fdd1a13`, specifically verify both returned findings and all retained scanner/resource/security controls, then report P0/P1/P2 with evidence. Do not modify production code/tests or merge. P0/P1 must return to DEVELOPER as one batch. Keep PR #9 OPEN/DRAFT and all rights/license gates OPEN.
