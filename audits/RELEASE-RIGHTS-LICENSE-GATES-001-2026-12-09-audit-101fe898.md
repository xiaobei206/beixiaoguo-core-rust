# Independent AUDITOR Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-09
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure_group_id: RELEASE-RIGHTS-LICENSE-GATES-001
- Role: independent AUDITOR
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9 — OPEN / DRAFT / UNMERGED
- Base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Exact reviewed candidate SHA: 101fe89845d910382e44676607468da5964fe60e
- P0: 0
- P1: 0
- P2: 1
- Disposition: TECHNICAL P0/P1 GATES PASS; RETURN TO INDEPENDENT REVIEWER FOR RGL-030 P2 DISPOSITION. PR MUST REMAIN DRAFT.

## 1. Executive result

The candidate remediates both findings from the prior audit at their originally reported attack surfaces:

- RGL-028 (Cargo NOTICE ZIP Win32 parent-path alias) is CLOSED. Cargo and Gradle now share one strict POSIX/Win32 portable-path validator. It rejects trailing-space/dot aliases, dot/dot-dot normalization, invalid Win32 component characters, drive/UNC/ADS forms and reserved DOS device names. The same rule is applied to explicit Cargo manifest license_file paths, nested scan paths, copied destination paths and final ZIP member names. Synthetic tests cover the explicit license_file bypass, repeated ".. " segments and an unsafe final joined destination.
- RGL-029 (Gradle cache symlinks directly under a component version directory) is CLOSED for the originally reported case. Direct symlink archive files and directories are not opened or traversed; each is reported as a bounded omission, and the collection is marked incomplete. The synthetic test includes a normal archive containing LICENSE beside symlinked archive/directory entries containing distinct NOTICE evidence.
- RGL-026 and RGL-027 were rechecked and remain remediated: shared Gradle archive-path validation remains active, final joined archive paths remain checked, and Cargo nested symlink entries remain excluded with incomplete diagnostics.

One related P2 remains in the Gradle cache path boundary: symlinks in coordinate-directory ancestors (for example, the Maven group or artifact directory) bypass the new version-directory/child-entry checks. The collector can therefore traverse a directory outside the configured cache tree without recording a symlink omission. See RGL-030 below.

No P0/P1 finding remains on this exact candidate. The new P2 requires an explicit Reviewer disposition. This is a technical audit only; it does not close any source-rights, fixture-provenance, dependency-license or NOTICE gate, and it does not authorize merge, tag, Release, publication or DONE.

## 2. Live GitHub reconciliation

Immediately before persisting this report, live GitHub reads showed:

- main HEAD: 8e713ab94963be450059e11098081e382c3ea08a.
- rotator-state HEAD before this audit commit: 0b1cba4c59cc5c45bf99c0a52e9d24b3b6365a02.
- Candidate branch HEAD: 101fe89845d910382e44676607468da5964fe60e.
- PR #9: OPEN / DRAFT / unmerged; base SHA 8e713ab94963be450059e11098081e382c3ea08a; head SHA 101fe89845d910382e44676607468da5964fe60e; 46 commits; 12 changed files; +5,294 / -29.
- PR #9 is the only open PR returned by the repository query.
- Permanent refs are main and rotator-state. rotator/release-pipeline-gates-20261208 is the only active release-remediation branch. Retained M6/M7/M8 branches are historical/retired and do not block the workflow.
- The last candidate commits are 556a07e90f4aa139f75dc1725030e164459a1f1d (RGL-028/RGL-029 remediation) and 101fe89845d910382e44676607468da5964fe60e (bounded symlink diagnostic sample correction and syntax fix). The incremental 101fe898 commit changes only bindings/scripts/bounded_scan.py (formatting) and bindings/scripts/collect-gradle-license-inventory.py (the tuple comma and capped symlink sample merge); it does not alter production Rust or parity behavior.

The 12 paths in the full PR diff are:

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

