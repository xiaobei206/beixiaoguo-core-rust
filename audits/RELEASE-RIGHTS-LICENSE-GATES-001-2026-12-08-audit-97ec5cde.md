# Independent Auditor Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: RELEASE-RIGHTS-LICENSE-GATES-001
- Role: independent AUDITOR
- Audit timestamp (UTC): 2026-12-08T21:04:48.522Z
- Audited code SHA: 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd
- Main/base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9, OPEN / DRAFT / unmerged; base main; exact head 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd
- Full PR diff against main: 8 files, +3,812 / -29; 28 commits ahead, 0 behind
- Changes since the preceding exact-SHA audit (9977ed3): 5 commits touching 6 files
- Decision: PASS_TO_REVIEWER_WITH_P2_FOLLOW-UP
- Candidate technical findings: P0 = 0, P1 = 0, P2 = 1

This report is an independent technical review of the exact candidate and exact candidate artifact. It is not a legal opinion, copyright grant, source-rights authorization, independent license disposition, approval to merge, or permission to tag/publish. The unresolved external rights/license gates remain independently blocking for public distribution.

## 1. Executive result

The Developer's RGL-014, RGL-015 and RGL-016 remediation is technically effective on exact code SHA 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd:

- RGL-014: the Cargo NOTICE packager now checks every relative path component and the final archive member name using a portable-path policy. The synthetic POSIX backslash-bearing ancestor fixture is present and asserts the unsafe path is omitted.
- RGL-015: producer and consumer now use the same four-field review identity. A cross-tool test generates inventory with the real Gradle collector, loads it with the release validator, validates disposition coverage, and confirms source-evidence tampering is separately caught by evidence hashes.
- RGL-016: the Gradle collector now counts per-file, file-count and aggregate-byte omissions, retains at most 16 path samples plus one summary, assigns partial/omitted statuses, and treats these rows as unresolved. Three synthetic cap tests cover the required cases.

Exact-SHA CI is green across Rust, Android, iOS and candidate-bundle freeze jobs. I independently downloaded and byte-checked the PR artifact; all 20 payload hashes match its manifest and every nested archive passes ZIP integrity checks. The AAR, XCFramework, docs, SBOM, Cargo inventory and Android license evidence are present and bound to the exact source SHA.

One additional P2 availability/resource-boundary issue remains: the Gradle collector bounds extracted license bytes and returned path samples, but it does not bound how many ZIP directory entries it enumerates. I am passing this to the independent REVIEWER for an explicit accept-or-return decision. No P0/P1 candidate-code finding remains.

The public-release status is still BLOCKED: source/fixture rights and build-tool/license/NOTICE dispositions remain OPEN; the main-branch authorization files are absent; the downloaded artifact is from a pull_request event and is not a publishable main/workflow_dispatch bundle. Do not merge, tag, publish or mark DONE based on this technical audit alone.

## 2. Live repository ownership and exact candidate

Live GitHub facts re-read for this audit:

- main HEAD: 8e713ab94963be450059e11098081e382c3ea08a.
- rotator-state HEAD before this audit record: 87bf6df53d9fcadf6ab1f9c1df685989cad3e3a8.
- Candidate branch: rotator/release-pipeline-gates-20261208 at 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd.
- PR #9: OPEN, DRAFT, unmerged; base main at 8e713ab94963be450059e11098081e382c3ea08a; head exactly 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd. The PR has 8 changed files (+3,812/-29). No submitted reviews, review threads or PR comments were returned.
- The open-PR enumeration contains only PR #9.
- Branch enumeration contains main, rotator-state, the current release branch, and the retained M6/M7/M8 refs. The M6, M7 and M8 refs are historical/retired; their retention does not block work and cleanup remains deferred.
- No second active Milestone branch, second open PR, or stacked PR was found.

The full candidate file set is:

