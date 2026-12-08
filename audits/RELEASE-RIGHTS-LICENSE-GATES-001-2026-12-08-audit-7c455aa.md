# Independent Auditor Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: independent AUDITOR
- Audit timestamp (UTC): 2026-12-08T23:02:00Z
- Audited code SHA: `7c455aa750d55b6a0a2a3015892d30716c5a45d6`
- Main/base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9, OPEN / DRAFT / unmerged; base `main`; exact head `7c455aa750d55b6a0a2a3015892d30716c5a45d6`
- Candidate diff: 37 commits ahead, 0 behind; 8 changed paths; +4,342 / -29
- Decision: **RETURN_TO_DEVELOPER_FOR_P1_REMEDIATION**
- Findings: **P0 = 0, P1 = 1, P2 = 3**

This is an independent technical audit of this exact candidate and its non-publishing CI bundle. It is not a legal opinion, source-rights grant, fixture redistribution authorization, license disposition, approval to merge, permission to tag or publish, or DONE decision.

## 1. Executive result

The Developer's current remediation materially closes the previous ZIP member-read and archive-enumeration findings RGL-017/018/019/020. The exact candidate's CI is green, and the frozen PR-run bundle has been independently downloaded, hashed, and inspected. The protected-main approval controls and the recursive Cargo license/NOTICE collection changes from earlier review are also present.

One P1 remains: the generated SPDX 2.3 SBOM copies a legacy Cargo license shorthand `MIT/Apache-2.0` verbatim into `licenseDeclared`. The SPDX 2.3 license-expression grammar does not permit slash as an operator; a valid SPDX expression uses operators such as `AND`, `OR`, and `WITH`. The current packaging test verifies only the SPDX version marker and non-empty fields, so this invalid expression passes CI and reaches the release candidate bundle.

Three P2 findings concern Gradle version-constraint parsing and remaining unbounded filesystem enumeration paths. They do not imply that the current candidate has published anything, but they need technical disposition and should be addressed in the same remediation batch as the P1.

Because the P1 is release-asset correctness and the candidate is a single release work item, return all four findings as one remediation batch to DEVELOPER on the existing branch and PR #9. Do not create another branch or PR.

## 2. Live repository, PR and scope facts

Live GitHub reads immediately before persistence confirmed:
- `main`: `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state` before this audit write: `5967c8d1754a5abf13f4e4014075b76ba1653148`.
- Candidate branch HEAD: `7c455aa750d55b6a0a2a3015892d30716c5a45d6`.
- PR #9: OPEN / DRAFT / unmerged; base `main` at `8e713ab94963be450059e11098081e382c3ea08a`; head exactly `7c455aa750d55b6a0a2a3015892d30716c5a45d6`.
- PR #9 is the only open PR. The release-pipeline branch is the only active work branch for this post-M8 release work item. Retained M6/M7/M8 refs are historical/retired; their cleanup remains deferred and is not a gate.
- The complete eight-path diff was reviewed. It changes only the release workflow, three release/license collector/packager scripts, their tests, and `docs/RELEASE_RIGHTS_INVENTORY.md`. It does not modify Rust production crates, fixtures, KEEP entries, `docs/PARITY_MATRIX.md`, or `docs/PARITY_ACCEPTANCE.md`.
- Live main baselines remain policy `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`, `AGENTS.md` `6c92e2aff221f6f142d807a58de44d1833a7491f`, `docs/ROADMAP.md` `f253016efb6e9f028188d860b87def78e515cfff`, `docs/PARITY_MATRIX.md` `27354bd84ee3c1fc9a62dee9c90d01c86593638d`, and `docs/PARITY_ACCEPTANCE.md` `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`.

No KEEP was deleted, weakened, or modified by this candidate. M8 technical acceptance remains separate from source, fixture and redistribution rights.

## 3. Exact-head CI and frozen artifact evidence

All applicable current workflow runs and jobs were re-fetched from GitHub for exact candidate SHA `7c455aa750d55b6a0a2a3015892d30716c5a45d6`; all relevant jobs completed successfully:

