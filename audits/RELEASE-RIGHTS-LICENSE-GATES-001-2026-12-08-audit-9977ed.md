# Independent Auditor Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: RELEASE-RIGHTS-LICENSE-GATES-001
- Role: independent AUDITOR
- Audit timestamp (UTC): 2026-12-08T20:19:06.499Z
- Audited code SHA: 9977ed38736cd5e0aa8b56167c6317fc0f6204bc
- Main/base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9, OPEN / DRAFT, base main, exact head 9977ed38736cd5e0aa8b56167c6317fc0f6204bc
- Candidate diff: 8 files, +3,491 / -29
- Decision: **RETURN_TO_DEVELOPER**
- New candidate findings: **P0 = 0, P1 = 2, P2 = 1**

This is a fresh audit of the exact current candidate. The Auditor did not modify production code, tests, fixtures, workflows, release permissions, tags, or PR state. The report and return handoff are recorded on rotator-state. This is a technical audit, not a source-rights grant, legal opinion, maintainer authorization, license approval, or approval to merge/tag/publish.

## 1. Executive result

The current exact head has green technical CI and a structurally valid, non-publishing candidate bundle. The independent audit nevertheless found two P1 defects and one P2 defect:

1. The Cargo third-party NOTICE archive can contain a Windows path-traversal member when a POSIX package directory name contains backslashes. The current scan checks the leaf filename but not backslashes in ancestor directory components; the ZIP writer stores the resulting member path unchanged.
2. The Gradle inventory producer and release authorization validator implement different review-key algorithms. All 185 review keys in the actual candidate artifact match the producer's four-field algorithm and none match the validator's five-field algorithm. The publish validator therefore rejects the generated inventory at its first row.
3. The Gradle license collector can hit per-file, file-count, or aggregate-byte caps after collecting one or more files and still return the success-like complete-copy status. The omitted LICENSE/NOTICE evidence is then excluded from the unresolved review-key set.

**Return PR #9 to DEVELOPER for one remediation batch on the existing branch.** The candidate must not be merged. No second branch or PR is authorized. The external source-rights, fixture-rights, and license/NOTICE gates remain OPEN independently of the code repairs.

## 2. Live repository and work ownership

Live GitHub facts were re-read during this audit:

- main HEAD: 8e713ab94963be450059e11098081e382c3ea08a.
- rotator-state HEAD before this audit checkpoint: 14b7c74247414edbe78b80e9e7f1be079a8fb8df.
- Active candidate branch: rotator/release-pipeline-gates-20261208 at 9977ed38736cd5e0aa8b56167c6317fc0f6204bc.
- PR #9: OPEN, DRAFT, unmerged, base main at 8e713ab94963be450059e11098081e382c3ea08a, exact head 9977ed38736cd5e0aa8b56167c6317fc0f6204bc; PR review submissions currently empty.
- Exactly one open PR was returned by the live open-PR enumeration: #9.
- Branch enumeration returned main, rotator-state, the current release branch, and three older Milestone refs.
- The older M6, M7 and M8 refs are historical/retired: their PRs #6, #7 and #8 are closed and merged (2026-12-07, 2026-12-08, 2026-12-08 respectively). Retained refs are not a gate and were not deleted. Cleanup remains deferred, not blocking.
- No second incomplete Milestone branch or stacked PR was found.
- PR #9 diff contains exactly:
  - .github/workflows/release.yml
  - bindings/scripts/collect-gradle-license-inventory.py
  - bindings/scripts/package-headers-docs.sh
  - bindings/scripts/test-gradle-license-inventory.py
  - bindings/scripts/test-package-headers-docs.sh
  - bindings/scripts/test-release-authorization.py
  - bindings/scripts/validate-release-authorization.py
  - docs/RELEASE_RIGHTS_INVENTORY.md

Main baselines re-read:
- docs/ROTATOR_AUTOMATION_POLICY.md — blob 07a1b8a0f75e8ddec729cee506679f70a8fdc1ea
- AGENTS.md — blob 6c92e2aff221f6f142d807a58de44d1833a7491f
- docs/ROADMAP.md — blob f253016efb6e9f0281888d860b87def78e515cfff
- PARITY_MATRIX.md — blob 27354bd84ee3c1fc9a62dee9c0d01c86593638d
- PARITY_ACCEPTANCE.md — blob 03223e3330557d4bd5f27db6c3ab5c0578b57f0f
- docs/GO_API_INVENTORY.md — blob 58e26b15fdb83646de5e5ec8e93308cdef5e3dfc

