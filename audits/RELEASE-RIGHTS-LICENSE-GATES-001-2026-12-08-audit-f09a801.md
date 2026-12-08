# Independent Auditor Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: RELEASE-RIGHTS-LICENSE-GATES-001
- Role: independent AUDITOR
- Audit timestamp (UTC): 2026-12-08T19:29:35Z
- Audited code SHA: f09a80131b9778493b4859e40b8c0a3bc7662e51
- Main/base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9, OPEN / DRAFT, base main, exact head f09a80131b9778493b4859e40b8c0a3bc7662e51
- Candidate diff: 8 files, +3,346 / -29
- Decision: **RETURN_TO_DEVELOPER**
- New candidate finding totals: **P0 = 0, P1 = 1, P2 = 2**

This report audits the exact current candidate SHA. The Auditor did not modify production code, tests, fixtures, workflow files, or the candidate PR. Report and handoff are recorded on rotator-state. This is a technical audit, not a source-rights grant, legal opinion, license approval, maintainer authorization, or approval to merge/tag/publish.

## 1. Executive result

The candidate has substantial, verified release-pipeline improvements. The exact candidate SHA passes Rust Fast CI, Android and iOS Mobile Bindings CI, Release Core SDK verification/build/assembly, and the current PR/branch-push workflows. Both candidate bundles were independently downloaded from GitHub; each has 21 ZIP entries (20 payloads plus SHA256SUMS.txt), passes ZIP integrity, has an exact 20-path manifest, and all 20 payload hashes recompute correctly. The nested Android AAR, iOS XCFramework ZIP, SDK-docs ZIP, Cargo third-party licenses ZIP and Android component license ZIP are also readable and pass their nested ZIP integrity checks.

However, one P1 security issue remains in the Android/Gradle license collector: a crafted dependency archive entry using backslashes can bypass the POSIX traversal check and be copied into the published license-evidence ZIP with a path that Windows extractors normalize outside the extraction directory. Two P2 evidence-quality issues also remain: the Cargo nested license scan can silently prune arbitrary directories at its depth limit while reporting an apparently complete collection, and Gradle review keys churn across equivalent builds because volatile whole-report hashes are part of the row identity.

**The candidate must return to DEVELOPER for one remediation batch.** Once the batch is committed on the same Milestone/release branch, its new exact SHA must pass applicable CI and receive a fresh independent AUDITOR review. Do not merge this candidate.

## 2. Live repository, branch and PR facts

- main: 8e713ab94963be450059e11098081e382c3ea08a.
- rotator-state before this audit write: cf2f6ba4945a2a5471162201d109c60dc29ba18e.
- Candidate branch: rotator/release-pipeline-gates-20261208 at f09a80131b9778493b4859e40b8c0a3bc7662e51.
- PR #9: OPEN / DRAFT; base main at 8e713ab94963be450059e11098081e382c3ea08a; head at f09a80131b9778493b4859e40b8c0a3bc7662e51; not merged.
- Release workflow: .github/workflows/release.yml, immutable workflow ID 442972753; the live workflow API reports it active.
- Only one open PR was found: #9. PRs #6, #7 and #8 are closed/merged; their M6/M7/M8 refs remain as historical/retired refs. Their retained refs are not a gate and were not deleted. Cleanup remains CLEANUP_DEFERRED; no deletion attempt is claimed.
- No other active Milestone PR/work branch was found. The only current active work is the release gate remediation branch.
- Candidate PR diff contains exactly:
  .github/workflows/release.yml;
  bindings/scripts/collect-gradle-license-inventory.py;
  bindings/scripts/package-headers-docs.sh;
  bindings/scripts/test-gradle-license-inventory.py;
  bindings/scripts/test-package-headers-docs.sh;
  bindings/scripts/test-release-authorization.py;
  bindings/scripts/validate-release-authorization.py;
  docs/RELEASE_RIGHTS_INVENTORY.md.
- Main baselines re-read:
  - docs/ROTATOR_AUTOMATION_POLICY.md: 07a1b8a0f75e8ddec729cee506679f70a8fdc1ea
  - AGENTS.md: 6c92e2aff221f6f142d807a58de44d1833a7491f
  - docs/ROADMAP.md: f253016efb6e9f028188d860b87def78e515cfff
  - docs/PARITY_MATRIX.md: 27354bd84ee3c1fc9a62dee9c90d01c86593638d
  - docs/PARITY_ACCEPTANCE.md: 03223e3330557d4bd5f27db6c3ab5c0578b57f0f
  - docs/GO_API_INVENTORY.md: 58e26b15fdb83646de5e5ec8e93308cdef5e3dfc
  - docs/PROJECT_CHARTER.md: bf25f65eb6fdde82d5e7c0a38c6b4763f2e174aa
  - fixtures/m8/fixture_manifest.json: 5755b27f9eb3b2be2cbad02ca2e8d73073556e79