| Path | Current candidate blob SHA |
|---|---|
| .github/workflows/release.yml | 6daced485023a0609a4dd11f136376f533b6b15e |
| bindings/scripts/collect-gradle-license-inventory.py | e7f7f13522d1de6cfe525af2efd9ec4a986b476f |
| bindings/scripts/package-headers-docs.sh | ec51bd3dc35360edf4c7276d2796b911736183c5 |
| bindings/scripts/test-gradle-license-inventory.py | dbc546b687347ce7efe84303bcc63807e79bda3b |
| bindings/scripts/test-package-headers-docs.sh | 960f3ff35459b370586f12b377d1dc28a089853c |
| bindings/scripts/test-release-authorization.py | 2d78c83169a80b1662ec026e46b7e7ea0493efdd |
| bindings/scripts/validate-release-authorization.py | 5e98606b19b2c3eb730678c704dce121331a9b8a |
| docs/RELEASE_RIGHTS_INVENTORY.md | 8f18290c4c5e4b52f0c6f27839a5d04f21cc1580 |

The preceding audited exact head was 9977ed38736cd5e0aa8b56167c6317fc0f6204bc. A live compare shows 5 commits and 6 changed files since that audit: the Cargo packager, Gradle collector, their tests, the authorization test and the release validator. The release workflow and rights inventory are unchanged from that audited candidate. The current full contents of all eight paths were re-read; prior RGL-005 through RGL-013 findings were rechecked against those current blobs and show no regression.

Main baselines re-read:
- docs/ROTATOR_AUTOMATION_POLICY.md — 07a1b8a0f75e8ddec729cee506679f70a8fdc1ea
- AGENTS.md — 6c92e2aff221f6f142d807a58de44d1833a7491f
- docs/ROADMAP.md — f253016efb6e9f0281888d860b87def78e515cfff
- docs/PARITY_MATRIX.md — 27354bd84ee3c1fc9a62dee9c0d01c86593638d
- docs/PARITY_ACCEPTANCE.md — 03223e3330557d4bd5f27db6c3ab5c0578b57f0f

## 3. Review of prior findings and remediation

### RGL-014 — CLOSED — Cargo NOTICE portable-path traversal

Evidence on this exact SHA:

- package-headers-docs.sh:153-168 defines safe_portable_relative_path. It rejects empty paths, backslashes, leading slash, control characters, empty/dot/dot-dot components, drive-qualified first components, absolute paths and non-canonical host paths.
- package-headers-docs.sh:291-297 applies the check to each walked directory's complete relative path; 325-332 applies it to each candidate file path.
- package-headers-docs.sh:171-181 checks every ZIP member immediately before writing; 530-538 checks the final third-party archive member path and confines copied license members to the licenses/ prefix.
- test-package-headers-docs.sh:81-95 creates a POSIX directory whose single component contains backslash-separated dot-dot segments and a NOTICE leaf.
- test-package-headers-docs.sh:175-193 asserts the package is NOT_FOUND, the unsafe component is listed as unresolved, no file from that component is present in the archive, and no ZIP member contains a backslash.

The earlier Windows extraction traversal reproduction is no longer reachable through either the directory walk or the final archive writer. The downloaded Cargo notice archive also contains 76 entries and no backslash, absolute, empty, dot or dot-dot member names. RGL-014 closure criteria are met.

### RGL-015 — CLOSED — Gradle producer/validator review-key agreement

Evidence on this exact SHA:

- collect-gradle-license-inventory.py:342-345 hashes component_type, coordinate, version and scope, separated by NUL bytes.
- validate-release-authorization.py:86-94 defines the same four fields; 241-243 recomputes the same SHA-256 identity.
- test-release-authorization.py:561-674 creates a synthetic Gradle cache and reports, runs the actual collector, passes its produced TSV through the release validator's parse_inventory, and validates reviewed-key/unresolved-exception coverage.
- test-release-authorization.py:676-700 changes source_evidence after disposition; the stable review key remains unchanged but the evidence-file SHA check rejects the tampered inventory.

I independently parsed the downloaded candidate artifact's android-component-license-inventory.tsv: all 185 of 185 review_key values match the four-field algorithm and all 185 keys are unique. The actual inventory therefore no longer has the previous 185/185 validator mismatch. Source evidence remains separately bound by the exact inventory/evidence-file SHA-256. RGL-015 closure criteria are met.