The current candidate file blobs reviewed:
- release.yml — 6daced485023a0609a4dd11f136376f533b6b15e
- collect-gradle-license-inventory.py — 47f388bbdde599b1fefce460c04f406c5135f105
- package-headers-docs.sh — 2e21e9547b1f5095302465dda0dc25762418944e
- test-gradle-license-inventory.py — e71f3a20b18d74dd6925828da69d3a3640ec1fb6
- test-package-headers-docs.sh — feb6f2174f5deb7353de51f134a2e7fb3580c10c
- test-release-authorization.py — 0dab6272ee9fb0dc917e2d7fe48c947188e99311
- validate-release-authorization.py — 8d7fbd752dcf2b673af579ab160d757e48ee1466
- RELEASE_RIGHTS_INVENTORY.md — 8f18290c4c5e4b52f0c6f27839a5d04f21cc1580

The prior audit of f09a801 is treated only as historical context, not evidence for this SHA. Its old RGL-011/012/013 findings were rechecked against the current exact candidate and are addressed as described below; the new findings are independent current-source findings.

## 3. Findings

### RGL-014 — P1 — Cargo NOTICE ZIP preserves backslash-bearing ancestor components and permits Windows path traversal

**Location**

- bindings/scripts/package-headers-docs.sh:152-159 — write_zip_entry writes the supplied ZIP member name without portable-path validation.
- bindings/scripts/package-headers-docs.sh:253-286 — directory traversal accepts directory names after symlink/root checks, but does not reject a backslash in a directory component.
- bindings/scripts/package-headers-docs.sh:288-303 — the backslash check at line 290 applies only to file_name, not the full relative path or ancestor components.
- bindings/scripts/package-headers-docs.sh:347-359 — relative package paths are carried into the output tree.
- bindings/scripts/package-headers-docs.sh:490-495 — the final THIRD_PARTY_LICENSES_AND_NOTICES.zip member name is derived from path.relative_to(out).as_posix() and passed directly to the ZIP writer.

**Evidence and reproduction**

The packager runs on POSIX CI. On POSIX, a directory name containing backslashes is one path component, not a sequence of separators. The walk accepts such a directory component; a NOTICE file inside it has a safe leaf filename, so the current line-290 check does not reject it. The relative path is then serialized into the ZIP member with literal backslashes.

The Auditor reproduced this with an isolated POSIX package directory whose single directory component was:

~~~text
a\..\..\..\..\..\escape
~~~

The emitted archive member was:

~~~text
licenses/cargo/synthetic-1.0/a\..\..\..\..\..\escape/NOTICE
~~~

Windows path normalization of that member yields:

~~~text
..\escape\NOTICE
~~~

Thus, a Windows extractor that interprets backslashes as path separators can resolve the NOTICE member outside the chosen extraction root. The current tests cover unsafe declared license_file paths and symlinks, but do not construct a backslash-bearing ancestor directory. This issue is in the Cargo third-party notice archive that is intended for downstream distribution.

No malicious path was observed in the downloaded candidate artifact; the defect is a reachable latent path-handling vulnerability when a resolved crate contains such a POSIX directory name.

**Impact**

A crafted Cargo dependency package can cause a distributed third-party license/NOTICE ZIP to contain a path that escapes the extraction root on Windows ZIP consumers. This can overwrite or create files outside the destination directory depending on the extractor and permissions.

**Required closure**

1. Validate every component of the full relative path, not only the leaf filename. Reject backslashes in any ancestor or leaf component before collection.
2. Validate the final ZIP member name after all prefixes are joined using a single portable path policy. Reject backslashes, absolute and drive-qualified names, empty/dot/dot-dot components, control characters, and non-canonical components.
3. Constrain the final archive member beneath the intended package-license root after canonicalization; do not rely on the host platform's Path semantics.
4. Add a synthetic package fixture with a POSIX directory component containing backslash-separated dot-dot segments and a NOTICE leaf. Assert it is omitted and recorded unresolved, and assert no unsafe backslash or traversal member appears in the ZIP.
5. Preserve existing package-root ownership, sibling-safety, symlink, declared license_file, scan-depth, and resource-cap tests. Run the full exact-head CI after the remediation batch.