- The parity matrix still labels itself an M0 Developer draft awaiting independent freeze. It is not treated as a frozen audit baseline or proof that all source behavior has been independently accepted.
- The current developer-to-Auditor handoff on rotator-state was independently read. It points to this exact candidate and correctly retains all four release rights/license gates as OPEN.

## 3. Findings

### RGL-011 — P1 — Backslash archive entry permits Windows ZIP path traversal in Android license evidence

**Location**

- bindings/scripts/collect-gradle-license-inventory.py:148-160, especially 149-151 and 158-160.
- bindings/scripts/collect-gradle-license-inventory.py:182-202, especially 184 and 198-201.
- bindings/scripts/test-gradle-license-inventory.py: current ZIP extraction tests do not exercise backslash path traversal.

**Evidence**

is_license_notice_path constructs a PurePosixPath and rejects absolute paths and a POSIX path component equal to '..'. It does not reject a backslash. PurePosixPath treats backslash as an ordinary character, not a separator. A member name such as:

~~~text
LICENSE\..\..\..\..\..\escaped.txt
~~~

therefore has one POSIX path part, begins with the accepted "license" filename prefix, and is treated as a license file. collect_license_texts then constructs an outer ZIP path using PurePosixPath(info.filename).as_posix(); that preserves the backslashes. The outer archive member consequently contains a path equivalent to:

~~~text
gradle-third-party/<coordinate>/<artifact>/LICENSE\..\..\..\..\..\escaped.txt
~~~

Windows path normalization treats backslashes as separators. Applying Windows normalization to this emitted path yields a parent-relative path outside the extraction root (the five '..' components move above the archive extraction directory). The collector writes the unsafe member into android-component-license-files.zip without validating the final archive path against a staging root.

The Auditor reproduced the predicate behavior using the same PurePosixPath rules and confirmed the Windows path normalization result with ntpath.normpath. No such malicious entry was observed in the two current downloaded bundles; this is a latent path-handling vulnerability reachable from a crafted JAR/AAR/ZIP in the resolved Gradle cache.

**Impact**

A consumer or downstream tooling extracting the published Android component license/NOTICE ZIP on Windows may overwrite or create a file outside the chosen extraction directory. The input can originate from a resolved dependency archive. The issue is in an asset intentionally packaged for release and distribution, not merely in a local diagnostic.

**Required closure**

1. Reject any archive member name containing a backslash before license-file classification or output-path construction.
2. Validate every archive member path using a single portable POSIX policy: reject absolute paths, drive prefixes, empty/dot/dot-dot components, control characters and non-canonical separators.
3. Validate the final outer ZIP member name after joining all components; prove that its normalized path remains under the intended archive root. Do not rely on a consumer's platform-specific normalization.
4. Add synthetic JAR/ZIP regression entries with backslash traversal, forward-slash traversal, absolute paths, drive-like paths and benign nested LICENSE/NOTICE names. Assert unsafe entries are not included and are surfaced as unresolved/unsafe evidence rather than silently treated as complete.
5. Run the collector test suite and the full exact-SHA release CI after the batch.

### RGL-012 — P2 — Cargo license scan can silently omit deeper NOTICE files at its configured depth limit

**Location**

- bindings/scripts/package-headers-docs.sh:161-165 (scan limits).
- bindings/scripts/package-headers-docs.sh:250-288, especially 262-266, 269-288.
- bindings/scripts/package-headers-docs.sh:290-306.
- bindings/scripts/test-package-headers-docs.sh:77 onward; the current synthetic package covers a root LICENSE plus a shallow nested licenses/NOTICE and custom license_file, but not an arbitrary subtree extending beyond the scan depth.

**Evidence**

The scan limit is MAX_LICENSE_SCAN_DEPTH = 4. At or beyond that depth, depth_truncated is set only when a child directory's name itself belongs to LICENSE_DIRECTORY_NAMES. The same loop prunes all child directories when depth is not below the cap. Thus an arbitrary directory name at the boundary is pruned without setting depth_truncated or collection_incomplete, even though a deeper path may contain a conventional LICENSE/NOTICE file.