The candidate remains within the Release workflow/evidence collector/SPDX/authorization validator and synthetic-test/documentation scope. No Rust production crate, Go implementation, KEEP, Fixture corpus, docs/PARITY_MATRIX.md or docs/PARITY_ACCEPTANCE.md is changed in the PR diff.

## 3. Exact-SHA CI

I independently fetched each run, job and job-step summary. Every run head equals 101fe89845d910382e44676607468da5964fe60e. All required jobs and steps completed successfully:

| Workflow / event | Run | Jobs | Result |
|---|---:|---|---|
| Rust Fast CI / pull_request | 48215717805 | 147981431019 | SUCCESS |
| Mobile Bindings CI / pull_request | 48215717779 | Android 148002998840; iOS 148002999394 | SUCCESS |
| Release Core SDK / pull_request | 48215717953 | verify 148002874064; Android 148004110074; iOS 148004110156; freeze 148005905280 | SUCCESS; publish guard 148002876371 expectedly SKIPPED |
| Release Core SDK / push | 48215709683 | verify 148002846305; Android 148003656147; iOS 148003656248; freeze 148005513619 | SUCCESS; non-tag publish guard 148002847652 expectedly SKIPPED |

The Rust Fast CI steps for release panic/unsafe policy, Format, Clippy, Build, Test, M8 fixture/package verifier and dependency license/advisory checks passed. Release verification passed workspace Format/Clippy/Build/Test, verify-m1 through verify-m8, dependency license/advisory checks, generated C ABI/header validation, SPDX validation, Cargo package generator tests, Gradle license collector tests and fail-closed authorization tests. Android AAR build/inspection and emulator/minified-AAR smoke tests passed; iOS 15 XCFramework and simulator ABI/client lifecycle smoke tests passed. Freeze jobs passed their bundle binding and asset-hash steps.

No candidate CI failure was observed. No local Rust/Cargo/Gradle/Xcode command is claimed; those local toolchains are unavailable in this execution environment.

## 4. Independent candidate-bundle verification

I downloaded both artifacts from their exact workflow runs and recomputed the outer ZIP SHA-256:

- PR run 48215717953, artifact 16243995554: 36,570,055 bytes; recomputed SHA-256 1d58591d22513459ff245b5adf7d8c328447169d844bc99e422668b3dec14bc7.
- Branch-push run 48215709683, artifact 16242847522: 36,570,023 bytes; recomputed SHA-256 6486b073d7dd2aace07b26c20e29e3bee6e362354a032b40ab4406d4dc8bd2d3.

For both archives:
- ZIP integrity passed; there are exactly 21 entries: the 20 payload files plus SHA256SUMS.txt.
- Manifest paths exactly equal the payload path set; all 20 payload SHA-256 values recomputed successfully; no duplicate top-level names were found.
- Nested archive integrity passed: XCFramework ZIP 12 entries; Cargo license/NOTICE ZIP 76 entries; Android component-license ZIP 74 entries; AAR 12 entries; SDK docs ZIP 8 entries.
- The PR and push provenance independently state source_sha 101fe89845d910382e44676607468da5964fe60e and the correct run/event/ref. The PR build records pull_request / refs/pull/9/merge and virtual build SHA 8b9aee8e7632db902d3c15a44d7a3833da410bac. The push build records push / refs/heads/rotator/release-pipeline-gates-20261208 and build SHA 101fe89845d910382e44676607468da5964fe60e.

The two CI bundles are not byte-identical, as expected for independent runs. I compared their contents: the XCFramework ZIP has the same 12 member paths and identical uncompressed member bytes, with runner-time ZIP timestamps differing; the Cargo license/NOTICE ZIP differs only in its generated inventory markdown member (the ZIP entry timestamps are normalized); generated SBOM/package metadata and toolchain/provenance evidence also carry run-time values. Each bundle independently matches its own manifest. These are non-publishing PR/push CI artifacts only; neither is the required manual main-branch build artifact and neither is publishable.

The candidate evidence reports Cargo 44 packages / 73 copied license files / 40 unresolved items, and Gradle 168 resolved coordinates / 182 inventory rows / 73 copied license/NOTICE texts / 15 NOASSERTION rows / 112 resolved rows without copied license text / 5 of 5 expected Android SDK packages found. The unresolved records remain visible; they are not legal approvals.