### RGL-015 — P1 — Gradle collector and release validator disagree on review-key identity; the real bundle cannot pass publish validation

**Location**

- bindings/scripts/collect-gradle-license-inventory.py:297-300 — review_key_for_row hashes component_type, coordinate, version and scope.
- bindings/scripts/validate-release-authorization.py:86-92 — RECORD_KEY_FIELDS additionally includes source_evidence.
- bindings/scripts/validate-release-authorization.py:239-241 — record_key hashes all five fields.
- bindings/scripts/validate-release-authorization.py:263-274 — parse_inventory requires the generated review_key to equal record_key(row).
- bindings/scripts/test-release-authorization.py:82-114 — the synthetic authorization fixture sets each review_key by calling MODULE.record_key(row) directly rather than producing it with the Gradle collector.

**Evidence and reproduction**

The collector deliberately implemented stable four-field identity for RGL-013. The separate release validator still hashes five fields, including source_evidence. The actual PR candidate artifact was downloaded from GitHub Actions artifact 16211210696 and independently checked.

Its android-component-license-inventory.tsv contains 185 rows. I recomputed both algorithms over the actual 185 rows:
- 185/185 review keys match the collector's four-field identity.
- 0/185 review keys match the validator's five-field identity including source_evidence.

parse_inventory therefore raises “Android inventory review_key mismatch” on the first generated row. The publish-only workflow invokes this validator before creating a Release, so the real generated candidate bundle cannot pass the publish gate even when all external approval records are eventually supplied.

The existing authorization unit test misses this integration defect because its test rows are populated using the validator's own record_key function. It validates the validator against a self-consistent synthetic inventory, not against the output of collect-gradle-license-inventory.py.

**Impact**

The two halves of the release pipeline have incompatible review identities. Publication is fail-closed and does not bypass rights authorization, but the current generated Android component inventory is unpublishable. A technically green CI run masks a deterministic release-time failure.

**Required closure**

1. Define one canonical review-key identity contract and use it in both the collector and validator. For the intended RGL-013 stability, include only component_type, coordinate, version and scope; keep source_evidence separate.
2. Add a cross-tool integration test that generates a real synthetic inventory with the collector, then loads it through the release validator's parse_inventory and validate_license_disposition paths.
3. Assert report-only changes leave review keys stable, component/version/scope changes alter keys, and source_evidence remains separately bound by the exact evidence-file SHA-256.
4. Ensure the test fails on the current mismatch and passes only when both producer and consumer agree. Re-run all auth and package tests and exact-head CI.

### RGL-016 — P2 — Gradle license evidence caps can silently omit eligible files while reporting a complete copy

**Location**

- bindings/scripts/collect-gradle-license-inventory.py:212-217 — oversized eligible files are skipped; per-component file-count and aggregate-byte caps break collection.
- bindings/scripts/collect-gradle-license-inventory.py:242-250 — any non-empty partial collection returns LICENSE_OR_NOTICE_TEXT_COPIED_FROM_CACHED_RESOLVED_ARTIFACT.
- bindings/scripts/collect-gradle-license-inventory.py:303-308 — row_needs_independent_disposition treats that exact status as complete unless the declared license is NOASSERTION.
- bindings/scripts/collect-gradle-license-inventory.py:540-544 — unresolved_review_keys is derived from row_needs_independent_disposition.
- bindings/scripts/test-gradle-license-inventory.py — current tests exercise normal collection, unsafe archive names, stable identity and missing metadata, but do not exercise the size/count/aggregate truncation cases.

**Evidence**

The collector has explicit limits of 512 KiB per file, 24 license files per component, and 2 MiB total per component. An eligible LICENSE/NOTICE file larger than the per-file limit is simply skipped. Reaching the file-count or aggregate-byte limit breaks the scan. If one or more earlier eligible files were already copied, the function returns the same full-copy status it would return for an exhaustive scan. No truncation flag or unresolved item is emitted for these cap exits.

Because row_needs_independent_disposition sees the full-copy status, that component's review key is omitted from unresolved_review_keys. A component containing a small LICENSE plus an oversized NOTICE, or more than 24 eligible license files, can therefore have some LICENSE/NOTICE evidence silently omitted while the row is represented as fully copied.

