# Independent Release Pipeline Audit — exact candidate 8a2b4a7

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: independent AUDITOR
- Audit timestamp: 2026-12-08T14:50:07Z
- Live `main`: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT
- Exact reviewed head: `8a2b4a7e133c7e45d4f84c28cff5e4162ec706bf`
- Base: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate release workflow blob: `aa595f9a512cfbc374f6e11a040474d1694dedf8`
- Candidate rights inventory blob: `624b230ad8cdcdcae2ddae652c449632d98feda2`
- Candidate Gradle collector blob: `e8e29dbba442e91a1478d7835530a94487838267`
- Candidate packager blob: `e6d8648b436fe181e948a5490e05b0bf21deebd8`

## Decision

**AUDIT_RETURN_TO_DEVELOPER — P0 = 0, P1 = 4, P2 = 4.**

The technical pipeline remediation is substantial and its current exact-head CI is green. The former asset-set mismatch `REL-PUBLISH-001` is fixed and independently verified. However, four P1 release blockers remain: source-reuse/publication rights are not established; global fixture provenance is not established; the approval source is not actually protected by GitHub branch rules; and the generated Android/build-tool license evidence can remain explicitly unresolved without the tag workflow reconciling those rows to a reviewed disposition. The candidate is **not approved for merge, tag, publication, or DONE**. All four rights/fixture/build-tool/NOTICE gates must stay OPEN.

This is an exact-candidate audit, not a legal opinion or a rights grant. It does not reopen the previously accepted M8 runtime findings.

## Evidence reviewed

### Refs, PR and scope

