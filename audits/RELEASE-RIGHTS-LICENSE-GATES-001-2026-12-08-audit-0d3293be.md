# Independent Auditor Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: RELEASE-RIGHTS-LICENSE-GATES-001
- Role: independent AUDITOR
- Audit timestamp (UTC): 2026-12-08T22:31:00Z
- Audited code SHA: 0d3293be122bae6d8369cc3aa294f97ee35ea8a1
- Main/base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9, OPEN / DRAFT / unmerged; base main; exact head 0d3293be122bae6d8369cc3aa294f97ee35ea8a1
- Candidate diff: 31 commits ahead, 0 behind; 8 files; +4,065 / -29
- Decision: RETURN_TO_DEVELOPER_FOR_P1_REMEDIATION
- Candidate-code findings: P0 = 0, P1 = 2, P2 = 1

This is an independent technical audit of the exact candidate and its exact-SHA, non-publishing bundle. It is not a legal opinion, rights grant, source-rights authorization, independent license disposition, approval to merge, or permission to tag or publish. The external source/fixture/toolchain rights gates remain open.

## 1. Executive result

The Developer's RGL-017 change materially closes the prior ZIP-directory enumeration issue: the Gradle collector now checks per-archive and per-component compressed-size budgets, parses and bounds the ZIP central-directory member count before calling infolist(), stops when the per-component member budget would be exceeded, and marks incomplete scans unresolved. The exact candidate tests cover an oversized archive, a member-count limit with LICENSE/NOTICE entries beyond the limit, and a forged low EOCD count. RGL-017 is CLOSED on this SHA.

The new collector still has two P1 defects in its handling of individual ZIP members:
- RGL-018: ZipInfo.file_size is treated as a trustworthy decompression budget, but ZipFile.read(info) performs a one-shot decompression before truncating to that declared size. A compressed member with a forged small uncompressed-size field bypasses the 512 KiB pre-check and can cause a large transient allocation.
- RGL-019: RuntimeError / ValueError from reading a candidate member are silently swallowed. If another LICENSE/NOTICE member was copied successfully, the component can be reported as fully copied even though an unreadable NOTICE or LICENSE was omitted.

There is also one residual P2 workload gap:
- RGL-020: the collector materializes and sorts every cached JAR/AAR/ZIP path for a component before applying any per-archive or per-component byte budget. There is no archive-file-count cap; many empty or tiny invalid archive paths do not consume the compressed-byte budget and can still produce unbounded path-list and iteration work.

Because P1 findings remain, this candidate is returned to DEVELOPER for one remediation batch on the existing branch and PR #9. Do not create another branch or PR. After the batch, rerun exact-head CI and return the new SHA to an independent Auditor.

## 2. Live repository and PR facts

Live GitHub reads confirmed:
- main HEAD: 8e713ab94963be450059e11098081e382c3ea08a.
- rotator-state HEAD before this audit checkpoint: 92d532666c2c537fcbee615f0713e5fe52fafd84.
- Candidate branch HEAD: 0d3293be122bae6d8369cc3aa294f97ee35ea8a1.
- PR #9: OPEN / DRAFT / unmerged; base main at 8e713ab94963be450059e11098081e382c3ea08a; head exactly 0d3293be122bae6d8369cc3aa294f97ee35ea8a1.
- Open-PR enumeration: PR #9 only. No second active Milestone branch or stacked PR was found.
- PR reviews: none; review threads: none.
- Retained M6/M7/M8 branch refs are historical/retired; their retention is not a gate. Cleanup remains deferred.

The eight candidate paths were fetched from the exact head and the complete PR diff was inspected. Compared with the prior audit candidate 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd, the six previously audited paths below are unchanged by blob SHA:
- .github/workflows/release.yml — 6daced485023a0609a4dd11f136376f533b6b15e
- bindings/scripts/package-headers-docs.sh — ec51bd3dc35360edf4c7276d2796b911736183c5
- bindings/scripts/test-package-headers-docs.sh — 960f3ff35459b370586f12b377d1dc28a089853c
- bindings/scripts/test-release-authorization.py — 2d78c83169a80b1662ec026e46b7e7ea0493efdd
- bindings/scripts/validate-release-authorization.py — 5e98606b19b2c3eb730678c704dce121331a9b8a
- docs/RELEASE_RIGHTS_INVENTORY.md — 8f18290c4c5e4b52f0c6f27839a5d04f21cc1580

