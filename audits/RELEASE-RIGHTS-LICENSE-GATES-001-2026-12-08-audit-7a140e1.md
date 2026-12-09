# Independent Auditor Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: xiaobei206/beixiaoguo-core-rust
- Role: independent AUDITOR
- Audit timestamp (UTC): 2026-12-09T00:21:35Z
- Audited candidate SHA: 7a140e176c15d15cd770862b0c43eea859711f0a
- Main/base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9, OPEN / DRAFT / unmerged; base main; exact head 7a140e176c15d15cd770862b0c43eea859711f0a
- rotator-state HEAD before this audit write: 203a345327ca10d5c71f62edf3836ea59de8119b
- Decision: RETURN_TO_DEVELOPER_FOR_P1_REMEDIATION
- Candidate-code findings: P0 = 0; P1 = 1; P2 = 1

This is a technical audit of the exact candidate, its full current PR scope, exact-head CI and independently downloaded candidate bundles. It is not a legal opinion, source-rights grant, independent license disposition, maintainer authorization, merge approval, tag approval, publication permission, or DONE decision.

## 1. Executive result

The final candidate's required automated checks are green, and both the pull-request and branch-push release-candidate bundles were downloaded and independently verified. Prior findings RGL-011 through RGL-025 were rechecked against current code/tests and candidate evidence; their specified fixes remain present. The current SPDX parser validates the special-value grouping and operator rules and uses pinned SPDX license/exception identifier data; the earlier slash-expression issue is not observed in this candidate.

One P1 remains in the Android/Gradle archive-path policy: POSIX path validation accepts components such as ".. " with trailing ASCII spaces. Standard Windows path handling strips trailing ASCII spaces and periods from path components, so a crafted archive member can become a parent-directory component when the emitted evidence ZIP is extracted on Windows. This is a distinct bypass of the prior backslash traversal fix and means the archive's portable-path guarantee is incomplete.

One P2 evidence-completeness issue remains in the Cargo license scanner: a symlinked directory whose name is not one of the known license-directory names is skipped without setting collection_incomplete or adding an unresolved item. If a root LICENSE is present alongside such a link to a directory containing a NOTICE file, the package can still be described as completely collected even though the symlink subtree was never inspected.

The candidate must return to DEVELOPER for one combined remediation batch on the existing branch and PR #9. Do not create another branch or PR. The four external source-rights/license gates remain OPEN. No merge, approval-file creation, tag, publication, or DONE transition is authorized.

## 2. Live refs, scope and baselines

Immediately before this report was persisted, live GitHub reads confirmed:

- main HEAD: 8e713ab94963be450059e11098081e382c3ea08a.
- rotator-state HEAD: 203a345327ca10d5c71f62edf3836ea59de8119b; state blob 264b71618d0d3af053362b6691f3305c46c71ae6.
- candidate branch HEAD: 7a140e176c15d15cd770862b0c43eea859711f0a.
- PR #9: OPEN / DRAFT / unmerged, base SHA 8e713ab94963be450059e11098081e382c3ea08a, head SHA exactly 7a140e176c15d15cd770862b0c43eea859711f0a, 12 changed paths (+5,062 / -29).
- The open-PR enumeration contains only PR #9.
- The retained M6/M7/M8 branch refs are historical/retired and are not additional active Milestone work. Cleanup remains deferred and is not a gate.

The complete candidate path set is:

1. .github/workflows/release.yml
2. bindings/scripts/bounded_scan.py
3. bindings/scripts/collect-gradle-license-inventory.py
4. bindings/scripts/package-headers-docs.sh
5. bindings/scripts/requirements-spdx-validation.txt
6. bindings/scripts/spdx_sbom.py
7. bindings/scripts/test-gradle-license-inventory.py
8. bindings/scripts/test-package-headers-docs.sh
9. bindings/scripts/test-release-authorization.py
10. bindings/scripts/test-spdx-sbom.py
11. bindings/scripts/validate-release-authorization.py
12. docs/RELEASE_RIGHTS_INVENTORY.md

The full diff is limited to release workflow/configuration, bounded license-evidence collection and packaging, SPDX validation, regression tests and the rights inventory. It does not change Rust production crates, Go implementation, fixtures, KEEPs, docs/PARITY_MATRIX.md or docs/PARITY_ACCEPTANCE.md.

