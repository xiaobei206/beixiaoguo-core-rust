# Independent REVIEWER Decision — Release Rights/License Gate Remediation — c299bd7

- Recorded UTC: 2026-12-09T08:29:02.788Z
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: independent REVIEWER
- Main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- rotator-state parent SHA: `7c06bb338e6530198fdbbbbc8416af26d8a01ef3`
- Candidate branch / PR: `rotator/release-pipeline-gates-20261208` / PR #9
- Candidate base / exact head: `8e713ab94963be450059e11098081e382c3ea08a` / `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`
- PR state: OPEN / DRAFT / UNMERGED; 66 commits ahead, 0 behind; 15 files; +6,708 / -48
- Decision: **RETURN_TO_DEVELOPER — 2 P1 and 1 new P2. No merge.**
- Current candidate finding tally: P0 = 0; P1 = 2; P2 = 3 (including retained RGL-036 and RGL-037).

## 1. Independent live refresh

I re-read the current `main`, `rotator-state`, remote branch list, open PR list, PR #9 metadata/body, compare result, the complete audit report, Auditor-to-Reviewer handoff, candidate source files and exact-head CI/artifact record.

- `main` is still `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state` before this Reviewer checkpoint is `7c06bb338e6530198fdbbbbc8416af26d8a01ef3`.
- PR #9 is the only open PR. It is OPEN / DRAFT / UNMERGED, mergeable, with base `8e713ab94963be450059e11098081e382c3ea08a` and head `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`.
- The release branch is the sole active post-M8 work branch. M6/M7/M8 branches correspond to merged PRs #6/#7/#8; their retained refs are historical, cleanup deferred and not a gate.
- The candidate diff is 66 commits ahead, 0 behind; 15 paths, +6,708 / -48.
- No source code, test, branch, PR head, tag, Release or rights-gate state was modified by this Reviewer.

The prior independent Auditor report `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-c299bd7.md` (blob `62133163fd548dba88dd8bbde80d844ba6b6c39b`) reports P0=0/P1=0/P2=2 and closes RGL-031 through RGL-035. I agree with the exact-head CI/artifact verification and those specific remediations, but this Reviewer pass found two further P1 validator/evidence-integrity gaps and one P2 evidence ambiguity not captured by that audit.

## 2. Existing CI and artifacts independently considered

All required jobs in the four listed candidate runs completed successfully, with exact head SHA `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`:
- Rust Fast CI PR: run 48255786925; job 148137036413.
- Release Core SDK PR: run 48255786929; verify 148137037213, Android 148138327788, iOS 148138327814, freeze 148140140692; publish guard skipped as expected for PR.
- Mobile Bindings PR: run 48255787044; Android 148137185143, iOS 148137185596.
- Release Core SDK branch push: run 48255778215; verify 148137006893, Android 148138149254, iOS 148138149217, freeze 148141695888; publish guard skipped as expected for a non-tag push.

PR artifact 16260744971 (run 48255786929) is 36,569,848 bytes; GitHub digest and recomputed SHA-256 are `1c7f7c60155a6669ab48d0791c115706d583213e0a5904dbd82b0b1a804d55547f`. Branch-push artifact 16261696431 (run 48255778215) is 36,569,872 bytes; GitHub digest and recomputed SHA-256 are `90eb5320254882d12b0b40d3395914fd6a5f77ff023a211ad4d39d8acbafeec9`. Both outer ZIP manifests and all 20 payload hashes pass; all nested AAR, XCFramework, SDK docs, Cargo notices and Android license-evidence archives pass integrity checks. These are non-publishing artifacts only. PR and branch-push publish guards were skipped as expected; no publish-only workflow was tested.

The Android evidence remains `OPEN_PENDING_INDEPENDENT_REVIEW` with 182 rows and 128 unresolved items. Four source-rights/license gate fields remain CLOSED by owner risk acceptance but UNVERIFIED. No independent legal or third-party-rights clearance is claimed.

## 3. Findings requiring return to DEVELOPER

### RGL-038 — P1 — Cargo `NONE` passes the independent APPROVED license gate

**Location:** `bindings/scripts/spdx_sbom.py:13, 138-143, 185-192`; `bindings/scripts/validate-release-authorization.py:399-403, 555-572`.