For example, a package can contain a root LICENSE and a deeper file at a/b/c/d/e/NOTICE. When the walk reaches depth 4, the child directory "e" is not one of the recognized license-directory names; it is pruned, the deeper NOTICE is never seen, and the already collected root LICENSE means the package still has a non-empty license file list. The inventory can therefore present the package as collected without recording that the bounded scan skipped a subtree.

This conflicts with the script's stated contract that scan-limit omissions remain unresolved. It is a completeness-reporting defect; the current downloaded bundle does not establish that any current dependency has this exact deep layout.

**Impact**

A conventional third-party NOTICE/license file can be absent from THIRD_PARTY_LICENSES_AND_NOTICES.zip while the Cargo inventory has a root LICENSE and no unresolved marker for the pruned subtree. This can leave the human license review incomplete.

**Required closure**

1. When the scanner prunes any non-excluded, non-symlink directory because of the depth cap, set collection_incomplete and record the package/path as unresolved. Do not only flag directories already named "licenses"/"legal"/"notice".
2. Keep the existing depth, entry, per-file and total-byte caps; do not remove or relax resource bounds.
3. Add a synthetic fixture with a root LICENSE and a conventional LICENSE/NOTICE below an arbitrary directory chain deeper than the configured limit; assert the package is marked incomplete and the skipped path is visible.
4. Verify existing declared license_file, symlink, path traversal and unrelated-sibling safety tests remain intact.

### RGL-013 — P2 — Gradle review keys are unstable across equivalent runs because volatile report hashes are part of identity

**Location**

- bindings/scripts/collect-gradle-license-inventory.py:56-70, especially 57-69.
- bindings/scripts/collect-gradle-license-inventory.py:257-260.
- bindings/scripts/test-gradle-license-inventory.py: current tests do not assert stable review keys across report-only volatility.

**Evidence**

parse_report computes a SHA-256 of the entire Gradle report and embeds it in source_evidence for every coordinate found in that report (path, line and whole-report SHA). review_key_for_row then hashes component_type, coordinate, version, scope and source_evidence. Therefore any unrelated report change modifies every row's key, even when the resolved component graph and row data are otherwise identical.

This is observable in the two downloaded bundles for the same exact code SHA f09a80131b9778493b4859e40b8c0a3bc7662e51:
- PR run 48128453238 / artifact 16201713296.
- Branch-push run 48128435831 / artifact 16201039969.
Both have 185 inventory rows. Exactly 171 rows change in source_evidence and the derived review_key; all other inventory columns remain unchanged. The 171 rows correspond to resolved Gradle coordinates. The three dependency reports differ in non-semantic completion-duration text (for example, build success 7s versus 10s, runtime 6s versus 9s, test 7s versus 11s). The toolchain report also records a different runner kernel image version. These changes alter each whole-report digest and thus every affected row key, although coordinate, version, scope, license declarations and text statuses remain the same.

The two bundles are internally consistent and each manifest verifies. Seven of 20 top-level payloads are byte-identical; 13 are run-scoped/different. The Android license summary remains stable at 171 resolved coordinates, 185 inventory rows, 81 cached license/NOTICE texts copied, 18 NOASSERTION declarations, 111 modules without copied license/NOTICE text, and 5/5 required SDK package records found. Review remains OPEN_PENDING_INDEPENDENT_REVIEW.

**Impact**

Review identity is not stable for the same dependency coordinate/scope across equivalent builds. This makes reviewed-key reconciliation unnecessarily dependent on runner timing and unrelated report bytes, and forces reviewers to remap the same components when the build is repeated. The exact bundle manifest and evidence hashes do still bind each individual build, so this is not reported as a present authorization bypass.

**Required closure**

1. Derive the stable row identity from stable component attributes (at minimum component_type, coordinate, version and scope).
2. Keep per-run source report hashes and line references as separate evidence fields; keep the exact report files bound by the disposition's evidence-file SHA-256 list.
3. Add a test that changes only report footer timing or unrelated report text while retaining the same resolved coordinates; assert stable row keys and changed report/evidence hashes.
4. Preserve exact-bundle binding and ensure changed component versions/scopes still produce different row identities.

## 4. Prior audit findings independently rechecked

The prior report on superseded SHA f420fc73b3f79aedc832103e538c47f81a3cc67d? No: the prior report audited f420fc73b3f79aedc832103e538c47f81a3cc67d? Correction: this current candidate is f09a80131b9778493b4859e40b8c0a3bc7662e51 and the prior report audited f420fc73b3f79aedc832103e538c47f81a3cc67d. This audit does not reuse that superseded report as evidence of the current SHA.