Main baselines rechecked:
- docs/ROTATOR_AUTOMATION_POLICY.md: 07a1b8a0f75e8ddec729cee506679f70a8fdc1ea
- AGENTS.md: 6c92e2aff221f6f142d807a58de44d1833a7491f
- docs/ROADMAP.md: f253016efb6e9f028188d860b87def78e515cfff
- docs/PARITY_MATRIX.md: 27354bd84ee3c1fc9a62dee9c90d01c86593638d
- docs/PARITY_ACCEPTANCE.md: 03223e3330557d4bd5f27db6c3ab5c0578b57f0f
- docs/GO_API_INVENTORY.md: 58e26b15fdb83646de5e5ec8e93308cdef5e3dfc
- docs/PROJECT_CHARTER.md: bf25f65eb6fdde82d5e7c0a38c6b4763f2e174aa
- fixtures/m8/fixture_manifest.json: 5755b27f9eb3b2be2cbad02ca2e8d73073556e79

No KEEP deletion or weakening was found in the candidate diff.

## 3. Exact-head CI evidence

The following live workflow runs were queried for candidate SHA 7a140e176c15d15cd770862b0c43eea859711f0a. Every listed PR/push run reports that exact head SHA; all required non-publishing jobs completed successfully.

| Workflow / event | Run | Jobs | Result |
|---|---:|---|---|
| Rust Fast CI / pull_request | 48192161240 | 147922510367 | SUCCESS |
| Release Core SDK / pull_request | 48192161376 | verify 147922510481; Android 147923753859; iOS 147923753293; freeze 147925899962 | All SUCCESS |
| Mobile Bindings CI / pull_request | 48192161243 | Android 147922673718; iOS 147922674040 | Both SUCCESS |
| Release Core SDK / push | 48192149912 | verify 147922474738; Android 147923821908; iOS 147923821785; freeze 147925658363 | All SUCCESS |

The Rust job passed panic/unsafe policy, Format, Clippy, Build, Test, M8 fixture/package contract and dependency/license/advisory checks. Both Release verify jobs passed Format, Clippy, locked workspace build/test, parity verifiers M1–M8, dependency advisories/bans/licenses/sources, generated C header/ABI validation, pinned SPDX installation and tests, release package generator tests, Android/Gradle collector tests, fail-closed authorization tests and SBOM/package generation. Android jobs passed AAR build/inspection and Gradle dependency/toolchain inventory; iOS jobs passed iOS 15 device/simulator XCFramework build and inspection. The Mobile Bindings CI jobs passed Android emulator/minified Release AAR consumer smoke and iOS simulator ABI/client lifecycle smoke. The Release publish jobs were SKIPPED on pull_request and ordinary branch-push events as expected; no publish was attempted.

No local Rust/Cargo/Gradle/Xcode commands are claimed. Build/test claims above are based on exact-SHA GitHub CI.

## 4. Independent candidate bundle verification

Two non-publishing candidate bundles were downloaded from the exact-SHA workflows and verified locally.

| Source | Run / artifact | Bytes | GitHub digest and recomputed outer ZIP SHA-256 |
|---|---:|---:|---|
| PR | run 48192161376 / artifact 16232660587 | 36,570,034 | sha256:939e60f0f2b9d956bf80b31a99f9aacf07044b4948a3fdaab88e4d6b280949fb |
| Branch push | run 48192149912 / artifact 16232397404 | 36,570,004 | sha256:7f5de2653663be980270456cb52c365caf2c46bd76ff47f685acdd73223ce246 |

For both archives, outer ZIP integrity passed; there are 21 unique entries (20 payloads plus SHA256SUMS.txt); the manifest has exactly 20 unique paths matching the payload set; all 20 payload SHA-256 values recompute correctly; and no duplicate outer paths were found. Nested Android AAR, iOS XCFramework ZIP, SDK-docs ZIP, Cargo third-party license ZIP and Android component license evidence ZIPs all passed integrity and duplicate-path checks. No unsafe inner paths were found in the currently produced bundles. This does not disprove latent path-normalization behavior for a malicious future dependency archive.

The PR bundle provenance correctly says event pull_request, ref refs/pull/9/merge, build run 48192161376 and merge build SHA 867271e42eb8597917650a6375f2d1151086345c. The push bundle provenance correctly says event push, branch ref refs/heads/rotator/release-pipeline-gates-20261208 and build run 48192149912. Neither is a publishable release input: policy requires a successful workflow_dispatch build from main bound to the selected exact source SHA.

Evidence extracted from these bundles:
- release-package-metadata.json source SHA and package version both bind to 7a140e176c15d15cd770862b0c43eea859711f0a; source_rights_status remains OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION.
- Cargo inventory contains 44 rows. One row, libc 0.2.191, has license_files=NOT_FOUND because the bounded nested scan reported 40 skipped subtrees at the configured depth limit. This is a visible unresolved item, not approval and not a false clean scan; the publish validator correctly fails closed on unresolved registry/Git Cargo license text.
- Android component inventory contains 182 rows and 168 resolved Gradle coordinates; 15 rows have NOASSERTION license metadata, 112 resolved modules lack copied license/NOTICE text, and the generated summary records 73 license/NOTICE texts copied. Review status remains OPEN_PENDING_INDEPENDENT_REVIEW. All 182 review keys are unique and match the stable producer/validator four-field identity.