| Workflow | Run / job IDs | Result |
|---|---|---|
| Rust Fast CI (PR) | run `48180736801`, job `147882680264` | completed / success |
| Release Core SDK (PR) | run `48180736837`; verify `147882680418`, iOS `147884094965`, Android `147884095057`, bundle freeze `147886328366` | all completed / success |
| Mobile Bindings CI (PR) | run `48180736866`; iOS `147883206514`, Android `147883207647` | both completed / success |
| Release Core SDK (branch push) | run `48180728513`; verify `147882653410`, iOS `147884041753`, Android `147884041795`, bundle freeze `147886179824` | all completed / success |

The verify steps passed formatting, Clippy, locked workspace build/test, M1–M8 verifiers, cargo-deny advisories/bans/licenses/sources, generated C header/ABI checks, package generator tests, Gradle collector tests, release authorization tests, and docs/SBOM generation. The Gradle collector suite reported 16 passing tests and the authorization suite 29 passing tests. The mobile Android job completed the emulator and minified Release AAR consumer smoke; the iOS job completed the iOS 15 device/simulator XCFramework build and simulator ABI/client-lifecycle smoke. Publish-only jobs were skipped by the intended PR and non-tag branch-push guards; no publication was attempted.

The PR-run bundle from Release run `48180736837` was independently downloaded:
- Artifact ID: `16227361082`, name `release-candidate-bundle`, size 36,570,416 bytes.
- GitHub SHA-256 digest and independently recomputed outer ZIP SHA-256 both equal `9cbd95463b2236dda98300e58c5cd2a87dc0e2a18c33fe5f9a25a84ef7086237`.
- Outer ZIP integrity passed. It contains 21 entries: 20 payloads plus `SHA256SUMS.txt`.
- The manifest contains 20 unique paths, exactly matching the payload path set; all 20 payload hashes match.
- Nested XCFramework, third-party licenses/notices, Android component license evidence, AAR and SDK docs ZIP archives all passed integrity checks.
- The Android AAR contains arm64-v8a and x86_64 native libraries. The XCFramework plist lists iOS arm64 device and arm64/x86_64 simulator slices.

The provenance correctly identifies this as PR-only evidence: source SHA `7c455aa750d55b6a0a2a3015892d30716c5a45d6`, run `48180736837`, event `pull_request`, ref `refs/pull/9/merge`. It is not the required manual `workflow_dispatch` build from main and cannot authorize publication.

The bundle's generated evidence remains explicitly open for review: 44 Cargo packages, 73 copied Cargo license files and 40 unresolved Cargo scan items; the Android inventory has 185 rows, 171 resolved Maven/Gradle coordinates, 18 rows with NOASSERTION license metadata, 115 rows without copied license/NOTICE text, and 131 unresolved inventory items. The inventory status is `OPEN_PENDING_INDEPENDENT_REVIEW`; none of these counts is a legal approval.

## 4. Prior finding remediation recheck

- **RGL-017 — retained / verified:** compressed archive and component-byte caps, 4,096-member limit, ZIP EOCD/ZIP64 central-directory preflight and fail-closed truncation remain present.
- **RGL-018 — technically remediated on this SHA:** ZIP member reads are streamed in chunks no larger than 64 KiB; actual decompressed bytes are capped at 512 KiB + 1 and checked against declared size after EOF; full read checks CRC. A forged declared size cannot request an unbounded one-shot expansion.
- **RGL-019 — technically remediated on this SHA:** ZIP, filesystem, EOF, codec and malformed-member failures including `zlib.error` and `lzma.LZMAError` are surfaced as incomplete scans, not clean full-copy status. The encrypted NOTICE and corrupted DEFLATE regression paths remain in tests.
- **RGL-020 — technically remediated on this SHA for archive enumeration:** deterministic depth-first `os.scandir` traversal has a 16,384-entry and 256-archive per-component cap; omissions fail closed.
- Earlier authorization/packaging findings were also rechecked: the protected-main validator requires at least one approval, stale-review dismissal, latest-push approval and administrator enforcement; the rights inventory top-level status is checked against all four canonical gates; Cargo collection honors `license_file`, recursively scans bounded conventional license/NOTICE paths, rejects symlinks/traversal and records depth/count omissions.

The new findings below are not reopenings of the above closures.

## 5. Findings

### RGL-021 — P1 — SPDX 2.3 SBOM emits an invalid legacy slash license expression