### RGL-016 — CLOSED — Gradle license omission accounting and unresolved status

Evidence on this exact SHA:

- collect-gradle-license-inventory.py:23-26 preserves the 512 KiB per-file, 2 MiB per-component aggregate and 24-file limits, and sets a 16-path-sample cap.
- collect-gradle-license-inventory.py:197-207 maintains per-reason counters and only retains up to 16 path samples.
- collect-gradle-license-inventory.py:227-247 records per-file, file-count and aggregate-byte omissions rather than silently treating them as complete.
- collect-gradle-license-inventory.py:273-288 returns explicit partial/omitted statuses and one bounded summary.
- collect-gradle-license-inventory.py:348-354 treats any status other than the full-copy status as requiring independent disposition.
- collect-gradle-license-inventory.py:406-412 records incomplete rows as unresolved; 515-516 assigns review keys; 593-596 exports all_review_keys and unresolved_review_keys.
- test-gradle-license-inventory.py:250-295 exercises each of the three caps and asserts incomplete status and unresolved-review handling. The file-count fixture has 40 omitted entries after the 24 copied entries and confirms 16 path samples plus a summary reporting file-count=40.

The diagnostic detail is bounded and the count is not silently lost. The original three cap-specific remediation criteria are met. The separate scan-workload issue is recorded as RGL-017 below; it does not negate closure of RGL-016's omission-accounting requirement.

### Prior RGL-005 through RGL-013 — no regression observed

The current candidate's release.yml and RELEASE_RIGHTS_INVENTORY.md blobs match the previously audited candidate. The current validator and packager were re-read. The prior technical remediations remain present: immutable run/artifact identity (RGL-005), duplicate/contradictory authorization rejection (RGL-006), dedicated package-output ownership and sibling safety (RGL-007), fail-closed fresh-review/admin-protection checks (RGL-008), canonical gate-summary consistency (RGL-009), declared Cargo license_file and bounded nested collection (RGL-010), Gradle ZIP path checks (RGL-011), depth-pruning omissions (RGL-012), and stable four-field Gradle identity (RGL-013, now completed end-to-end by RGL-015).

RGL-008's code-level fail-closed check is present, but live branch protection is not proven. The branch listing reports main protected=false and the direct main-protection endpoint returns 403 Resource not accessible by integration. The workflow uses RELEASE_POLICY_TOKEN to request the live response, and the validator requires at least one approving review, stale-review dismissal, last-push approval and administrator enforcement. Do not infer these settings are active. This is an operational authorization gate, not a code-level pass.

## 4. New finding

### RGL-017 — P2 — Gradle license collector does not bound ZIP member enumeration

**Location**

- bindings/scripts/collect-gradle-license-inventory.py:189-192 enumerates every cached JAR/AAR/ZIP for the resolved component.
- bindings/scripts/collect-gradle-license-inventory.py:209-212 opens each ZIP, calls archive.infolist() and sorts the complete member list before scanning.
- bindings/scripts/collect-gradle-license-inventory.py:234-240 continues scanning every qualifying license/NOTICE member after the 24-file collection cap, so it can count all omissions.
- bindings/scripts/collect-gradle-license-inventory.py:204-207 limits only retained path samples; it does not limit member enumeration or scan work.
- Constants at lines 23-26 cap copied bytes/files and retained samples, but there is no compressed-archive-size or maximum-member-scan cap.

**Evidence and reproduction**

The 24-file cap is a copy/output cap, not an enumeration cap. Once 24 entries have been collected, later qualifying entries take the file-count-cap branch and execute continue, so the loop still examines the rest of the archive. archive.infolist() materializes the full ZIP directory and sorted(...) orders all members before the loop. The new path-sample cap limits the returned diagnostics to 16 paths plus a count summary, but does not limit the amount of ZIP metadata or the number of entries processed.