## 5. Findings

### RGL-026 — P1 — Windows trailing-space/dot normalization can bypass portable ZIP traversal checks

**Locations**
- bindings/scripts/collect-gradle-license-inventory.py:238-250, safe_archive_member_path.
- bindings/scripts/collect-gradle-license-inventory.py:253-270, license/NOTICE candidate classification.
- bindings/scripts/collect-gradle-license-inventory.py:598-609, final outer ZIP path construction and validation.
- bindings/scripts/test-gradle-license-inventory.py:165-194, current unsafe path regression cases.

**Evidence and reproduction**

safe_archive_member_path rejects a backslash, a leading slash, drive-prefix syntax, control characters and path components that are exactly empty, "." or "..". It then compares PurePosixPath.as_posix() to the original name. These checks do not reject a component ending in ASCII space or period. Consequently the predicate accepts a candidate such as:

~~~text
META-INF/NOTICE/.. /.. /.. /.. /.. /.. /NOTICE.txt
~~~

Every ".. " component is different from the exact POSIX string "..", so the current split-component check passes; the final basename starts with NOTICE and is classified as a license/NOTICE candidate. The collector then prepends gradle-third-party/<coordinate>/<archive> and validates the joined name using the same POSIX-only policy, so that final check also accepts it.

Standard Windows path processing removes trailing ASCII spaces and periods from path components (see Microsoft Learn, Naming Files, Paths, and Namespaces: https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file; and Support for Whitespace characters in File and Folder names: https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/file-folder-name-whitespace-characters). When a ZIP consumer uses ordinary Win32 path semantics, each ".. " component can become a parent component. With enough such components, the emitted member can normalize above the selected extraction directory. The current tests cover backslashes, literal ../, absolute paths, drive-like paths, empty and dot segments and controls, but not Windows trailing-space/dot aliases.

This is a latent path-handling vulnerability reachable from a crafted resolved JAR/AAR/ZIP. It was not observed in either current candidate artifact, whose ZIP members were independently enumerated and checked. The absence of a malicious member in current bundles does not close the input-path vulnerability.

**Impact**

A downstream Windows consumer extracting the published Android component license/NOTICE ZIP may write a crafted license file outside its chosen extraction root. The current backslash-path fix is not sufficient to establish a portable path policy.

**Required closure**
1. Extend the portable component policy to reject trailing ASCII spaces and periods and any component that normalizes under Windows rules to empty, "." or ".."; consider rejecting other Windows-invalid/reserved components to keep the policy explicitly portable.
2. Apply the same validation to the complete final outer ZIP member name after joining the archive root and input member path. The check must not rely on POSIX normalization alone.
3. Add synthetic JAR/ZIP regression members with one and multiple ".. " components plus trailing-dot variants, ending in an otherwise recognized LICENSE/NOTICE file; assert the unsafe member is not emitted and the component is marked unresolved/unsafe.
4. Preserve the existing backslash, forward-slash traversal, absolute, drive-prefix, empty/dot segment, control-character and benign nested LICENSE/NOTICE tests.
5. Run all collector tests and full exact-SHA CI on the new candidate before independent re-audit.

### RGL-027 — P2 — Non-license-named symlink directory can hide nested NOTICE without an unresolved marker

**Locations**
- bindings/scripts/package-headers-docs.sh:309-326, directory and symlink handling.
- bindings/scripts/package-headers-docs.sh:430-434, complete/incomplete inventory path reporting.
- bindings/scripts/test-package-headers-docs.sh:80-112 and 179-245, current symlink and nested-license fixtures.

**Evidence and reproduction**

The directory branch sets collection_incomplete and adds an unresolved diagnostic for a symlink only when the symlink's own name belongs to LICENSE_DIRECTORY_NAMES. A symlink directory named something ordinary such as docs-link or vendor-link is skipped at line 326 without an unresolved diagnostic. The scanner does not follow it, which is correct for safety, but it also does not record that a subtree was omitted. If the same package has a root LICENSE plus docs-link pointing to a directory containing NOTICE, the root license is collected and no other scan issue need set collection_incomplete; the TSV may then list the root license as complete while the nested NOTICE was never inspected.

The current synthetic suite includes a symlinked NOTICE file under an actual licenses directory, but it does not include a non-license-named symlink directory beside a root LICENSE. The code path is therefore not covered by the existing fixture.

**Impact**

