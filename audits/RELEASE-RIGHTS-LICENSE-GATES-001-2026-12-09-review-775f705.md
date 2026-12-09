# Independent REVIEWER Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded UTC: 2026-12-09T04:12:00Z
- Role: independent REVIEWER
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: RELEASE-RIGHTS-LICENSE-GATES-001
- Main SHA: 8e713ab94963be450059e11098081e382c3ea08a
- rotator-state parent SHA: faa0c4d8232fae2d2e0a0bdfa4cb97bdef480460
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9 — OPEN / DRAFT / UNMERGED
- PR base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Exact candidate/head SHA: 775f70598db88c1ca869bd033ac11e129fdd1a13
- Independent AUDITOR report: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-775f705.md
- Auditor report blob SHA: 62612350efeccb7fb0ed6de2658b518a94f4e226

## 1. Decision

- P0: 0
- P1: 0
- P2: 2 — RGL-031 and RGL-032.
- Decision: RETURN BOTH P2 FINDINGS TO DEVELOPER AS ONE REMEDIATION BATCH ON THE EXISTING BRANCH / PR #9.
- This is not authorization to merge, create approval/disposition records, tag, publish, or mark DONE.

The two P2 findings are not accepted as follow-ups. They affect the integrity and boundedness of the source-license evidence collectors: one can stall or consume unbounded resources while parsing Gradle POMs; the other can reopen a path after validation and copy bytes from an object that was never validated. These defects compromise the release-evidence trust boundary and must be closed before this work item can receive technical Reviewer PASS.

## 2. Fresh live-ref and lifecycle verification

- main: 8e713ab94963be450059e11098081e382c3ea08a.
- rotator-state: faa0c4d8232fae2d2e0a0bdfa4cb97bdef480460 before this Reviewer checkpoint.
- Active candidate branch: rotator/release-pipeline-gates-20261208 at 775f70598db88c1ca869bd033ac11e129fdd1a13.
- PR #9: OPEN / DRAFT / unmerged; base main@8e713ab94963be450059e11098081e382c3ea08a; head matches the branch and exact candidate SHA.
- PR #9 is the sole open PR. The branch is 49 commits ahead of main and 0 behind.
- The other release-related remote refs are historical/retired: PR #6 (M6) merged at cc506ea971d3c4599c87c7f04a8f02de94a52d37; PR #7 (M7) merged at 5bf7a6325001b95307760f2cfc32022947fa1570; PR #8 (M8) merged at 8b1805a2a188476d87bc29cfab76491b77c0c921. Continued remote-ref existence is not an active-work gate.
- Cleanup remains CLEANUP_DEFERRED. No branch was deleted, force-updated, or re-pointed.

## 3. Diff, scope and immutable baselines

A fresh PR/compare read confirms the candidate diff is 12 paths, +5,675 / -29, with 49 commits ahead and 0 behind. Changed paths:

- .github/workflows/release.yml
- bindings/scripts/bounded_scan.py
- bindings/scripts/collect-gradle-license-inventory.py
- bindings/scripts/package-headers-docs.sh
- bindings/scripts/requirements-spdx-validation.txt
- bindings/scripts/spdx_sbom.py
- bindings/scripts/test-gradle-license-inventory.py
- bindings/scripts/test-package-headers-docs.sh
- bindings/scripts/test-release-authorization.py
- bindings/scripts/test-spdx-sbom.py
- bindings/scripts/validate-release-authorization.py
- docs/RELEASE_RIGHTS_INVENTORY.md

No Rust production crate, Go baseline, KEEP, Fixture, PARITY_MATRIX.md, or PARITY_ACCEPTANCE.md is changed. Current main baseline blobs were re-read:

| Baseline | Blob SHA |
|---|---|
| docs/ROTATOR_AUTOMATION_POLICY.md | 07a1b8a0f75e8ddec729cee506679f70a8fdc1ea |
| AGENTS.md | 6c92e2aff221f6f142d807a58de44d1833a7491f |
| docs/ROADMAP.md | f253016efb6e9f028188d860b87def78e515cfff |
| docs/PARITY_MATRIX.md | 27354bd84ee3c1fc9a62dee9c0d01c86593638d |
| docs/PARITY_ACCEPTANCE.md | 03223e3330557d4bd5f27db6c3ab5c0578b57f0f |

The changed-path list confirms no KEEP or parity acceptance row was changed by this PR.

## 4. Exact-candidate CI recheck

All four workflow runs were queried directly. Each run's head_sha equals 775f70598db88c1ca869bd033ac11e129fdd1a13. All required jobs and steps are completed/success. Expected publish guards are skipped, not failed.

| Workflow / event | Run | Required jobs |
|---|---:|---|
| Rust Fast CI / PR | 48220775107 | 148020079346 SUCCESS |
| Release Core SDK / PR | 48220775104 | verify 148020078862, Android 148021325291, iOS 148021325287, freeze 148023283293 SUCCESS; publish guard 148020081272 SKIPPED by PR guard |
| Mobile Bindings CI / PR | 48220775164 | Android 148020200539, iOS 148020201038 SUCCESS |
| Release Core SDK / branch push | 48220766957 | verify 148020048398, Android 148021042047, iOS 148021042142, freeze 148022929056 SUCCESS; publish guard 148020050265 SKIPPED by non-tag push guard |

Step-level recheck covered Rust policy/Format/Clippy/Build/Test/M8 provenance and dependency checks; Release Format/Clippy/locked workspace Build/Test, M1–M8 verifiers, dependency advisories/bans/licenses/sources, C header/ABI, SPDX validation, package generator, Gradle inventory, fail-closed release authorization tests, SDK docs and SBOM; Android AAR build/license evidence/emulator smoke; iOS 15 XCFramework build/simulator ABI and lifecycle smoke; and bundle freeze/provenance/hash checks. No failed or cancelled required step was found.