The following earlier findings are technically remediated on the exact current candidate:

- RGL-005 — exact workflow/run/artifact identity: validator binds the exact run ID, workflow_dispatch event, immutable workflow path and ID 442972753, success state, main branch, source SHA and selected artifact ID/name/digest. Tests reject incorrect workflow identity.
- RGL-006 — duplicate and contradictory authorization keys: duplicate key/value entries are rejected; the four canonical rights gates must appear exactly once in order; synthetic negative tests cover duplicated entries and contradictory top-level status.
- RGL-007 — package output ownership/safety: output is constrained to a dedicated child under the configured safe root; symlink/unowned output is rejected; synthetic sentinel checks prove unrelated sibling directories survive.
- RGL-008 — fresh-review protection contract: validator now requires at least one approving review, dismiss_stale_reviews=true and require_last_push_approval=true, plus administrator enforcement; synthetic positive/negative cases cover the fields.
- RGL-009 — rights summary consistency: top-level Status is canonical and must match the four gate values; duplicated/out-of-order gate declarations are rejected.
- RGL-010 — Cargo license_file and nested collection: the candidate now uses Cargo metadata's explicit license_file, bounded nested scanning and symlink/path checks; tests cover a root LICENSE plus shallow nested NOTICE and custom license file. The remaining depth-pruning false-negative is tracked separately as RGL-012.

These are code-level remediations only. They do not close any external rights/license gate.

## 5. Exact-SHA CI and pipeline evidence

All runs below are bound to exact candidate head SHA f09a80131b9778493b4859e40b8c0a3bc7662e51. Each current run/job response reports completed/success unless specifically identified as skipped:

| Workflow | Run / attempt | Exact-SHA jobs |
|---|---:|---|
| Rust Fast CI PR | 48128453218 / 1 | job 147697787415 success: unsafe/panic policy, Format, Clippy, Build, Test, M8 fixture/package checks, cargo-deny checks |
| Mobile Bindings PR | 48128453211 / 1 | Android job 147699701104 success, including AAR build, emulator and minified consumer smoke; iOS job 147699701671 success, including device/simulator XCFramework and simulator ABI/client-lifecycle smoke |
| Release Core SDK PR | 48128453238 / 3 | exact-source verify 147721530124 success; Android 147721531235 success; iOS 147721528408 success; candidate bundle 147723757391 success; publish job 147721531364 correctly skipped by PR guard |
| Release Core SDK branch push | 48128435831 / 4 | exact-source verify 147724639851 success; Android 147724640435 success; iOS 147724637606 success; candidate bundle 147733681243 success; publish job 147724641045 correctly skipped for a non-tag branch push |

The Release verify jobs completed Format, Clippy, locked workspace Build/Test, verify-m1 through verify-m8, cargo-deny advisory/ban/license/source checks, generated C header/ABI verification, package-generator tests, Gradle inventory tests, fail-closed authorization tests, and SBOM/document packaging. The platform jobs completed AAR/XCFramework build and the configured smoke checks. No failed job or step remains on these exact current runs.

## 6. Independently downloaded candidate artifacts

Two unexpired GitHub release-candidate-bundle artifacts were independently downloaded in this audit:

| Source run | Artifact | Bytes | GitHub digest and recomputed archive SHA-256 |
|---|---:|---:|---|
| PR run 48128453238 | 16201713296 | 36,591,368 | d55bab985199764250ca89a52d02faacfbdab0d460ac5aa73a9250a666c8e8cd |
| Branch-push run 48128435831 | 16201039969 | 36,591,369 | bf8e7892b0a6f125f1e2dc5f7f40fb63cd9ff15cbbdbf610b6b5ee7295bb9f98 |

For both archives independently verified:
- Outer ZIP integrity succeeds.
- Exactly 21 entries: 20 payloads plus SHA256SUMS.txt.
- The manifest has exactly 20 unique file paths; it exactly matches the payload set.
- All 20 payload SHA-256 values recompute successfully.
- Package metadata binds source_sha=f09a80131b9778493b4859e40b8c0a3bc7662e51 and package_version=candidate-f09a80131b9778493b4859e40b8c0a3bc7662e51.
- The package metadata retains source_rights_status=OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION.
- Nested XCFramework ZIP, Android AAR, SDK docs ZIP, Cargo third-party license ZIP and Android component license ZIP all pass ZIP integrity checks.
- The AAR, SDK-docs ZIP and Android component-license evidence ZIP are byte-identical between the two runs. The XCFramework ZIP differs; 6 of its 7 regular-file payloads are identical and Info.plist differs. The Cargo third-party license ZIP differs in its generated top-level markdown only.