The two changed RGL-017 paths on this candidate are:
- bindings/scripts/collect-gradle-license-inventory.py — d243e5e6a63ac35a7cd4d34634bd77f986d3a8e1
- bindings/scripts/test-gradle-license-inventory.py — 57bd2da291a86f0d65f058d205a9f2470260d89e

The current main baselines remain policy 07a1b8a0f75e8ddec729cee506679f70a8fdc1ea, AGENTS 6c92e2aff221f6f142d807a58de44d1833a7491f, ROADMAP f253016efb6e9f028188d860b87def78e515cfff, PARITY_MATRIX 27354bd84ee3c1fc9a62dee9c90d01c86593638d, and PARITY_ACCEPTANCE 03223e3330557d4bd5f27db6c3ab5c0578b57f0f.

## 3. Prior finding disposition

### RGL-017 — CLOSED — ZIP central-directory member enumeration and compressed-size budgets

Evidence on this exact SHA:
- collect-gradle-license-inventory.py:24-30 sets per-file / total-text / copied-file / diagnostic caps plus 128 MiB per-archive compressed bytes, 512 MiB per-component compressed bytes and 4,096 ZIP members per component.
- collect-gradle-license-inventory.py:194-303 preflights EOCD / ZIP64 central-directory records and counts member records incrementally before the caller opens and materializes the ZipInfo list.
- collect-gradle-license-inventory.py:339-390 checks archive and component budgets and stops before infolist() when the member budget would be exceeded.
- collect-gradle-license-inventory.py:457-484 marks incomplete scans explicitly and records that the exact uninspected omission count is unknown.
- collect-gradle-license-inventory.py:597-614 maps truncation to unresolved review items.
- test-gradle-license-inventory.py:313-346 covers an oversized archive, LICENSE/NOTICE beyond the member budget, and the forged-low EOCD count.

On the exact primary bundle, high-member-count dependencies (including bcprov and Kotlin Gradle artifacts) are explicitly shown as archive-scan-truncated and unresolved. The bounded ZIP-directory remediation is effective. This closure does not close the new read-path findings below.

## 4. New findings

### RGL-018 — P1 — Untrusted declared ZIP size does not bound decompression allocation

**Location**
- bindings/scripts/collect-gradle-license-inventory.py:405-412 trusts ZipInfo.file_size for the 512 KiB test.
- bindings/scripts/collect-gradle-license-inventory.py:428-429 then calls archive.read(info) with no streaming output limit.

**Evidence and reproduction**
A synthetic DEFLATED ZIP member was created with 24 MiB of uncompressed zero bytes and a compressed payload of 24,464 bytes. Both ZIP local-header and central-directory uncompressed-size fields were patched to claim 1 byte. The candidate pre-check would accept that declared size (1 <= 512 KiB), but the Python ZIP reader decompresses the member before applying its declared-size truncation and CRC validation. On the audit host (CPython 3.13.5, ZipExtFile.MAX_N = 1,073,741,824), ZipFile.read() raised BadZipFile for the CRC mismatch only after the expansion; tracemalloc observed a 53.41 MiB peak for this 24 MiB fixture. The compressed member is far below the candidate's 128 MiB compressed-archive cap.

**Impact**
A malicious or corrupted cached Maven JAR/AAR can cause a large transient decompression allocation despite the declared file-size and archive-size checks. The one-shot stdlib read requests up to its large MAX_N output window before ZipExtFile slices returned bytes to the declared _left count. This bypasses the intended 512 KiB / 2 MiB extraction-memory budget and can exhaust a hosted release runner. A BadZipFile raised after expansion does not prevent the allocation.

**Required closure**
1. Replace archive.read(info) with a streamed member reader that requests bounded chunks (well below the per-file cap), tracks actual decompressed bytes, and stops immediately once MAX_LICENSE_FILE_BYTES + 1 is reached. Do not use an unbounded read() on untrusted ZIP members.
2. Verify the actual streamed length and CRC/ZIP integrity; size or CRC mismatches must remain explicit incomplete/unresolved evidence, never a clean copied status.
3. Add a synthetic regression that compresses a large member, forges both uncompressed-size fields to a small value, and proves the collector never expands or buffers beyond its explicit output budget. Keep the fixture small enough for offline CI while asserting the bound.
4. Preserve the archive-size, component-size, central-directory and member-count limits, and the existing copied-text limits.

### RGL-019 — P1 — Member read errors are swallowed and can falsely report complete license evidence

**Location**
- bindings/scripts/collect-gradle-license-inventory.py:428-431 catches OSError / KeyError / RuntimeError / ValueError and executes continue without recording an omission or setting scan_truncated.