The existing test at test-gradle-license-inventory.py:264-279 intentionally supplies 40 extra LICENSE members beyond the collection cap and confirms all 40 are counted. This demonstrates the unbounded-after-cap traversal pattern. No test or code limit bounds a hostile or malformed dependency archive containing a very large central directory or a very large number of irrelevant/eligible members.

**Impact**

A resolved dependency archive can force the release CI runner to allocate and sort a large ZIP member list and process an unbounded number of entries, even though at most 24 license texts and 2 MiB of license data are retained. A crafted or unexpectedly huge dependency archive can consume excessive runner memory/CPU or time out the release evidence job. This is an availability/resource-bounding issue; I did not observe a traversal path or malformed member in the downloaded candidate artifact.

**Required closure**

1. Define explicit compressed-archive-size and ZIP-member scan limits appropriate to the release runner budget; check archive size before opening and bound member processing before collecting or counting the remainder.
2. When an archive/member scan limit is reached, stop scanning that input, emit an explicit truncated/incomplete status with bounded diagnostics, and ensure row_needs_independent_disposition/unresolved_review_keys include that component. Do not report an exact omitted count for members that were not inspected.
3. Preserve the existing 512 KiB per-file, 24-file and 2 MiB aggregate output limits and the 16-path diagnostic sample bound.
4. Add synthetic tests for an oversized archive and a member-count cap, including both irrelevant entries and license/NOTICE entries beyond the cap; assert the scanner stops, the row remains unresolved, and diagnostic output stays bounded.
5. Run exact-head CI after any remediation; do not create a side branch or second PR.

Severity is P2 because the demonstrated impact is CI resource exhaustion/availability rather than a current artifact path escape or authorization bypass. Reviewer must explicitly decide whether to accept this as a tracked follow-up or return it for a remediation batch before merge.

## 5. Exact-SHA CI

Live workflow-run and job records were fetched again. All applicable required jobs below are completed successfully on exact head 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd:

| Workflow | Run | Job(s) | Result |
|---|---:|---|---|
| Rust Fast CI (PR) | 48155480481 | 147793532027 | success |
| Mobile Bindings CI (PR) | 48155480460 | Android 147793713214; iOS 147793712695 | both success |
| Release Core SDK (PR) | 48155480504 | verify 147793532756; Android 147794918255; iOS 147794918239; freeze 147800070453 | all success |
| Release Core SDK (push) | 48155466073 | verify 147793486081; Android 147794867130; iOS 147794867170; freeze 147800293228 | all success |

Step-level run evidence includes Format, Clippy, workspace build/test, parity-cli verify-m1 through verify-m8, dependency advisory/ban/license/source checks, generated C header and ABI checks, package-generator and Gradle-inventory tests, fail-closed release authorization tests, SDK docs/SBOM generation, Android AAR build plus emulator/minified Release AAR smoke, iOS 15 device/simulator XCFramework build plus simulator ABI/client-lifecycle smoke, and immutable candidate-bundle freeze with exact-source binding and SHA-256 validation. No failed step or infrastructure failure was observed.

Publish job 147793535491 was skipped by the PR guard; publish job 147793489461 was skipped by the non-tag guard. These are expected non-publish paths and are not publish authorization evidence. No Release or tag was created.

## 6. Independent candidate artifact verification

I downloaded artifact 16213212204 from Release Core SDK PR run 48155480504. Independent byte checks:

- File size: 36,591,519 bytes.
- GitHub artifact digest and independently recomputed outer SHA-256: 4096fdfa8e7c058f6cd5f1fb1274aa4f986150222768092bd055b464d25cfec0.
- Outer ZIP: 21 entries (20 payload files plus SHA256SUMS.txt); testzip passed.
- Manifest: exactly 20 unique payload paths; the set exactly matches the actual payload set; all 20 SHA-256 values recomputed successfully.
- Nested ZIP integrity: Android AAR 12 entries; iOS XCFramework 12; SDK docs 8; Cargo license/NOTICE archive 76; Android component license evidence archive 82. All pass testzip.
- Cargo NOTICE and Android component-license ZIP members were independently checked for backslashes, absolute/drive-qualified paths, empty/dot/dot-dot components; no unsafe member names were found.
- Android AAR contains arm64-v8a and x86_64 JNI/native libraries. XCFramework Info.plist identifies iOS arm64 device and arm64+x86_64 simulator slices, with headers/module maps present.
- SPDX document is SPDX-2.3 with 44 package records.