- Live branch enumeration returned six refs: permanent `main` and `rotator-state`, the current release remediation branch, and retained M6/M7/M8 refs.
- PR #6, #7 and #8 are CLOSED / MERGED. Their corresponding M6/M7/M8 refs are historical/retired and do not count as active Milestone branches or block this work.
- PR #9 is the only open PR and is OPEN / DRAFT. Its live head is exactly `8a2b4a7e133c7e45d4f84c28cff5e4162ec706bf`; its base is the live main SHA above.
- GitHub compare reports 8 commits ahead, 0 behind, and 6 changed paths: `.github/workflows/release.yml`, the Gradle license collector and its test, the SDK header/docs packager and its test, and `docs/RELEASE_RIGHTS_INVENTORY.md`. No Rust production crate, fixture, Cargo manifest/lockfile, parity matrix or KEEP row is modified by this PR.
- The complete parity matrix remains at main blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`; the acceptance ledger remains at blob `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`.

### Exact-head CI

All four required workflows are bound to the exact candidate SHA and completed successfully:

| Workflow | Run / job | Exact head | Result |
|---|---|---|---|
| Release Core SDK — push | run `48078955547`; verify `147521427647`, Android `147522610331`, iOS `147522610386`, bundle `147527942432` | `8a2b4a7e133c7e45d4f84c28cff5e4162ec706bf` | All required jobs success; publish step `147528056830` correctly skipped on branch push |
| Release Core SDK — PR | run `48078971894`; verify `147521484560`, iOS `147523055443`, Android `147523055754`, bundle `147525979671` | same | All required jobs success; publish step `147526107012` correctly skipped on PR |
| Rust Fast CI — PR | run `48078971949`; job `147521485632` | same | success |
| Mobile Bindings CI — PR | run `48078971872`; Android `147522238644`, iOS `147522239234` | same | both success |

The successful checks include Format, Clippy, workspace Build/Test, `verify-m1` through `verify-m8`, cargo-deny advisory/ban/license/source checks, C header/ABI verification, packaging/collector synthetic tests, Android AAR build and emulator/minified Release-consumer smoke, iOS 15 device/simulator XCFramework build and simulator lifecycle smoke, and complete non-publishing bundle assembly. Tag-only authorization and public-tag Cargo license rejection steps were skipped on branch/PR events; see P2 below.

No local Cargo/Gradle/Xcode toolchain execution is claimed by this Rotator node.

### Candidate artifact and publication-set verification

Independently downloaded PR bundle artifact `16176308063` from exact-head Release PR run `48078971894`:

- ZIP bytes: `36,568,068`
- Downloaded archive SHA-256: `b39f18bc95b68ff3913c08a357ba447f31a4c86309410764b1997606c26396d8`
- ZIP integrity: pass
- `SHA256SUMS.txt`: 20 entries; all 20 SHA-256 checks passed
- Top-level non-manifest files: 20; exact equality with the manifest entries; no missing, duplicate, or unexpected files
- Android AAR contains `arm64-v8a` and `x86_64` JNI/native libraries (`libbxg_jni.so` and `libcore_ffi.so` for each ABI)
- XCFramework ZIP contains iOS device `ios-arm64` and simulator `ios-arm64_x86_64-simulator` slices and public headers/module maps.

This independently confirms that the prior `REL-PUBLISH-001` defect is corrected on this SHA: the published 20-file asset set now matches all non-manifest entries. The push bundle artifact `16176576800` is also tied to the same exact SHA; its workflow validation job completed successfully. The archive hashes are Actions artifact ZIP hashes, not published-release asset hashes.

The package metadata records the correct source SHA `8a2b...`, 44 Cargo packages and no unresolved Cargo license entries. The PR-only `package_version` is `candidate-3778d074fecb756779d03e304142cc98bf03ba4e` (GitHub's synthetic PR merge SHA), while the package was checked out from PR head `8a2b...`; this labeling mismatch is P2, not a source-integrity failure.

The Android component inventory records 171 resolved Gradle/Maven coordinates, 185 total rows, 83 cached license/NOTICE texts copied, 185 rows with `NOASSERTION`, 109 Maven/Gradle modules without copied license/NOTICE text, and 283 unresolved review items. All 185 rows retain `OPEN_PENDING_INDEPENDENT_REVIEW`; the summary has the exact candidate source SHA and `review_status: OPEN_PENDING_INDEPENDENT_REVIEW`. The collector is transparent about gaps and does not silently approve them.

## Findings

### RGL-001 — P1 — Source-reuse and public-distribution rights remain unestablished

**Paths:** `docs/RELEASE_RIGHTS_INVENTORY.md:20-31, 40-50, 83-89`; `docs/GO_API_INVENTORY.md`; `docs/PROJECT_CHARTER.md`.

**Evidence:** The candidate inventory still describes Go Core as a behavior/compatibility reference and marks reuse permission pending. It separately describes `Amor5207/lvguo-core` as GPL-3.0 technical reference only and does not grant reuse rights. The prior independent rights audit documented that the Go Core repository did not expose a general root license grant for its source/tests and that the project's own baseline notes do not establish permission to copy or redistribute upstream implementation or tests. The candidate adds no license grant, upstream authorization, clean-room lineage decision, or valid maintainer/source-rights evidence.

**Impact:** The repository's MIT license does not grant rights to upstream source, test vectors, data or third-party material. A pipeline approval file cannot manufacture such rights.

**Reproduction:** Read the current candidate rights inventory and the previous audit `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-8e713ab.md`. The current inventory explicitly keeps `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` OPEN.

**Required closure:** Obtain a real, reviewable rights grant for the exact source/material and asset scope, or remove/replace material for which rights cannot be established and independently verify clean-room lineage where necessary. Do not create a placeholder `docs/RELEASE_RIGHTS_APPROVAL.md`; do not infer rights from MIT project metadata.

### RGL-002 — P1 — Global fixture-origin and redistribution audit remains incomplete

**Paths:** `fixtures/m8/fixture_manifest.json`; `fixtures/m8/PROVENANCE.md`; `docs/RELEASE_RIGHTS_INVENTORY.md:22, 35-45, 48-50, 65`.

**Evidence:** The prior M8 audit established that the manifest identifies 120 fixture files (116 inherited M1–M7 file identities plus four M8-authored provenance supplements). Blob identities and self-authored provenance notes prove file identity/history, not original authorship, independent generation, copyright ownership or redistribution permission. This release candidate does not change the fixture corpus or supply independent per-file rights receipts. The live inventory continues to mark `PM-FIXTURE-029_GLOBAL_AUDIT` OPEN.

**Impact:** Passing fixture verifiers and a stable manifest cannot prove every historical fixture is independently authored or legally distributable.

**Reproduction:** Compare the 120 manifest entries and their provenance records with the independent evidence requirement in the rights inventory. No new item-by-item author/origin/rights evidence is added by PR #9.

**Required closure:** Independently review all 120 files, record creation/origin/derivation and rights evidence per file, and replace uncertain material with independently generated synthetic fixtures while preserving KEEP coverage. Do not close the global fixture gate on blob hashes alone.

### RGL-003 — P1 — Release approval is fetched from a branch that GitHub reports as unprotected

**Paths:** `.github/workflows/release.yml:43-59`; `docs/RELEASE_RIGHTS_INVENTORY.md:83-89`; repository branch-protection configuration.

**Evidence:** The workflow comment says approval is fetched from “protected main” (line 43), then obtains the approval file from the moving `main` ref (lines 45-57). A live GitHub branch API read during this audit reports `main.protected = false`, `protection.enabled = false`, and required-status-check enforcement off. Thus the documented approval trust root is not protected by GitHub branch rules at audit time.

**Impact:** The release pipeline relies on a mutable authorization document from `main`, but the repository has not configured the protection/review boundary that the workflow and rights inventory claim. Exact code-SHA/tag matching and a text field called `authorization_evidence` do not substitute for an enforced approval/review policy.

**Required closure:** Configure and verify repository rules for `main` that require the appropriate independent maintainer review/approval and prevent unreviewed direct updates (including administrator bypass policy as intended). Alternatively, use a verifiable authorization mechanism with equivalent enforced separation of duties. Update the workflow comment/documentation to describe the actual trust source. Re-read the live GitHub branch/ruleset API after configuration; do not claim this is fixed by editing Markdown alone.

### RGL-004 — P1 — Generated Android/toolchain license evidence is still OPEN, but tag publication does not reconcile its unresolved records to an approved disposition

**Paths:** `.github/workflows/release.yml:149-177, 339-389, 391-430`; `bindings/scripts/collect-gradle-license-inventory.py:230-430`; `docs/RELEASE_RIGHTS_INVENTORY.md:68-80`.

**Evidence:** The exact-source collector artifact reports 283 unresolved review items; 185 inventory rows are `NOASSERTION`, 109 resolved Maven/Gradle modules lack copied license/NOTICE text, and all 185 rows remain `OPEN_PENDING_INDEPENDENT_REVIEW`. The assembler currently asserts that the Android summary remains OPEN (workflow line 359), then calculates checksums. The tag-only license rejection at lines 149-177 examines the Cargo TSV, not the Android/Gradle inventory or toolchain rows. The `publish-release` job at lines 391-430 rechecks only `SHA256SUMS.txt` before attaching assets. The static inventory does correctly leave `resolved_build_tool_license_gate` OPEN today (and tag verification requires that field to become CLOSED at line 76); however, no tag-time condition binds that CLOSED disposition to a reviewed result or explicit accepted-exception ledger for the generated Android/toolchain inventory.

**Impact:** A future change of the static field to CLOSED plus an approval file can satisfy the current tag gate while the attached evidence bundle itself still states that the Android/toolchain inventory is awaiting independent review and contains unresolved rows. This is an evidence-to-authorization consistency gap; the generated collector's deliberate OPEN status is not a legal approval.

**Required closure:** Add an explicit independent review disposition for the exact source SHA and generated license/toolchain evidence (including inventory/report/summary hashes). Before the publish job runs, require either zero unresolved applicable components or a complete, independently approved exception ledger explaining each remaining unresolved item and its scope (CI-host-only, test-only, production runtime, embedded/distributed, etc.). Make the tag workflow fail closed unless that disposition matches the attached candidate bundle. Keep all current gate statuses OPEN until actual review supports closure.

### RGL-005 — P2 — Release-critical third-party Actions are referenced by mutable version tags

**Path:** `.github/workflows/release.yml:33, 78, 106, 175, 188-210, 252, 265-290, 303-311, 384, 399, 408`.

**Evidence:** The release workflow references `actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `EmbarkStudios/cargo-deny-action@v2`, `actions/setup-java@v4`, `gradle/actions/setup-gradle@v4`, `actions/download-artifact@v4`, `actions/upload-artifact@v4` and `softprops/action-gh-release@v2`. The last action executes in a job granted `contents: write` (lines 391-410).