**Evidence and reproduction**
A synthetic ZIP with a valid META-INF/LICENSE and a META-INF/NOTICE.txt whose encrypted flag was set in both its local and central-directory headers was read through Python's ZipFile API. The NOTICE read raised RuntimeError ("encrypted, password required for extraction"). The inner exception tuple in the candidate catches that error and silently continues. Because the valid LICENSE was copied and scan_truncated remains false, the collector's later status branch returns LICENSE_OR_NOTICE_TEXT_COPIED_FROM_CACHED_RESOLVED_ARTIFACT with no omission record. The same code path also catches unsupported-compression NotImplementedError (a RuntimeError subclass) and ValueError read failures.

**Impact**
The missing NOTICE/LICENSE member is absent from the evidence ZIP and omitted from unresolved_items, while the component row can appear complete. With a declared POM license and at least one readable text file, row_needs_independent_disposition() can return false. An independent reviewer and the publish validator may therefore receive a false-complete inventory for a component whose additional required legal text was not readable.

**Required closure**
1. Do not silently continue after a candidate license/NOTICE member read fails. Record the failing member path and error category in bounded diagnostics, mark the component/archive scan incomplete, and ensure the resulting license_text_status causes row_needs_independent_disposition() and unresolved_review_keys to include it.
2. Prefer stopping that archive after the first unreadable candidate member if further coverage cannot be established; exact unseen omission counts must remain unknown.
3. Add a fixture with one successfully copied LICENSE and one encrypted or unsupported-compression NOTICE; assert the row is incomplete/unresolved and the status is not the full-copy status.
4. Keep diagnostics bounded and avoid placing file contents or sensitive data in logs.

### RGL-020 — P2 — Cached archive path enumeration remains unbounded

**Location**
- bindings/scripts/collect-gradle-license-inventory.py:312-316 constructs sorted(...) over every cached JAR/AAR/ZIP path for a component.
- bindings/scripts/collect-gradle-license-inventory.py:339-379 then iterates candidate archives; zero-byte/invalid archives contribute zero or negligible compressed bytes and do not consume ZIP-member budget when preflight returns None.

**Evidence and reproduction**
The new 128 MiB per-file / 512 MiB per-component compressed-byte limits and 4,096 member limit do not cap the number of cached archive path entries. A component cache tree containing many empty .jar files is still fully traversed, materialized into a list and sorted before any byte or member budget can stop the loop. Each empty file fails ZIP preflight and continues; scanned_archive_bytes and scanned_zip_members do not advance. No archive-file-count cap or synthetic test covers this case.

**Impact**
An unexpectedly large or hostile cache tree can still consume excessive Python memory and CPU through path enumeration/sorting and repeated failed preflights, although the ZIP central-directory scan itself is bounded.

**Required closure**
1. Add an explicit per-component archive-file enumeration/scan cap and stop once it is reached.
2. Avoid materializing an unbounded sorted path list; apply the cap while enumerating and return a deterministic bounded subset or document the deterministic traversal policy.
3. Mark the component's license scan truncated/incomplete when the archive-count cap is reached, with bounded diagnostics and unresolved review status.
4. Add a synthetic fixture containing more empty/invalid archives than the cap and assert the scan stops and remains unresolved.

## 5. Exact-SHA CI

The exact candidate SHA was confirmed directly in each workflow-run API response. All applicable workflows completed successfully on 0d3293be122bae6d8369cc3aa294f97ee35ea8a1:
- Rust Fast CI PR run 48172629356; job 147854288377, Format / Clippy / Build / Test / license checks successful.
- Mobile Bindings CI PR run 48172629310; Android job 147854477637 and iOS job 147854476992 successful, including Android emulator/minified Release AAR smoke and iOS 15 XCFramework / simulator ABI-lifecycle smoke.
- Release Core SDK PR run 48172629169; verify job 147854287312, Android job 147855915053, iOS job 147855915036, and immutable bundle-freeze job 147864429547 successful. Publish-only was skipped by the PR guard.
- Release Core SDK push run 48172612466; verify job 147854225729, Android job 147855793938, iOS job 147855794045, and immutable bundle-freeze job 147858137229 successful. Publish-only was skipped by the non-tag guard.

No failed job/step or infrastructure failure was observed on this exact SHA. The skipped publish jobs are expected non-publishing paths, not publication authorization.

## 6. Exact candidate artifact inspection