PR artifact detail: ID 16201713296, 36,591,368 bytes, digest d55bab985199764250ca89a52d02faacfbdab0d460ac5aa73a9250a666c8e8cd.
Push artifact detail: ID 16201039969, 36,591,369 bytes, digest bf8e7892b0a6f125f1e2dc5f7f40fb63cd9ff15cbbdbf610b6b5ee7295bb9f98.

These are PR and branch-push candidate bundles. Neither is a publishable release input: neither was built by a successful workflow_dispatch from main at the exact source SHA. The publish jobs were correctly skipped. No public Release or tag was created.

## 7. Source rights, fixture provenance and license disposition

The live candidate rights inventory blob is 8f18290c4c5e4b52f0c6f27839a5d04f21cc1580. Its top-level status is OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION, and all four gate rows are OPEN:

- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

The Go API inventory pins a behavioral reference checkpoint but explicitly states that it does not authorize copying Go implementation/tests or redistributing associated material. The project charter similarly says a repository MIT declaration does not transfer Go Core, external-reference or third-party rights. The GPL-3.0 lvguo-core repository is documented as M0 technical reference only; this audit makes no claim of source-level clean-room clearance for all repository history.

The M8 fixture manifest has schema_version 2 and 120 blob-pinned entries: 116 inherited fixture files plus four M8-authored provenance supplements. The manifest itself says that Git blob IDs detect drift but are not signatures or legal provenance proof. Per-file origin/authorship and redistribution evidence remains insufficient to close PM-FIXTURE-029.

The downloaded bundle contains a Cargo SPDX 2.3 SBOM with 44 packages; Cargo package metadata reports zero unresolved Cargo package collection items for this generated bundle. That is a machine-generated evidence result, not legal approval. The Android/Gradle inventory still records 185 rows / 171 resolved coordinates, 81 cached license/NOTICE texts copied, 18 NOASSERTION license declarations, 111 resolved modules without copied license/NOTICE text, 5/5 required SDK package records found, and OPEN_PENDING_INDEPENDENT_REVIEW. Android SDK accepted-license hashes are not full license texts. Host toolchain and NOTICE obligations still require independent disposition.

The main branch does not contain docs/RELEASE_RIGHTS_APPROVAL.md or docs/RELEASE_LICENSE_DISPOSITION.json at the paths required by the publish workflow. The live main branch-protection API read returned HTTP 403 "Resource not accessible by integration"; this is NOT VERIFIED and does not establish either presence or absence of protection settings. The connector cannot inspect the RELEASE_POLICY_TOKEN secret. No approval or authorization is inferred from the 403 or the secret's inaccessibility.

Retained external findings:
- RGL-001 P1 — upstream source/redistribution rights not established.
- RGL-002 P1 — complete per-file fixture provenance/authorship/redistribution rights remain open.
- RGL-004 P2 — exact build-tool/vendor license and NOTICE/attribution review remains open.

No source-rights approval, fixture clearance, independent license disposition or maintainer exact-tag approval was found. All four gates remain OPEN. No merge, tag, public Release, public SDK asset or DONE status is authorized.

## 8. Decision and next action

**Decision: RETURN_TO_DEVELOPER.**

The single remediation batch on the existing candidate branch/PR must resolve RGL-011, RGL-012 and RGL-013 together, preserve all existing tests and KEEP values, then run the applicable complete locked Rust/Gradle/platform/package/authorization checks. The exact new code SHA must have completed/success exact-head CI and be independently re-audited. Do not create a second development branch or PR.

RGL-001 and RGL-002 remain independent source-rights/fixture-rights blockers; RGL-004 remains an independent build-tool/NOTICE disposition. Closing technical findings does not authorize merge or release. The next Reviewer may only be considered after a fresh Auditor report finds zero P0/P1 and the external gates are separately addressed under the release policy.

Counters remain unchanged: root_attempt_count=215, strategy_switch_count=35, infra_failure_count=3, same_root_failure_streak=1. Local Rust/Cargo/Gradle/Xcode toolchains were not run by this Auditor; CI is the available build/test evidence. Retired branch cleanup remains deferred and is not a blocker.