**Impact:** A mutable upstream tag can change the code executed by the privileged publish job between reviews without changing this repository's workflow blob.

**Required correction:** Pin external actions to reviewed full commit SHAs, retain human-readable version comments, and adopt a controlled update process. Prioritize the action running with the release write token.

### RGL-006 — P2 — Tag-only authorization and Cargo rejection branches are not exercised by the current candidate CI

**Paths:** `.github/workflows/release.yml:37-77, 149-177, 391-410`; `bindings/scripts/test-package-headers-docs.sh`; `bindings/scripts/test-gradle-license-inventory.py`.

**Evidence:** In both exact-head branch/PR Release runs, the tag-only approval check and public-tag Cargo rejection step were skipped, and the publication job was skipped. The added synthetic tests cover package generation and Gradle inventory collection, but no test invokes the approval validator against missing/malformed/wrong-SHA/wrong-tag approval records or confirms that each of the four OPEN gate values blocks the tag path.

**Impact:** The code that gates public publication is not covered by the successful branch/PR checks. Current CI proves the non-publishing path, not the positive/negative behavior of the authorization boundary.

**Required correction:** Extract the tag authorization decision into a testable script or add isolated workflow tests with synthetic approval documents and temporary inventory values. Test fail-closed cases for missing approval, wrong code SHA, wrong tag, weak/placeholder authorization evidence, each OPEN gate, Cargo `NOASSERTION` and missing license texts. Do not create a real tag or publish during tests.

