# Developer-to-Auditor Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-08T20:07:35Z
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure_group_id: RELEASE-RIGHTS-LICENSE-GATES-001
- Transition: **DEVELOPER → independent AUDITOR**
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT / unmerged
- Base / main SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Exact candidate branch and PR head: 9977ed38736cd5e0aa8b56167c6317fc0f6204bc
- Candidate diff: 8 files, +3,491 / -29; no removed paths.
- Decision: **Developer remediation batch complete; exact-head CI and PR candidate bundle independently checked; fresh exact-SHA audit required.**
- Current-SHA audit findings: **UNASSESSED**. Do not reuse findings counts or a pass from any older SHA.
- Merge, tag, publication and DONE authorization: **false**.

## 1. Live repository, branch and PR facts

- main: 8e713ab94963be450059e11098081e382c3ea08a.
- PR #9: OPEN / DRAFT, base main at 8e713ab94963be450059e11098081e382c3ea08a, head 9977ed38736cd5e0aa8b56167c6317fc0f6204bc, mergeable reported true, unmerged.
- Only open PR: #9.
- Active Release remediation branch: rotator/release-pipeline-gates-20261208.
- Retired, merged refs retained without blocking work:
  - M6 rotator/m6-runtime-rpc-20261207 @ c47dcfcb69d797f5c500ba37d1742d05f85f89cf; PR #6 merged at cc506ea971d3c4599c87c7f04a8f02de94a52d37.
  - M7 rotator/m7-ffi-mobile-bindings-20261207 @ ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb; PR #7 merged at 5bf7a6325001b95307760f2cfc32022947fa1570.
  - M8 rotator/m8-full-audit-release-gates-20261208 @ 6ff165347233b5b135d9977a50781e4444526770; PR #8 merged at 8b1805a2a188476d87bc29cfab76491b77c0c921.
- Permanent refs: main, rotator-state. Retired-branch cleanup remains CLEANUP_DEFERRED, not a gate.

The current eight-file diff is:
1. .github/workflows/release.yml
2. bindings/scripts/collect-gradle-license-inventory.py
3. bindings/scripts/package-headers-docs.sh
4. bindings/scripts/test-gradle-license-inventory.py
5. bindings/scripts/test-package-headers-docs.sh
6. bindings/scripts/test-release-authorization.py
7. bindings/scripts/validate-release-authorization.py
8. docs/RELEASE_RIGHTS_INVENTORY.md

## 2. Live main baselines

| Path | Blob SHA |
|---|---|
| docs/ROTATOR_AUTOMATION_POLICY.md | 07a1b8a0f75e8ddec729cee506679f70a8fdc1ea |
| AGENTS.md | 6c92e2aff221f6f142d807a58de44d1833a7491f |
| docs/ROADMAP.md | f253016efb6e9f028188d860b87def78e515cfff |
| docs/PARITY_MATRIX.md | 27354bd84ee3c1fc9a62dee9c0d01c86593638d |
| docs/PARITY_ACCEPTANCE.md | 03223e3330557d4bd5f27db6c3ab5c0578b57f0f |
| docs/GO_API_INVENTORY.md | 58e26b15fdb83646de5e5ec8e93308cdef5e3dfc |

The parity matrix still identifies itself as an M0 Developer draft awaiting independent freeze; do not treat it as frozen parity proof.

Exact candidate file blob SHAs:

| Path | Blob SHA |
|---|---|
| .github/workflows/release.yml | 6daced485023a0609a4dd11f136376f533b6b15e |
| bindings/scripts/collect-gradle-license-inventory.py | 47f388bbdde599b1fefce460c04f406c5135f105 |
| bindings/scripts/package-headers-docs.sh | 2e21e9547b1f5095302465dda0dc25762418944e |
| bindings/scripts/test-gradle-license-inventory.py | e71f3a20b18d74dd6925828da69d3a3640ec1fb6 |
| bindings/scripts/test-package-headers-docs.sh | feb6f2174f5deb7353de51f134a2e7fb3580c10c |
| bindings/scripts/test-release-authorization.py | 0dab6272ee9fb0dc917e2d7fe48c947188e99311 |
| bindings/scripts/validate-release-authorization.py | 8d7fbd752dcf2b673af579ab160d757e48ee1466 |
| docs/RELEASE_RIGHTS_INVENTORY.md | 8f18290c4c5e4b52f0c6f27839a5d04f21cc1580 |

## 3. Prior audit and one-batch remediation

Prior exact-SHA audit: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-f09a801.md, blob 26b7a1f3caca22c3d5b745a5803c4049c8bc252d, audited superseded SHA f09a80131b9778493b4859e40b8c0a3bc7662e51. That report returned the candidate with P0=0, P1=1, P2=2. Its Auditor-to-Developer handoff is handoffs/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-auditor-to-developer-f09a801.md, blob fd565b7dd31a57454e68826905068d26571877cc.