The machine-generated Cargo inventory and third-party notice bundle can omit a possible NOTICE/license subtree without recording incomplete evidence. This is an evidence-completeness gap, not an observed omission from the currently downloaded candidate bundles.

**Required closure**
1. Continue to skip symlink directories without following them, but record any non-excluded symlink directory as an incomplete/unresolved scan unless the policy has an explicit, tested reason it is safe to ignore.
2. Add a synthetic package containing a root LICENSE and an arbitrary-named symlink to an external directory containing NOTICE; assert the external text is never copied, the package inventory is NOT_FOUND/incomplete, and an unresolved item names the skipped symlink.
3. Verify existing declared license_file, ordinary nested license, symlink file, backslash, deep subtree, wide directory, sibling preservation and output ownership tests remain intact.

## 6. Recheck of prior candidate findings

The previous exact-SHA findings have been rechecked against current code, synthetic tests, current artifact contents and exact-head CI. The following specified remediations remain present:

- RGL-011 through RGL-013: backslash/traversal handling, bounded Cargo nested scanning and stable Gradle review identity. The new RGL-026 is a remaining Windows path normalization variant not covered by that prior check.
- RGL-014 through RGL-016: Cargo portable-path checks for the previously reported backslash case; shared four-field producer/validator review keys with evidence separately hash-bound; bounded Gradle omission counters/samples and explicit incomplete statuses.
- RGL-017 through RGL-020: compressed archive and aggregate budgets, bounded central-directory preflight/member counts, streamed actual-output-bounded reads with declared-size/CRC failure handling, fail-closed member read errors, deterministic bounded archive path enumeration.
- RGL-021 through RGL-024: legacy Cargo license expressions are normalized to valid SPDX forms; rich Gradle version constraints are not emitted as fake coordinates; POM scanning is bounded/fail-closed; Cargo directory scanning tracks all skipped depth-cap subtrees.
- RGL-025: parser node kinds no longer allow NONE/NOASSERTION to be hidden by parentheses or mixed into AND/OR; license and exception identifiers are checked against the pinned SPDX identifier data; negative tests cover unknown IDs, malformed references and invalid grouping. Current exact CI ran the SPDX test step successfully.

These checks close the cited earlier technical cases only within their recorded scope. RGL-026 shows that the portable archive path guarantee still needs a stricter cross-platform component policy; RGL-027 is a separate Cargo evidence-completeness issue.

## 7. External rights and publication gates remain open

The candidate's docs/RELEASE_RIGHTS_INVENTORY.md explicitly remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. The following gates must remain OPEN:

- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE — upstream source/reuse/redistribution rights.
- PM-FIXTURE-029_GLOBAL_AUDIT — origin, authorship and redistribution rights for the full fixture corpus.
- resolved_build_tool_license_gate — independent review of resolved dependencies and build/native tools.
- NOTICE_ATTRIBUTION_GATE — applicable third-party NOTICE and attribution obligations.

RGL-001 P1 (upstream source rights), RGL-002 P1 (fixture provenance/rights), and RGL-004 P2 (build-tool/license/NOTICE) remain external blockers. The files docs/RELEASE_RIGHTS_APPROVAL.md and docs/RELEASE_LICENSE_DISPOSITION.json are absent from main and must not be created by the Auditor.

A fresh live GitHub branch lookup also reported main as protected=false with protection.enabled=false. The publishing workflow's validator requires at least one approving pull-request review, stale-review dismissal, last-push approval and administrator enforcement. Thus the current live repository protection configuration is an additional operational publication blocker. No branch-protection setting was changed in this audit. This is a fail-closed configuration prerequisite, not a claim that the candidate CI failed.

No source-rights approval, fixture clearance, independent license disposition or maintainer exact-tag approval was found. No tag or public Release was created. No candidate merge or publication is authorized.

## 8. Decision and required next action

**Decision: RETURN_TO_DEVELOPER_FOR_P1_REMEDIATION.**

Return RGL-026 and RGL-027 as one remediation batch on the existing candidate branch rotator/release-pipeline-gates-20261208 and existing PR #9. Keep PR #9 Draft. Preserve all current KEEPs, prior RGL-014 through RGL-025 fixes, all archive/output/resource caps, the fail-closed publish guard, exact artifact binding and all four OPEN rights/license gates. After the batch, verify the exact new head, enumerate its current PR/push/Rust/Mobile CI jobs and steps, rebuild and independently hash the non-publishing candidate bundle, then return the new exact SHA to an independent AUDITOR. Do not reuse this old SHA's CI or artifact as acceptance evidence for changed code.

Counters are unchanged: root_attempt_count=221, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0; failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001. No local Rust/Cargo/Gradle/Xcode command is claimed. Branch cleanup remains CLEANUP_DEFERRED and is not a gate.