**Location**
- `bindings/scripts/package-headers-docs.sh:441` copies Cargo metadata's raw `license` value directly to SPDX `licenseDeclared`.
- `bindings/scripts/test-package-headers-docs.sh:36-41` checks the SPDX version marker, package IDs and non-empty `licenseDeclared`, but does not validate license-expression grammar or the SPDX document schema.
- `.github/workflows/release.yml`'s package-assembly validation checks `spdxVersion == SPDX-2.3` and a non-empty package list; it does not parse package license expressions.

**Evidence and reproduction**
The exact downloaded candidate artifact contains package `version_check@0.9.5` in `beixiaoguo-core-sbom.spdx.json` with:
```json
"licenseDeclared": "MIT/Apache-2.0"
```
The candidate generator serializes the raw Cargo metadata string without canonicalization. SPDX Specification 2.3.1 Annex D defines license expressions using license identifiers and the `AND`, `OR`, and `WITH` operators (plus parentheses and the `+` suffix); slash is not part of the grammar. Official specification: https://spdx.github.io/spdx-spec/v2.3.1/SPDX-license-expressions/.

**Impact**
The release bundle advertises an SPDX 2.3 SBOM that contains at least one syntactically invalid `licenseDeclared` expression. Downstream SPDX validators and tooling may reject the document or fail to interpret the dual-license choice. The current release workflow's JSON/version-only checks do not detect this, so the invalid SBOM passes exact-head CI and is included in the candidate asset set.

**Required closure**
1. Canonicalize supported legacy Cargo license shorthand when writing SPDX fields (for this value, emit `MIT OR Apache-2.0`), while retaining the original raw Cargo metadata value in the TSV/source evidence. If an expression cannot be safely normalized, use `NOASSERTION` in SPDX and retain an explicit unresolved record rather than emitting invalid syntax.
2. Add a synthetic fixture for `MIT/Apache-2.0` and any other supported legacy forms.
3. Validate every emitted `licenseDeclared` expression with an SPDX 2.3-compatible parser and validate the generated SPDX document/schema in CI; keep `cargo-deny` and source inventory checks intact.
4. Regenerate the candidate bundle, run all exact-head CI, and request a fresh independent audit of the new SHA.

### RGL-022 — P2 — Gradle rich version constraints are parsed as literal fake versions

**Location**
- `bindings/scripts/collect-gradle-license-inventory.py:23-27`, `COORD_RE`.
- `bindings/scripts/collect-gradle-license-inventory.py:74-88`, `parse_report`.
- `bindings/scripts/test-gradle-license-inventory.py:33-47`, simple selected-version test without rich-constraint coverage.

**Evidence and reproduction**
The frozen bundle's `android-gradle-build-environment.txt` contains these lines (411–413):
```text
+--- org.jetbrains.kotlin:kotlin-reflect:{strictly 1.9.23} -> 1.9.23 (c)
+--- org.jetbrains:annotations:{strictly 13.0} -> 13.0 (c)
\--- org.jetbrains.kotlin:kotlin-stdlib:{strictly 1.9.23} -> 1.9.23 (c)
```
The current regular expression captures `{strictly` as the requested version because it stops at whitespace; the optional selected-version group is not reached because the arrow follows the remainder of the rich constraint. The generated inventory consequently contains bogus coordinates such as `org.jetbrains.kotlin:kotlin-reflect:{strictly`, `org.jetbrains:annotations:{strictly`, and `org.jetbrains.kotlin:kotlin-stdlib:{strictly`, each with `NOASSERTION` and `ARTIFACT_CACHE_DIRECTORY_NOT_FOUND`. The valid selected versions appear elsewhere in this particular dependency report, so this finding is an observed false-positive/inventory-identity defect, not a claim that those exact components are wholly absent from this bundle.

**Impact**
The component inventory contains fake module versions and extra unresolved review keys. This makes the claimed resolved-module count and human review ledger less accurate, and can obscure the distinction between a dependency constraint and an actual resolved artifact.

**Required closure**
- Parse Gradle rich constraints and selected versions structurally, or explicitly classify constraint-only entries without turning fragments such as `{strictly` into Maven versions.
- Add offline regression vectors for `{strictly X} -> Y`, `{prefer X}`, and constraint-only lines.
- Regenerate the inventory and assert that no coordinate/version contains selector syntax and that every actual resolved coordinate remains represented with its correct scope/evidence.