The current single remediation batch addresses:

### RGL-011 — previous P1, portable ZIP archive path safety
The collector now uses safe_archive_member_path before classifying ZIP members and again after constructing the outer evidence-ZIP path. The checked policy rejects backslashes, absolute paths, drive-prefixed paths, control characters, empty/dot/dot-dot segments and non-canonical POSIX names. The final path is checked beneath the intended gradle-third-party/<component>/<artifact> prefix. Unsafe members are omitted and surfaced as unresolved inventory evidence.

Synthetic test test_unsafe_zip_member_paths_are_omitted_and_recorded creates entries for backslash traversal, forward-slash traversal, absolute and drive-like paths, duplicate separators, dot components and control characters, while asserting safe LICENSE/NOTICE entries remain.

### RGL-012 — previous P2, bounded Cargo license scan completeness
The Cargo license scan retains its depth, entry-count, per-file, per-package file-count and total-byte bounds. At the configured depth boundary it now records all safe non-excluded pruned subtrees by relative path, marks collection incomplete, and emits unresolved items even where the pruned directory name is not a conventional license-directory name.

The synthetic package fixture includes a root LICENSE plus a deep NOTICE under arbitrary a/b/c/d/e directories; test assertions require the skipped subtree to appear in unresolved package metadata. Existing license_file, path traversal, symlink, sibling-output, file-size and archive safety checks remain present.

### RGL-013 — previous P2, stable Gradle review identity
review_key_for_row hashes only component_type, coordinate, version, and scope. Report path/line references remain in source_evidence; full source report SHA-256 values are retained separately in the summary. The regression changes only timing/footer text and proves report hash changes while evidence reference and review key remain stable; component type, coordinate, version or scope changes produce a different key.

These are Developer implementation claims, not audit conclusions. Independently inspect the exact current source and test lines and re-evaluate each issue; do not mark RGL-011/012/013 closed merely because the tests or CI are green.

## 4. Exact candidate SHA CI

All runs below bind to code SHA 9977ed38736cd5e0aa8b56167c6317fc0f6204bc.

| Workflow | Run / job | Result |
|---|---|---|
| Rust Fast CI PR | run 48145351936, job 147757727990 | completed / success |
| Mobile Bindings CI PR | run 48145351825; Android 147757904315, iOS 147757905277 | completed / success; Android emulator and minified Release AAR smoke; iOS XCFramework and simulator ABI/client lifecycle smoke |
| Release Core SDK PR | run 48145351745, attempt 2 | completed / success; verify 147757727564, Android 147759443915, iOS 147771698692, freeze 147773795213 all completed / success |
| Release Core SDK branch push | run 48145337598 | completed / success; verify 147757677884, Android 147759391325, iOS 147759391253, freeze 147762367777 all completed / success |

On the Release Core SDK PR verify job, Format, Clippy, locked workspace Build/Test, parity-cli verify-m1 through verify-m8, cargo-deny advisory/ban/license/source checks, generated C header/ABI verification, package generator tests, Gradle inventory tests, fail-closed release authorization tests, docs and SPDX SBOM all succeeded. The workflow_dispatch-only input validation step was skipped as expected for the PR event. Android AAR and Gradle inventory collection succeeded; iOS 15 device/simulator XCFramework and Apple toolchain inventory succeeded; the final bundle freeze and payload validation job succeeded. PR publish-only was skipped by the PR guard; branch-push publish was skipped by the non-tag branch guard.

The first PR iOS job 147759444017 was cancelled before any step started; the API exposed no job steps and its log blob returned NOT_FOUND. A job-only rerun created attempt 2 job 147771698692, which completed successfully. No code failure or infrastructure root cause was established for the initial cancellation; counters were not incremented or reclassified.

## 5. PR-run candidate bundle — independently downloaded and verified