The exact PR artifact remains non-publishing evidence. release-build-provenance.txt binds source_sha to 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd, but build_event=pull_request, build_ref=refs/pull/9/merge and build_sha=562a9f460568b1e81d7219fa629bd08854d42fed. The publish workflow requires a successful workflow_dispatch build from refs/heads/main for the exact source SHA. This artifact does not satisfy that requirement.

### Actual evidence inventory and open licensing items

- Cargo metadata: 44 packages; 73 copied license files; 40 unresolved Cargo items; SPDX 44 packages. All 40 unresolved entries concern libc@0.2.191 depth-4 scan omissions; its Cargo inventory row has license_files=NOT_FOUND. The exact publish validator rejects unresolved/missing license text for registry/Git packages. Do not publish from this bundle.
- Android/Gradle: 185 inventory rows (171 resolved Maven/Gradle coordinates); all 185 review keys match the four-field algorithm and are unique; 125 rows require independent disposition; 18 rows have NOASSERTION license metadata; 111 resolved modules have no copied license/NOTICE text; 81 cached texts were copied; five expected Android SDK package metadata entries were found. The inventory review status remains OPEN_PENDING_INDEPENDENT_REVIEW.
- Android SDK license-acceptance hashes are explicitly not full license texts. Toolchain inventories identify versions but do not establish the vendor license terms or NOTICE obligations.

## 7. Rights, authorization and release gates

All four canonical external gates remain OPEN:

- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

The candidate rights inventory continues to say OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. On main, docs/RELEASE_RIGHTS_APPROVAL.md and docs/RELEASE_LICENSE_DISPOSITION.json return 404. No independent source-rights grant, global fixture clearance, signed exact-artifact license disposition, maintainer authorization, merge authorization, tag authorization, publication authorization or DONE authorization was found.

Retained external blockers remain:
- RGL-001 P1 — upstream Go/GPL-reference source reuse and redistribution rights are not established.
- RGL-002 P1 — per-file fixture provenance, authorship and redistribution rights are not established.
- RGL-004 P2 — resolved build/test tooling license terms and NOTICE/attribution disposition remain open.

The branch listing reports main protected=false. A direct GET of the main branch-protection endpoint returned 403 Resource not accessible by integration, so the actual rule set could not be inspected. The candidate publish workflow is fail-closed if its policy token/API access or required approval settings are unavailable. Do not claim branch protection is compliant.

None of these external conditions is closed by CI, the candidate artifact, the RGL-014/015/016 code fixes, or this technical audit. Keep PR #9 DRAFT. Do not merge, tag, publish, create authorization files, close gates or mark DONE until the separate required evidence and authorized decisions exist.

## 8. Audit boundary and counters

- This Auditor made no production-code, test, workflow, PR, main, release-tag or publication changes.
- Local Rust/Cargo/Gradle/Xcode toolchain test execution was not performed or claimed. Exact-SHA CI evidence and independent downloaded-artifact byte/hash/ZIP/inventory checks were used.
- root_attempt_count=216; strategy_switch_count=35; infra_failure_count=3; same_root_failure_streak=0. No counter was reset or incremented. No infrastructure failure was observed.
- Retired M6/M7/M8 branch cleanup remains deferred and is not a gate.
- No background worker or persistent loop was started.

## 9. Decision and next role

**Decision: PASS_TO_REVIEWER_WITH_P2_FOLLOW-UP.**

RGL-014, RGL-015 and RGL-016 are closed on the exact candidate. Candidate-code P0/P1 count is zero. The Reviewer must independently re-read the live refs, PR, exact candidate SHA CI, report and rights gates; explicitly decide whether RGL-017 is acceptable as a tracked P2 or should be returned to DEVELOPER; and make the merge decision only within the governing policy. The four external gates remain open regardless of the technical review decision.