**Impact**

The generated inventory can conceal an incomplete license/NOTICE collection from the independent disposition. The bundle hash binds the incomplete artifact but does not tell the reviewer that eligible files were skipped. This weakens the completeness of the evidence presented for public redistribution review.

**Required closure**

1. Track collection_incomplete for every eligible file skipped because of per-file, file-count or aggregate-byte caps.
2. Return a distinct partial/incomplete status and include the package coordinate plus omitted member/path and cap reason in unresolved evidence.
3. Ensure row_needs_independent_disposition includes every partial/incomplete status, so its review key appears in unresolved_review_keys and the disposition must account for it.
4. Add synthetic tests for each of the three limits, including a previously copied small LICENSE followed by a skipped NOTICE, and assert that the omission is not reported as complete.
5. Preserve all current resource bounds; do not increase or remove limits simply to make the fixture pass.

## 4. Prior findings rechecked against this exact SHA

- RGL-005 — exact workflow/run/artifact identity: technically remediated. The validator checks the immutable Release workflow path and ID 442972753, workflow_dispatch event, completed-success state, main branch, exact source SHA, selected artifact ID/name/expiry and GitHub SHA-256 digest.
- RGL-006 — duplicate/contradictory authorization keys: technically remediated. Duplicate flat approval keys are rejected, and the canonical rights status/gate block is required exactly once and in fixed order.
- RGL-007 — package output ownership: technically remediated. The packager requires a dedicated direct child under the configured safe root, refuses a symlink or unowned existing output directory, and tests preserve unrelated sibling sentinels.
- RGL-008 — fresh-review protection contract: validator requires at least one approving review, dismissal of stale reviews, last-push approval and administrator enforcement; synthetic positive/negative tests cover the fields. **Live branch protection remains NOT VERIFIED by this Auditor:** the branches listing reports main protected=false and the dedicated branch-protection API request returns 403 Resource not accessible by integration. The publish workflow must still successfully obtain and validate the real protection response at runtime; no protection success is inferred here.
- RGL-009 — rights summary consistency: technically remediated. The top-level status must be canonical and consistent with all four gate values; duplicates and out-of-order entries are rejected.
- RGL-010 — Cargo license_file and nested collection: the current implementation safely handles declared license_file traversal/symlink checks, tracks arbitrary subtrees pruned by the depth cap and keeps the scan limits. The newly identified RGL-014 is a separate missing check for backslashes in ancestor directory components.
- RGL-011 — Gradle archive-member traversal: fixed in the current Gradle collector. safe_archive_member_path rejects backslashes, traversal/dot/empty segments, absolute paths, drive prefixes and controls, and validates the final outer archive path.
- RGL-012 — arbitrary Cargo subtree depth omissions: fixed in the current packager. Any eligible non-excluded subtree pruned at the depth cap is recorded by relative path and marks collection incomplete; the synthetic deep NOTICE fixture covers this.
- RGL-013 — stable Gradle review identity: fixed within the collector, but the validator was not updated to the same four-field contract. The remaining cross-tool mismatch is recorded as RGL-015.

These are code-level observations only and do not close any external rights/license gate.

## 5. Exact-SHA CI verification

Live workflow-run/job/step evidence was fetched again. The exact code head is 9977ed38736cd5e0aa8b56167c6317fc0f6204bc; all applicable current jobs below completed successfully:

| Workflow | Run | Job(s) | Result |
|---|---:|---|---|
| Rust Fast CI PR | 48145351936 | 147757727990 | success |
| Mobile Bindings PR | 48145351825 | Android 147757904315; iOS 147757905277 | both success |
| Release Core SDK PR, attempt 2 | 48145351745 | verify 147771701581; Android 147771703697; iOS 147771698692; freeze 147773795213 | all success |
| Release Core SDK branch push | 48145337598 | verify 147757677884; Android 147759391325; iOS 147759391253; freeze 147762367777 | all success |

The exact PR verification job passed Format, Clippy, locked workspace build/test, parity-cli verify-m1 through verify-m8, cargo-deny advisories/bans/licenses/sources, generated C header/ABI checks, package-generator tests, Gradle inventory tests, fail-closed authorization tests, SDK documentation and SBOM generation. Android and iOS asset builds and their configured smoke checks passed. Both freeze jobs passed exact source binding, required asset checks and SHA256 manifest generation. The Mobile Bindings Android job also passed emulator and minified Release AAR smoke tests; its iOS job passed the configured simulator ABI/client-lifecycle smoke.