**Evidence:** The SPDX expression parser accepts standalone `NONE` as a valid special token. The Cargo validator marks only blank declarations and literal `NOASSERTION` as missing at line 561; `NONE` is not added to the unresolved list. The independent approval route only requires that the Cargo unresolved list be empty (lines 399–403). It separately checks that a `license_files` path is non-empty, but a path's presence does not transform `NONE` into a positive license declaration. A synthetic Cargo package row with `license_declared=NONE`, a non-empty license path, matching SPDX `licenseDeclared=NONE`, valid source/checksum and internally consistent evidence can therefore evade the independent approval blocker.

SPDX 2.3 says `NONE` in the package `licenseDeclared` field means the package contains no license information whatsoever; Cargo describes its `license` field as the software license under which the package is released and expects an SPDX license expression. References: [SPDX 2.3 package information](https://spdx.github.io/spdx-spec/v2.3.1/package-information/) and [Cargo manifest license/license-file](https://doc.rust-lang.org/cargo/reference/manifest.html).

**Impact:** The independent `APPROVED` route can regard absence of declared license information as resolved and authorize an exact release candidate. The current 44-package candidate inventory was inspected and contains no `NONE` row; this is a fail-open validator edge case, not a claim that the present bundle includes one.

**Reproduction:** Add a synthetic Cargo inventory row with `license_declared=NONE`, non-empty `license_files`, matching SPDX package record with `licenseDeclared=NONE`, valid source and Cargo.lock checksum. Regenerate all matching package count, source/version, manifest and evidence hashes and use a complete independent `APPROVED` disposition. The current normalizer accepts the expression and the Cargo unresolved check does not add a reason for it.

**Closure standard:** Treat Cargo `NONE` as unresolved for release authorization (without removing SPDX schema support for representing `NONE`). The independent `APPROVED` path must reject this row even when a license-file path exists. Add positive/negative regression coverage for `NONE` with and without a file path. Preserve the explicit `OWNER_ACCEPTED_UNVERIFIED` path and its UNVERIFIED semantics; do not claim legal clearance.

### RGL-039 — P1 — Unix ZIP symlink members are treated as regular LICENSE/NOTICE files

**Location:** `bindings/scripts/collect-gradle-license-inventory.py:859-871, 894-924, 1026-1030, 1079`.

**Evidence:** The collector classifies members using `ZipInfo.is_dir()` and validates the member path, but does not inspect the ZIP creator platform or Unix mode bits in `ZipInfo.external_attr`. For a Unix-created ZIP entry named `META-INF/LICENSE` with mode `S_IFLNK`, `is_dir()` is false and the collector opens the entry and reads its content. For a symlink entry, those bytes are the link-target string, not the target license text. The code records this as copied license material, and the later `safe_zip_write()` emits it with regular-file mode bits. This removes the symlink identity and can leave the component with the fully-copied status. The unresolved classifier does not catch it because that status is the exact “fully copied” value.

A synthetic ZIP member with `create_system=3` and `external_attr=(S_IFLNK | 0o777) << 16` has `info.is_dir() == false`; reading it yields only the supplied target string. The current collector has no special-file rejection branch or test.

**Impact:** A relative path such as `../real-license.txt` can be packaged and represented as if it were the actual LICENSE text. This compromises the integrity of the licensing evidence and can allow an independent review to accept false copied-text evidence.

**Reproduction:** Build a synthetic cached JAR with Unix symlink members `META-INF/LICENSE` and `META-INF/NOTICE`, each carrying a relative target string. Invoke `collect_license_texts()` and verify that the current implementation accepts the text bytes and does not mark the component incomplete.

**Closure standard:** Before reading a ZIP candidate LICENSE/NOTICE member, inspect creator platform and file-type bits. Reject symlinks and non-regular special entries; do not follow them. Record an omission and return an incomplete/unresolved status that forces independent disposition. Add symlink LICENSE and NOTICE regressions proving link-target strings never appear in the output bundle as copied license texts, while ordinary regular-file LICENSE/NOTICE cases continue to pass.

### RGL-040 — P2 — Different Gradle cache hash variants can silently collide and drop license evidence

**Location:** `bindings/scripts/collect-gradle-license-inventory.py:316-389, 859-924, 1074-1080`.

**Evidence:** `find_pom()` returns the first expected POM filename it encounters (line 382) without detecting competing POMs beneath other cache hash directories. Archive scanning walks the version cache and constructs its output path from coordinate prefix, `package.name` and inner member name; it omits the containing hash directory. Later, `archive_entries.setdefault(name, data)` silently keeps the first bytes for a duplicate path and discards later bytes. If two hash directories contain the same coordinate/version and archive filename but differing LICENSE/NOTICE member bytes, the evidence bundle can contain only one without an ambiguity warning, while retaining a copied status.

**Impact:** The bundle can omit a different license/NOTICE associated with another cached artifact instance and conceal conflicting origin evidence from the reviewer.

**Reproduction:** Create `cache/group/artifact/version/hash-a/artifact-version.jar` and `hash-b/artifact-version.jar`; put different bytes at the same `META-INF/NOTICE.txt` or `META-INF/LICENSE` path. Aggregate collection results as `collect()` does. Both map to the same outer path and `setdefault` silently discards one. Also place competing expected POM files in both hash directories to exercise first-POM-wins behavior.

**Closure standard:** Preserve cache hash/repository identity in emitted paths or detect conflicting duplicate payloads and mark the row unresolved. Detect multiple competing expected POMs and surface an explicit ambiguity/incomplete status. Add two-hash synthetic fixtures with different LICENSE/NOTICE bytes; prove both are retained under distinct evidence paths or that the component is explicitly unresolved.

## 4. Prior findings and extant P2s

The prior Auditor's closure of RGL-031, RGL-032, RGL-033, RGL-034 and RGL-035 is accepted for the specific cases covered in that report. RGL-038 is a separate special-token edge case not covered by the invalid non-empty expression regression used to close RGL-035.

Retain the prior P2 findings:
- **RGL-036 — stale PR description:** the current PR body still describes head `775f70598db88c1ca869bd033ac11e129fdd1a13`, 49 commits and 12 paths, while live PR #9 is at `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`, 66 commits and 15 paths. The leading current-status section must be refreshed after the remediation candidate SHA changes.
- **RGL-037 — main protection prerequisite:** the live branches API reports `protected=false`; the direct branch-protection API returns 403. The publish-only validator requires review count, stale-review dismissal, latest-push approval and administrator enforcement. This remains a fail-closed release prerequisite; do not bypass it or claim protection is configured.

## 5. Reviewer disposition and constraints

- **P0 = 0; P1 = 2 (RGL-038, RGL-039); P2 = 3 (RGL-036, RGL-037, RGL-040).**
- **RETURN_TO_DEVELOPER.** PR #9 must remain DRAFT / UNMERGED. P1 findings prevent reviewer acceptance and merge.
- Fix RGL-038/RGL-039/RGL-040 in one remediation batch on the existing `rotator/release-pipeline-gates-20261208` branch and PR #9. Do not create a new branch, new PR or split work item.
- Refresh the PR's live-status section after the new exact candidate SHA, CI and audit results are known.
- Preserve RGL-031 through RGL-035 closures, all existing KEEP/parity/fixture contracts and all resource bounds. Do not delete or weaken tests.
- Keep the four rights/license gates **CLOSED / OWNER-ACCEPTED UNVERIFIED**, and keep RGL-001/RGL-002/RGL-004 explicitly unverified. Keep Android inventory `OPEN_PENDING_INDEPENDENT_REVIEW`.
- `main` still lacks `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json`; its branch API says `protected=false`, while detailed protection settings are inaccessible (403). No tag, publish-only run, public Release, SDK distribution, merge or DONE is authorized by this decision.
- On the new exact candidate SHA, rerun all applicable CI and both non-publishing bundle checks, then return to independent AUDITOR. Do not hand the next candidate directly to a Reviewer while P1 findings remain.
- Preserve failure counters; current values remain root_attempt_count=228, strategy_switch_count=36, infra_failure_count=3 and same_root_failure_streak=0. No infrastructure failure is recorded by this review.