### RGL-007 — P2 — PR candidate package version embeds GitHub's synthetic merge SHA, not the checked-out PR head

**Path:** `.github/workflows/release.yml:117-124`; packaged `release-package-metadata.json` and `docs/SDK.md`.

**Evidence:** The workflow explicitly checks out `github.event.pull_request.head.sha || github.sha` (lines 32-35), but sets the package version from `github.sha` for non-tag runs (line 119). The downloaded exact-head PR bundle therefore records `source_sha = 8a2b4a7e...` but `package_version = candidate-3778d074...`, where `3778d074...` is GitHub's synthetic PR merge SHA.

**Impact:** The PR candidate package label appears to identify a different revision from the bytes actually packaged. The explicit `source_sha` remains correct, so this did not invalidate the tested candidate, but it is confusing release evidence.

**Required correction:** Derive the candidate label from `git rev-parse HEAD` after checkout and use that same value consistently for package metadata and SDK docs.

### RGL-008 — P2 — PR description still records superseded head and in-progress CI

**Path:** PR #9 description (GitHub metadata).

**Evidence:** The live PR description still names superseded candidate SHA `334cfdf29e0242ea9c456ed3edba46a3ddf9ee1e` and reports older runs as in progress. Live PR head is `8a2b4a7e133c7e45d4f84c28cff5e4162ec706bf`; its current Release push/PR, Rust Fast and Mobile Bindings workflows are completed/success.

**Impact:** Human readers following the PR description receive stale candidate and CI evidence.

**Required correction:** Refresh the PR body to identify exact head `8a2b4a7...`, exact current run IDs, the P1 `REL-PUBLISH-001` correction, and the still-open rights gates. Do not imply merge or release approval.

## Preserved technical positives and limits

- No P0 was found in the six-path candidate diff.
- The candidate respects the single post-M8 release remediation scope and does not modify production Rust/KEEP/fixtures.
- `REL-PUBLISH-001` is fixed: all four Android component-license evidence files are present in the publishing list. The PR artifact's 20 manifest entries and 20 actual files match exactly, with all hashes verified.
- The current exact SHA passed all Release push/PR, Rust Fast and Mobile Bindings CI jobs. Android AAR and iOS 15 XCFramework outputs and CI emulator/simulator smokes succeeded.
- This does not prove live-upstream parity, physical-device operation, production DRM/signing behavior, vendor legal terms, source rights or fixture redistribution rights.
- No published GitHub Release/tag or actual published asset digest was found/authorized in this review. Pre-publication Actions artifact hashes are not published asset hashes.

## Required return batch

Return PR #9 to DEVELOPER for one consolidated batch addressing RGL-003, RGL-004 and the P2 workflow/test/evidence corrections. Keep RGL-001 and RGL-002 explicitly OPEN as rights/provenance blockers; the developer must not fabricate rights documents or close those gates. After remediation, rerun exact-head Release push/PR, Rust Fast and Mobile Bindings CI, re-verify the complete candidate bundle and every manifest entry, then request fresh independent Auditor review. Only after the fresh audit may a separate Reviewer decide on technical merge. No merge, tag, public Release, public assets or DONE are authorized by this report.