The release publish job was skipped on the PR run by the PR guard and on the branch-push run by the non-tag guard. These skips are expected and are not publish authorization evidence. The initial PR iOS job was cancelled before steps started; the exact-head rerun in attempt 2 passed. No current failed step or infrastructure failure was observed.

## 6. Independently downloaded candidate bundle

GitHub Actions PR artifact 16211210696 was downloaded and independently inspected:
- Size: 36,591,546 bytes.
- GitHub digest and recomputed outer SHA-256: a823cadb1e92e047e8f3d4adb26ad9b460bec9415eac87a5199c3ad9c39d317d.
- Outer ZIP integrity: pass; 21 entries total.
- Exactly 20 payloads plus SHA256SUMS.txt; 20 unique manifest paths exactly match the payload set; all 20 payload hashes recompute successfully.
- All five nested archives inspected (Android AAR, iOS XCFramework, SDK docs, Cargo notices, Android component license evidence) pass ZIP integrity.
- SPDX SBOM: SPDX-2.3, 44 packages.
- Android component inventory: 185 rows, 171 resolved Maven/Gradle coordinates; summary records 18 rows with NOASSERTION declarations, 111 resolved modules without copied license/NOTICE text, and all 5 expected Android SDK package metadata entries present. SDK accepted-license hashes are explicitly not treated as full license texts.
- Cargo metadata records 40 unresolved Cargo license-scan items, primarily depth-cap omissions in libc 0.2.191; the external libc row has license_files=NOT_FOUND. The publish validator intentionally rejects registry/git Cargo rows with missing license text. These are unresolved evidence/readiness items, not permission to bypass the check.
- release-build-provenance.txt binds source_sha to 9977ed38736cd5e0aa8b56167c6317fc0f6204bc, but build_event is pull_request, build_ref is refs/pull/9/merge and build_sha is the PR merge ref SHA 4034d68e2dd55e7ccf070b8f6c6c26758b438cea. This is a PR candidate bundle, not a successful workflow_dispatch build from main and is not publishable release input.

The bundle is structurally valid, but its review-key mismatch is deterministically incompatible with the current release validator.

## 7. Source-rights, fixture, license and release gates

All four canonical external gates remain OPEN:
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

Retained external findings remain open:
- RGL-001 P1 — upstream source/reuse and redistribution rights have not been established.
- RGL-002 P1 — complete per-file fixture origin, authorship and redistribution evidence has not been established.
- RGL-004 P2 — exact toolchain/build-tool license terms and NOTICE/attribution disposition remain open.

On current main, docs/RELEASE_RIGHTS_APPROVAL.md and docs/RELEASE_LICENSE_DISPOSITION.json both return 404. The candidate RELEASE_RIGHTS_INVENTORY.md keeps all four gates OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. The branch-protection endpoint is not accessible to this integration; no authorization or protection state is inferred from that failure.

No source-rights grant, fixture clearance, signed independent license disposition, maintainer exact-tag approval, merge authorization, tag authorization, release authorization or DONE authorization was found. Keep the PR DRAFT. Do not merge, tag, publish, or mark DONE.

## 8. Decision and next action

**Decision: RETURN_TO_DEVELOPER.**

DEVELOPER must address RGL-014, RGL-015 and RGL-016 as one remediation batch on the existing branch and PR #9. Do not create another branch, auxiliary PR or audit branch. Preserve all current KEEP entries, tests and resource bounds; add the missing adversarial and producer-consumer integration tests. The new exact code SHA must pass all applicable CI and be submitted to a fresh independent AUDITOR.

The external findings RGL-001, RGL-002 and RGL-004 remain separate work. The four release gates must remain OPEN until supported external evidence and the required protected-main approval/disposition records exist. Code-level remediation cannot self-close those gates.

Counters preserved from the previous checkpoint: root_attempt_count=216, strategy_switch_count=35, infra_failure_count=3, same_root_failure_streak=0. The Auditor did not run local Rust/Cargo/Gradle/Xcode toolchains; exact-head GitHub CI and independent artifact/source inspection are the available evidence. Retired M6/M7/M8 branch cleanup remains deferred and is not a gate.