Primary artifact:
- Run: 48172629169 (pull_request event; exact code SHA above)
- Artifact ID: 16224097076
- Name: release-candidate-bundle
- Size: 36,570,400 bytes
- GitHub digest: sha256:c5909ab6164f46349f16b3df319ee16d81c1d351babd856ef2dabe6bd3f6f92c
- Independently recomputed outer ZIP SHA-256: c5909ab6164f46349f16b3df319ee16d81c1d351babd856ef2dabe6bd3f6f92c

Independent artifact checks:
- Outer ZIP contains 21 entries: 20 payload files plus SHA256SUMS.txt.
- SHA256SUMS.txt contains exactly the 20 payload files; the set matches the ZIP payload set and every payload hash was recomputed successfully.
- Nested archives pass testzip(): Android AAR (12 entries), iOS XCFramework (12), SDK docs (8), third-party license/NOTICE archive (76), Android component-license evidence archive (74).
- SPDX output is SPDX-2.3 with 44 package records.
- release-package-metadata.json and release-build-provenance.txt bind source_sha to 0d3293be122bae6d8369cc3aa294f97ee35ea8a1.
- The provenance says build_event=pull_request and build_ref=refs/pull/9/merge; the build_sha is the PR merge ref SHA, not 0d3293be122bae6d8369cc3aa294f97ee35ea8a1. This artifact is valid exact-candidate review evidence but does not meet the publish workflow's required successful workflow_dispatch build from protected main at the exact source SHA.

Generated evidence still reports unresolved license material:
- Android inventory: 185 rows across 171 resolved Gradle coordinates; 18 rows have NOASSERTION license metadata; 115 module rows are reported without copied license/NOTICE text; five of five expected Android SDK package metadata records are present. The report records 73 cached license/NOTICE text files. Six inventory rows identify archive-scan truncation; those rows remain unresolved.
- Cargo: 44 SPDX/Cargo package records, with 40 unresolved libc@0.2.191 nested-scan depth omissions in the package metadata. The publish validator rejects unresolved Cargo registry/Git license-file evidence.
- The evidence collectors correctly leave review status OPEN_PENDING_INDEPENDENT_REVIEW; no inventory is treated as a legal approval.

## 7. External rights, authorization and branch-protection gates

All four canonical gates remain OPEN:
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

The candidate rights inventory retains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. On live main, docs/RELEASE_RIGHTS_APPROVAL.md and docs/RELEASE_LICENSE_DISPOSITION.json both return 404. The live main branch object reports protected=false; the direct classic branch-protection API request returned 403 RESOURCE_NOT_ACCESSIBLE_BY_INTEGRATION, so the required review/admin protection configuration is NOT_VERIFIED. PR #9 has no submitted reviews or review threads.

Retained external findings from the prior independent audit/review remain open:
- RGL-001 P1: upstream Go Core / GPL technical-reference source reuse and redistribution rights are not established.
- RGL-002 P1: fixture-by-fixture origin, authorship and redistribution rights are not established.
- RGL-004 P2: build/test/toolchain licensing and NOTICE/attribution disposition remain unresolved.

These are separate from the candidate-code P0/P1/P2 counts above. The MIT repository declaration, passing CI, Git blob IDs, synthetic fixtures and candidate artifact do not close these gates. No authorization file, gate closure, merge, tag or public Release is authorized.

## 8. Audit boundary, counters and decision

- This Auditor made no production-code, test, workflow, PR, main, release-tag or publication changes. Only this report, its Developer handoff and the append-only rotator-state checkpoint are being written.
- Local Cargo/Rust/Gradle/Xcode commands were not run or claimed. Exact-SHA GitHub CI and independent artifact checks were used. Two targeted Python reproductions were executed against standard-library ZIP behavior on the audit host.
- root_attempt_count remains 217; strategy_switch_count remains 35; infra_failure_count remains 3; same_root_failure_streak remains 0. No counter was reset or incremented. No infrastructure failure was observed.
- Retired M6/M7/M8 branch cleanup remains CLEANUP_DEFERRED and is not a prerequisite.
- No background worker or persistent loop was started.

**Decision: RETURN_TO_DEVELOPER_FOR_P1_REMEDIATION.** P0=0, candidate-code P1=2 (RGL-018, RGL-019), candidate-code P2=1 (RGL-020). RGL-017 is closed. Reuse the existing branch and PR #9; fix RGL-018 and RGL-019 together, include RGL-020 in the same remediation batch, run exact-SHA CI, and request a fresh independent audit. Keep PR #9 OPEN / DRAFT. External rights/license gates remain independently blocking; do not merge, tag, publish or mark DONE.