- Workflow run: 48145351745, attempt 2.
- Freeze job: 147773795213, completed / success.
- Artifact: release-candidate-bundle, ID 16211210696.
- Size: 36,591,546 bytes.
- GitHub artifact digest: sha256:a823cadb1e92e047e8f3d4adb26ad9b460bec9415eac87a5199c3ad9c39d317d.
- Recomputed outer ZIP SHA-256: a823cadb1e92e047e8f3d4adb26ad9b460bec9415eac87a5199c3ad9c39d317d (matches GitHub).
- ZIP integrity: PASS; 21 entries = exactly 20 payload files + SHA256SUMS.txt.
- Manifest: 20 unique rows; its set exactly matches the 20 payload paths; all 20 payload SHA-256 values recomputed and passed.
- Nested ZIP integrity: Android AAR (12 entries), iOS XCFramework archive (12), SDK docs archive (8), third-party license/NOTICE archive (76), Android component-license evidence archive (82) all PASS.
- SPDX SBOM: SPDX-2.3, 44 packages.
- Package metadata source SHA: 9977ed38736cd5e0aa8b56167c6317fc0f6204bc; package version candidate-9977ed38736cd5e0aa8b56167c6317fc0f6204bc; source_rights_status=OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION.
- Provenance file SHA-256: 563139dd6c9c7981cdc643366394f592bbf99a08ac4b99d7d314cccc1c768cc5.
- Provenance content binds source SHA 9977ed..., build run ID 48145351745, event pull_request, ref refs/pull/9/merge, merge-build SHA 4034d68e2dd55e7ccf070b8f6c6c26758b438cea, workflow blob 6daced485023a0609a4dd11f136376f533b6b15e, and validator blob 8d7fbd752dcf2b673af579ab160d757e48ee1466.
- This artifact is PR-run non-publishing evidence; it is not the required eventual workflow_dispatch-from-main build artifact and is not authorized for public distribution.

Branch-push bundle 16208249949 remains independently recorded as verified in the preceding Developer checkpoint (20 payloads, matching manifest, 20/20 hashes, source SHA exact); the PR-run artifact above was separately downloaded and reverified for this current task.

## 6. Rights / license status — unchanged and blocking publication

The candidate rights inventory is blob 8f18290c4c5e4b52f0c6f27839a5d04f21cc1580. All four gates remain OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION:
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

Retained external findings:
- RGL-001 P1: upstream source reuse/redistribution rights not established.
- RGL-002 P1: per-file provenance/authorship/redistribution audit for the full fixture corpus incomplete.
- RGL-004 P2: resolved build/toolchain license and NOTICE/attribution review outstanding.

The Android license inventory retains unresolved metadata/text and OPEN_PENDING_INDEPENDENT_REVIEW. Repository MIT declaration, cargo-deny output, CI, generated SBOM, fixture markers, artifact hashes or a technical audit do not establish source rights or license approval. No rights approval/disposition document has been created; no gate has been closed; no tag, Release or public SDK assets have been created.

## 7. Required independent Auditor actions

Re-fetch current main, rotator-state, active branch, PR metadata/body, full eight-file diff and every current file blob at exact SHA 9977ed38736cd5e0aa8b56167c6317fc0f6204bc. Independently verify run/job/step evidence and, if needed, download the immutable PR artifact ID 16211210696 and recompute all checksums.

Audit and report findings as P0/P1/P2 with stable IDs, path/line, evidence, impact, reproduction and exact closure criteria. At minimum:
1. Reassess RGL-011 cross-platform archive path safety and ZIP writer behavior, including crafted archive input, outer path root confinement and unresolved evidence reporting.
2. Reassess RGL-012 depth-cap subtree completeness, all retained scan resource bounds, symlink and traversal semantics, license_file behavior and regression assertions.
3. Reassess RGL-013 stable review identity, preservation of per-run evidence, and component identity differentiation.
4. Recheck previously claimed RGL-005 through RGL-010 validator/workflow remediations and their tests against the complete new diff, not just snippets.
5. Inspect fail-closed release workflow sequencing, immutable build artifact selection/digest, source SHA and tag binding, same protected-main authorization snapshot, stale-review/branch-protection API checks, exact payload set and post-publication byte comparison. Distinguish validator logic from actual repository branch protection; an API 403 proves neither presence nor absence.
6. Inspect all third-party source and fixture lineage/rights, dependency/toolchain license evidence, SPDX, LICENSE/NOTICE/attribution and unresolved rows. Do not treat automated evidence as legal permission.
7. Check the 20-payload set and nested archive contents, source/build provenance, artifact digest equality, and the difference between PR candidate evidence and the eventual workflow_dispatch-from-main publishing build.

A technical Auditor may recommend technical acceptance only; cannot issue rights grants or maintainer authorization. Do not close any of the four rights/license gates based on this audit unless independently supplied authorization and complete scope evidence justify it.

## 8. Role boundary, counters and next transition

- Current code SHA is unaudited; new P0/P1/P2 counts remain unknown.
- Prior report for superseded SHA f09a801... is historical only; its P0=0/P1=1/P2=2 is not this candidate's finding count.
- Counters preserved: root_attempt_count=216, strategy_switch_count=35, infra_failure_count=3, same_root_failure_streak=0. The unexplained first iOS job cancellation was followed by a successful job-only rerun and did not increment a failure counter.
- Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in the Rotator environment; no local command execution is claimed.
- Historical branch cleanup remains deferred and is not a gate.
- background_worker=NONE; Rotator is a per-call execution node.

**Next role: independent AUDITOR.** Do not modify production code/tests, do not merge, do not change PR out of draft, do not tag, do not publish, do not create approval records, do not close rights/license gates and do not mark DONE.