## 5. Prior findings rechecked

### RGL-026 — CLOSED / PRESERVED

The shared portable-path helper is now also used by Gradle's safe_archive_member_path. The Gradle collector still validates both the inner archive member and the final joined outer member path beneath its trusted prefix. The new synthetic path matrix rejects trailing spaces/dots, Windows reserved device aliases (including extensions and superscript COM/LPT forms), ADS/colon, drive-relative/absolute and UNC names. No regression to the previously audited archive size/member/read limits or streamed member-read boundary was found in the inspected candidate paths.

### RGL-027 — CLOSED / PRESERVED

Cargo nested license scanning still rejects and records non-excluded symlink directories and symlink license/NOTICE files without following or copying them. The existing synthetic test still asserts the external NOTICE content is neither copied nor present in the resulting ZIP. The bounded depth, entry, per-package file, per-file and aggregate-byte caps remain in place.

### RGL-028 — CLOSED

The shared validator in bindings/scripts/bounded_scan.py is the single POSIX/Win32 path policy for Cargo and Gradle. It rejects components whose Win32 trailing-space/dot normalization changes the component, empty/dot/dot-dot aliases, invalid Win32 characters, drive/UNC/ADS syntax and reserved device basenames. Cargo's safe_declared_license_path validates the explicit manifest path before resolving it; the nested scan validates discovered paths; the copy loop validates both relative source and final destination-relative ZIP path; write_zip_entry validates the final member name again.

The synthetic Cargo regression adds four ".. " directory aliases and an explicit manifest license_file value using the corresponding parent-alias sequence. The inventory reports NOT_FOUND/incomplete and the unsafe file is absent from the ZIP. A separate final-joined-path fixture with a trailing-dot version also remains omitted. The shared path-policy unit cases provide deterministic Win32 alias validation; no actual Windows-host extraction run is claimed.

### RGL-029 — CLOSED FOR THE REPORTED IN-VERSION-DIRECTORY CASE

iter_cached_archive_paths now reports symlink archive files and directories encountered below the coordinate version directory, does not traverse/open them, and collect_license_texts marks the component scan incomplete with capped path samples and an omission count. The regression combines a regular archive with LICENSE and symlink archive/directory targets containing distinct NOTICE text; the regular license is retained, external NOTICE is not read, the omission paths/count appear, and the result status is incomplete. The candidate's incremental 101fe898 patch fixes the sample cap so symlink paths do not exceed the configured sample budget (apart from the explicit summary record).

## 6. Current finding

### RGL-030 — P2 — Gradle coordinate-ancestor symlinks bypass cache symlink omission detection

**Locations**
- bindings/scripts/collect-gradle-license-inventory.py:123-125 — coordinate_cache_dir constructs cache_root/group/artifact/version without checking coordinate path components.
- bindings/scripts/collect-gradle-license-inventory.py:132-144 — find_pom checks only version_dir.is_dir() before scanning; it does not reject or report symlinked group/artifact ancestors.
- bindings/scripts/collect-gradle-license-inventory.py:455-460 — collect_license_texts similarly checks is_dir() only.
- bindings/scripts/collect-gradle-license-inventory.py:377-397 — iter_cached_archive_paths checks version_dir.is_symlink() (the final component) and entries beneath it, but not the lexical ancestors leading to version_dir.
- bindings/scripts/collect-gradle-license-inventory.py:486-495 — no omission is received when the symlink is above version_dir, so scan_truncated stays false.

**Evidence / reproduction**

coordinate_cache_dir returns cache_root / group / artifact / version. A symlink in an ancestor component such as cache_root/group or cache_root/group/artifact makes the final version_dir path resolve through that symlink. In this case version_dir.is_symlink() is false even though an ancestor is a symlink; version_dir.is_dir() is true. os.scandir/version_dir traversal then follows the ancestor and enumerates the target tree. find_pom has the same unchecked coordinate path.