### RGL-023 — P2 — Maven POM lookup bypasses the bounded cache traversal

**Location**
- `bindings/scripts/collect-gradle-license-inventory.py:96-102`, `find_pom`.

**Evidence**
`find_pom()` uses `sorted(version_dir.rglob("*.pom"))`, materializing and sorting every matching POM path before selecting one. The explicit 16,384-entry and 256-archive bounds are enforced by `iter_cached_archive_paths()`, which is used for ZIP/JAR/AAR license extraction, not by this independent recursive POM search. `pom_license_metadata()` calls `find_pom()` for each resolved coordinate. Therefore a large/deep cache subtree can still cause unbounded traversal and path-list allocation before the bounded archive scanner runs.

**Impact**
The collector's archive scan is bounded, but its metadata-discovery phase is not bounded by the same per-component limits. An unexpectedly large or hostile cache subtree can consume unbounded traversal time and memory during release inventory generation.

**Required closure**
- Replace recursive `rglob` materialization with the same deterministic incremental bounded traversal or an equivalent POM-specific entry/depth/file cap.
- If the POM lookup cap is reached, mark license metadata as incomplete/NOASSERTION and add a bounded omission diagnostic; do not silently treat the POM as absent without explaining truncation.
- Add synthetic wide/deep cache tests proving that POM enumeration stops at the cap and keeps the component unresolved.

### RGL-024 — P2 — Cargo nested scan counts entries only after os.walk has materialized a whole directory

**Location**
- `bindings/scripts/package-headers-docs.sh:186`, `MAX_LICENSE_SCAN_ENTRIES`.
- `bindings/scripts/package-headers-docs.sh:277-285`, `os.walk` and the subsequent global entry-count check.

**Evidence**
The loop receives `directory_names` and `file_names` from `os.walk()` before incrementing `scanned_entries` and checking the 5,000-entry cap. Python's `os.walk` must enumerate the current directory to build those lists before yielding them. A single directory containing a very large number of files/subdirectories can therefore allocate/materialize that entire directory before the configured cap is applied. The current synthetic test covers a depth-5 subtree and path safety, but not a single over-wide directory.

**Impact**
The declared entry cap bounds the aggregate work only after each directory has already been enumerated. A sufficiently wide Cargo registry package directory can still cause high transient memory and CPU usage, weakening the packager's bounded license scan guarantee.

**Required closure**
- Use incremental `os.scandir` traversal with a hard per-directory/global entry budget applied while reading entries; avoid first collecting an unbounded directory listing and sorting it in full.
- On cap, record the skipped path/unknown omission count and keep that package's license-file disposition unresolved.
- Add a synthetic over-wide directory fixture and assert the traversal stops without materializing the full listing, while preserving deterministic output, symlink checks, depth limits and file/byte caps.

## 6. External rights and release gates

All four external gates remain OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Retained RGL-001 upstream source/redistribution rights, RGL-002 fixture provenance/ownership, and RGL-004 build-tool license/NOTICE disposition remain open. The candidate adds no `docs/RELEASE_RIGHTS_APPROVAL.md` or `docs/RELEASE_LICENSE_DISPOSITION.json`; no maintainer approval, component disposition, source-rights authorization, tag or public Release exists. No technical auditor can create those rights or approvals.

The main branch object response currently reports `protected=false`; the branch-protection endpoint returned HTTP 403 `Resource not accessible by integration`, so this node could not verify the live review/enforcement settings. Treat branch-protection state as **NOT VERIFIED**, not as confirmed enabled/disabled. The publish-only workflow remains fail-closed unless a suitably authorized `RELEASE_POLICY_TOKEN` can read a protection document satisfying the required review/stale-review/latest-push/admin controls.

No merge, tag, publish, public SDK asset or DONE status is authorized by this audit.

## 7. Decision and handoff

**Decision: RETURN_TO_DEVELOPER.** P0=0; P1=1; P2=3.

Return RGL-021/022/023/024 as one remediation batch on the current `rotator/release-pipeline-gates-20261208` branch and PR #9. Preserve all KEEP entries, tests, prior RGL-017/018/019/020 behavior and all fail-closed legal gates. Do not create a second branch/PR, merge, retarget refs, tag or publish. The new candidate SHA must rerun applicable exact-head CI and receive a fresh independent AUDITOR review.