The local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this execution environment; no local command execution is claimed.

## 5. Independent non-publishing bundle verification

Both exact-candidate artifacts were downloaded afresh and checked locally by this Reviewer:

| Bundle | Artifact ID | Bytes | Recomputed outer SHA-256 |
|---|---:|---:|---|
| PR candidate | 16245652037 | 36,569,856 | 519638f0305f4ea9fa39faf923486d576d2067f4591d61a09e0dc95103755c7e |
| Branch-push candidate | 16245985697 | 36,569,841 | f61691b74074370ec6237a13d7979eaa04b5553d362cb6285cbbd951b2efecb8 |

For each archive: 21 unique outer entries; exactly 20 payloads plus SHA256SUMS.txt; manifest path set matches payload set; 20/20 payload hashes pass; outer ZIP integrity passes. Nested ZIP checks pass: AAR 12 entries, XCFramework 12, SDK docs 8, Cargo notices 76, Android component-license archive 74. AAR JNI libraries include arm64-v8a and x86_64; XCFramework contains iOS device arm64 and simulator arm64/x86_64 slices.

Both release-build-provenance.txt files bind source SHA 775f70598db88c1ca869bd033ac11e129fdd1a13 to their respective PR or branch-push runs. They are non-publishing CI bundles, not a public Release. SPDX is 2.3 with 44 packages. The inventories still expose unresolved Cargo/Gradle license evidence; generated inventory is not legal approval.

## 6. Findings returned in one batch

### RGL-031 — P2 — Gradle POM size and special-file boundary

Owner: DEVELOPER. Target: RELEASE-RIGHTS-LICENSE-GATES-001, same branch and PR #9.

Live code evidence rechecked:
- bindings/scripts/collect-gradle-license-inventory.py:35-46: POM count/depth/entry caps exist, but no maximum POM file bytes or aggregate POM bytes are defined.
- bindings/scripts/collect-gradle-license-inventory.py:228-279: leaf open uses O_RDONLY | O_NOFOLLOW | O_CLOEXEC, without O_NONBLOCK; a regular-file-to-FIFO replacement after the no-follow stat can block before post-open fstat.
- bindings/scripts/collect-gradle-license-inventory.py:380-403: the opened POM is fully hashed and parsed without a byte ceiling.

Required closure in one batch:
1. Add an explicit per-POM byte ceiling; fstat the opened descriptor and reject oversized inputs before hashing or parsing.
2. Use nonblocking no-follow leaf open, retain post-open regular-file validation, and close descriptors on every error/early-return path.
3. On overflow or unsafe replacement, return bounded NOASSERTION / POM_SCAN_INCOMPLETE evidence; do not silently omit the component.
4. Add deterministic oversized/sparse POM and regular-file-to-FIFO replacement regressions, including descriptor cleanup.
5. Preserve parent-POM inheritance, RGL-030 ancestor symlink tests, current scan caps and all existing Gradle inventory tests.

### RGL-032 — P2 — Cargo license source validation/copy TOCTOU

Owner: DEVELOPER. Target: RELEASE-RIGHTS-LICENSE-GATES-001, same branch and PR #9.

Live code evidence rechecked:
- bindings/scripts/package-headers-docs.sh:198-224: declared paths are checked/resolved and stored as Path objects.
- bindings/scripts/package-headers-docs.sh:277-360: nested candidates undergo path/symlink/containment validation before being stored for later copy.
- bindings/scripts/package-headers-docs.sh:426-435: a later path stat() and shutil.copyfile(source_path, target) reopen the source, so the validated object and copied object are not the same handle.

Required closure in one batch:
1. Anchor each package root with a directory descriptor; traverse relative components using no-follow descriptor operations.
2. Open each source leaf once with no-follow/nonblocking flags and fstat that exact handle.
3. Stream from that same handle into the destination; enforce per-file and aggregate limits against bytes actually copied, not a prior pathname size.
4. Never reopen an untrusted source Path for the copy after validation.
5. Add deterministic test-hook/monkeypatch races for a symlink replacement to an external sentinel and a larger-file replacement; prove external bytes are not copied and limits cannot be bypassed.
6. Preserve static symlink, depth, portable-path, output ZIP and existing package-generator tests.

### Reviewer disposition

Both findings remain P2, not P0/P1. I am returning them rather than accepting them as follow-ups because the affected code is the release pipeline's evidence boundary and these gaps can respectively stall/unbound the collector or cause it to copy bytes from outside the validated package root. Close both in one remediation batch, keep all existing tests/limits/KEEP, push one new candidate SHA, rerun all applicable exact-head CI, verify new non-publishing bundle(s), and obtain a fresh independent AUDITOR review.

## 7. External rights/publication gates

Live main branch metadata reports protected=false. The following authorization files are absent from main (404): docs/RELEASE_RIGHTS_APPROVAL.md and docs/RELEASE_LICENSE_DISPOSITION.json. The four external gates remain OPEN:

- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

Retained external findings RGL-001, RGL-002 and RGL-004 remain open. These gates are independent from technical remediation. Do not change gate status, create legal approval/disposition records, enable branch protection, merge PR #9, create a tag, publish a Release, or mark DONE in this Reviewer action. PR #9 must remain DRAFT / unmerged.

## 8. Limits and counters

- Independent Reviewer did not modify production code, tests, Fixtures, KEEP, or parity acceptance.
- Candidate bundles are non-publishing evidence only; CI/synthetic fixtures/emulator/simulator smoke do not prove live-upstream behavior, physical-device operation, production credentials, DRM behavior, or redistribution rights.
- Preserved counters: root_attempt_count=222, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0, failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001.
- No background worker was started.