I reproduced the filesystem shape with a temporary Gradle-cache directory: cache_root/com.example was a symlink to an external directory containing demo-lib/1.2.3/hash-a/demo-lib-1.2.3.jar and a POM. The resulting version_dir reported is_symlink=False, is_dir=True, and enumeration reached hash-a/the JAR through the symlink. This demonstrates the gap in the current path check; it does not claim that a Windows runner or the actual collector script was executed locally.

**Impact**

The collector's documented “Symlinks are never followed” boundary is incomplete. A symlinked coordinate ancestor can cause POM and archive enumeration to read outside the configured cache tree without an omission record. The output can attribute external files to a resolved Gradle coordinate and, where all reachable entries appear ordinary beneath the final version_dir, report a copied-evidence status without making the ancestor symlink visible. This weakens the provenance/completeness evidence that the license/NOTICE gate relies on. The four external gates remain OPEN, so this report does not infer an approved or published artifact.

**Required closure**

1. Establish the trusted cache root, then inspect every coordinate suffix component (group, artifact and version) with lstat/no-follow semantics before POM or archive traversal. Do not rely only on Path.is_symlink() for the final version_dir.
2. Apply the same containment/no-follow rule to find_pom and collect_license_texts. On any symlinked coordinate component, do not follow it; emit a bounded, explicit unresolved/incomplete diagnostic, and leave POM license metadata unresolved where appropriate.
3. Add synthetic tests for both a symlinked group ancestor and a symlinked artifact ancestor. Place a POM and a JAR/AAR/ZIP with distinct LICENSE/NOTICE content outside the cache root; verify neither is read/copied, and that POM/license inventory status is explicitly incomplete/NOASSERTION.
4. Preserve all current scan, file-count, archive-size, ZIP-member, stream-read and omission-sample caps; do not weaken assertions or turn a symlink into a successful mock.

## 7. External rights/license and publication gates — unchanged / OPEN

The following four gates remain OPEN:
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

Retained external blockers remain RGL-001 P1 (upstream source reuse/redistribution rights), RGL-002 P1 (fixture provenance/authorship/redistribution rights) and RGL-004 P2 (build-tool license/NOTICE disposition). The source-rights approval file and independent license-disposition file remain absent on main. Live repository metadata reports main protected=false; the protection-detail endpoint remains denied to this integration. The publishing workflow's fail-closed guards must remain in place.

The generated Cargo/Gradle/SDK/toolchain inventories are evidence, not legal conclusions. The 40 unresolved Cargo items and Gradle missing-license/toolchain entries must remain visible. No approval/disposition record was added; no external gate was closed; no branch-protection setting was changed; no merge, tag, Release, public SDK publication or DONE transition is authorized.

## 8. Environment, counters and next role

- Exact candidate run heads and jobs: all matched 101fe89845d910382e44676607468da5964fe60e and completed successfully.
- PR and branch-push artifacts: independently downloaded, outer hashes recomputed, every top-level payload hash checked, nested archive integrity checked.
- Local Cargo/Rust/Gradle/Xcode toolchains: unavailable; no local Cargo/Rust/Gradle/Xcode command is claimed.
- No candidate CI failure or infrastructure failure occurred in this audit.
- Preserve counters: root_attempt_count=222, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0.
- failure_group_id remains RELEASE-RIGHTS-LICENSE-GATES-001.
- Next role: independent REVIEWER.
- Reviewer task: decide whether RGL-030 P2 is accepted with an explicit owner, target (before the next release-gate closure/public release), and validation condition, or returned to DEVELOPER for one remediation batch on the same branch/PR. Re-read live state, exact PR head/diff, this report, exact SHA CI and external gates. Regardless of P2 disposition, keep PR #9 DRAFT and do not merge, create approval/disposition records, change branch protection, tag, publish or mark DONE while the four external gates remain OPEN.
- Branch cleanup remains CLEANUP_DEFERRED for retired M6/M7/M8 refs; it is not a gate.
- background_worker: NONE.
