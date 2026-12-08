# Release Source-Rights and License Inventory — pending decision

Status: **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**  
AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE: OPEN  
PM-FIXTURE-029_GLOBAL_AUDIT: OPEN  
resolved_build_tool_license_gate: OPEN  
NOTICE_ATTRIBUTION_GATE: OPEN  
Work item: `RELEASE-RIGHTS-LICENSE-GATES-001`  
Release-pipeline remediation base SHA: `8e713ab94963be450059e11098081e382c3ea08a`

This document is an inventory for independent review, not a legal opinion, license grant, or maintainer authorization. No unresolved item below may be interpreted as approved by omission.

## 1. Repository license and dependency policy

- Root `LICENSE` declares MIT. Workspace Cargo manifests currently inherit `license = "MIT"`.
- `deny.toml` permits only MIT dependencies and denies wildcard versions, multiple versions, unknown registries and unknown Git sources. Rust Fast CI runs cargo-deny advisories, bans, licenses and sources checks.
- M8 adds no Cargo dependency; the fixture Git-blob SHA-1 function is implemented with bounded, safe Rust and the standard library.
- The live exact-candidate Rust Fast CI result, Cargo.lock dependency inventory, resolved license text and any transitive build/test tool license still need independent review on the final code SHA. A repository MIT declaration does not transfer copyright or third-party rights.

## 2. Upstream/reference sources

| Source / material | Intended use documented by the project | Evidence currently available | Decision |
|---|---|---|---|
| `xiaobei206/beixiaoguo-core` Go Core | Behaviour and compatibility reference; pinned M0 baseline is intended to anchor parity comparisons | Project Charter and milestone provenance notes; exact source/test SHA and path-level lineage must be reviewed against the actual Rust candidate | **PENDING** — no general permission to copy or redistribute is recorded here |
| `Amor5207/lvguo-core` | GPL-3.0 technical reference only; project charter says clean-room abstraction, not a runtime dependency | Charter describes intended boundary; an independent source-diff/similarity and dependency check is still required | **PENDING** — no GPL code may be copied or linked into this MIT project absent a separately approved licensing decision |
| Other upstream data, captured responses, cookies, credentials, commercial media or DRM material | Not intended to be embedded in the repository or release | M1–M8 corpus uses an exact-file manifest and static markers; these checks cannot prove original provenance or absence of every sensitive value | **PENDING** until the global fixture audit accepts per-file evidence |
| Rust crates and build tools | Dependency use governed by Cargo manifests/lockfile and the MIT-only cargo-deny policy | Exact candidate must pass cargo-deny and the independent Auditor must review resolved licenses, license texts, notices and transitive tooling as applicable | **PENDING** for final release SHA |

## 3. Fixture and generated-file provenance

- `fixtures/m8/fixture_manifest.json` distinguishes 116 regular files inherited from base `5bf7a6325001b95307760f2cfc32022947fa1570` from four M8-authored supplements (`m1/PROVENANCE.md`, `m2/PROVENANCE.md`, `m3/PROVENANCE.md`, and `m7/PROVENANCE.md`). Those four files were absent at the base and were first added by M8 bootstrap commit `1a2876b276c724b79175cd80b82055d9e4f52c24`, whose parent is the base. The manifest records this origin map; its commit IDs and blob hashes do not independently prove authorship, copyright ownership or redistribution rights.
- New provenance files describe intended synthetic-only fixtures; existing M4/M5/M6/M7 provenance records are retained. The manifest detects byte drift and path-set changes. Git blob IDs are not cryptographic signatures and cannot substantiate authorship or legal rights.
- M7 public C headers are generated from the FFI public API by the pinned cbindgen tool. The final release must retain the generator version, regenerate/compare the header, and include its license/attribution if required.
- Package/SDK docs, the AAR and XCFramework must be generated from the exact approved code SHA. CI artifacts and synthetic manifests are not distributable release assets unless separately verified and authorized.

## 4. Required independent checks and authorization

Before any public tag/Release or public SDK asset is produced:

1. Compare the full Rust diff with the pinned Go reference and GPL technical reference; record path/line-level findings and ensure no code/test text, real credentials, cookie/session material, or copyrighted payload was copied without permission.
2. Reconcile every fixture and generated artifact with origin evidence; explicitly review any uncertain fixture instead of treating its provenance assertion as proof.
3. Review every resolved production/build/test dependency license and applicable NOTICE/attribution obligation. Determine whether a NOTICE/third-party license inventory is required; absence of a NOTICE file is not evidence that no notices are needed.
4. Obtain and record the required maintainer/source-rights authorization, with a precise scope of approved source materials and release assets. A technical AUDITOR or REVIEWER cannot create a legal grant or infer maintainer authorization.
5. Bind approval to the final reviewed code SHA, tag SHA, and actual published artifact set; verify SHA-256 for the actual AAR, XCFramework archive, C header, SDK docs and SBOM. Confirm Release workflow success and inspect the published assets, not only pre-release workflow ZIPs.

## 5. Current gate disposition

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: **OPEN**.
- `PM-FIXTURE-029_GLOBAL_AUDIT`: **OPEN pending independent Auditor decision**.
- `AUD-M6-007_TECHNICALLY_REMEDIATED_REVIEWER_ACCEPTED`: the independent Reviewer accepted the Go-compatible Set-Cookie remediation and synthetic regression evidence. This technical compatibility disposition does not close source-rights or fixture-provenance gates.
- `AUD-M7-018_ANDROID_API24_PACKAGE_ALTERNATIVE_REVIEWER_ACCEPTED`: the independent Reviewer accepted the documented API-24 package alternative (`minSdk = 24`, ABIs `arm64-v8a` and `x86_64`) based on the exact-head build/package and consumer smoke evidence. This is not a claim of API-23 or physical-device support.
- Public Release, tag, publication and DONE remain unauthorized. M8 technical acceptance alone may result in no more than `RELEASE_CANDIDATE`.


## 6. Release-pipeline generated evidence and retained decisions

The release candidate pipeline now defines machine-generated evidence for the exact source commit; it does not turn the evidence into a legal decision.

- The package step resolves the Cargo graph using `cargo metadata --all-features --locked` plus the checked-in `Cargo.lock`. It emits an SPDX 2.3 JSON SBOM, a TSV containing the declared license expression/source/checksum and discovered package license/notice text paths, and an archive containing copied license/notice texts found in resolved Cargo source directories.
- The Android runner records the actual Rust/Java/Gradle/CMake/Android SDK and NDK versions reported during the build, plus Gradle build-environment and release/runtime dependency reports. The iOS runner records the actual macOS, Xcode, Swift, Rust and iOS/iOS Simulator SDK versions reported during the XCFramework build. These are runner-time observations; moving runner images or action tags may change them.
- The assembled candidate job requires the AAR, XCFramework archive, C header, SDK documentation archive, SPDX SBOM and the license/toolchain inventories, verifies the package containers, calculates SHA-256 for every assembled top-level file, and uploads a non-publishing Actions artifact. A checksum file attached to a future Release is intended to describe the exact attached files, not the workflow ZIP or source tree.
- A public tag build additionally rejects unresolved Cargo license identifiers or missing license/notice text discovered for registry/Git packages. This check cannot prove that every external build tool's terms have been satisfied, that all notices are legally sufficient, or that any upstream source/fixture has redistribution rights. The Android, Apple and action/toolchain inventories still require independent human license/NOTICE review against the exact candidate and asset set.
- The pipeline deliberately does not create `docs/RELEASE_RIGHTS_APPROVAL.md`, set an approval status, create a tag, or publish from a branch push, pull request or manual dispatch. Tag publication remains fail-closed unless a separately authorized approval document binds `status: APPROVED`, the exact code SHA, the exact tag, a substantive scope and reviewable authorization evidence.

The retained gates are unchanged: `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION and `PM-FIXTURE-029_GLOBAL_AUDIT` remains OPEN until independent per-file origin/authorship/rights review is complete.


## 7. Android/Gradle dependency and toolchain license evidence collector

The release-pipeline remediation adds `bindings/scripts/collect-gradle-license-inventory.py` and a synthetic unit test. On the native Android release runner, after the actual Gradle reports and toolchain version inventory are produced, the collector:

- Parses exact resolved coordinates from the Gradle build/plugin classpath, release runtime dependency graph, and Android test runtime graph, preserving the report filename, source line, and whole-report SHA-256 as evidence.
- Reads matching cached Maven POM files, records the POM SHA-256, declared license names/URLs, and follows parent POM metadata where it is available. Missing POMs, missing license declarations, and unresolved parent metadata are surfaced as `NOASSERTION`; they are never guessed from the component name.
- Copies available LICENSE/LICENCE/COPYING/NOTICE/PATENTS/COPYRIGHT and conventional license-directory files from the resolved cached JAR/AAR/ZIP artifacts into a timestamp-normalized evidence ZIP. The inventory records when no applicable text is found. Archive scanning is size- and count-limited.
- Records the Android SDK package XML for the configured platform-tools, Android 35 platform, build-tools 35.0.0, NDK 27.2.12479018 and SDK CMake 3.22.1 packages. If a package XML references a local SDK license acceptance file, the collector records its SHA-256 as an **acceptance hash only**; that hash is not represented as the full license text.
- Separates Gradle build/plugin classpath, production runtime dependency graph, test runtime dependency graph and CI-host tool/SDK rows. Graph membership is not used to assert a component is embedded in the AAR; the packaged AAR is inspected independently.
- Writes `android-component-license-inventory.tsv`, `android-component-license-files.zip`, `android-component-license-report.md` and `android-component-license-summary.json`. The release candidate assembler requires these files, confirms they match the Cargo package metadata's exact source SHA, checks the review status is still OPEN, tests the license ZIP, and includes them in the final top-level SHA-256 manifest.
- Runs synthetic tests offline for resolved-version selection, POM license parsing, license/NOTICE extraction, SDK package/license-hash mapping, scope attribution, ZIP normalization, and visible missing-metadata behavior.

The collector is evidence generation, not a license validator or legal approval. It deliberately leaves its review status at `OPEN_PENDING_INDEPENDENT_REVIEW`. Vendor terms for the JDK, Gradle distribution/plugins, Android SDK/NDK/build tools, Xcode/Swift/Apple SDKs and GitHub Actions still require independent version-specific review; toolchain version output alone is not a license text. A clean Cargo `cargo-deny` result is not the cross-platform license audit. All four release gates above remain OPEN until independently reviewed and authorized.


## 8. Release approval provenance is intentionally separate from the tagged source commit

The release workflow checks the exact tagged source tree for the four CLOSED gate fields and retrieves both `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json` from the same live `main` commit at tag-build time. Neither approval record is expected inside the tagged source commit.

The workflow first calls the GitHub branch-protection API and fails closed unless `main` requires at least one pull-request approval and enforces those rules for administrators. API denial, missing protection, or an inadequate policy prevents the tag workflow from proceeding. The tag-only verifier uses a separately configured `RELEASE_POLICY_TOKEN` repository secret with read-only Administration permission; the built-in GITHUB_TOKEN does not expose this scope. A YAML comment calling a branch protected is not evidence of protection; the API response is the enforcement input. Repository branch settings must still be configured by an authorized maintainer outside this code change.

This separation avoids an impossible self-reference: a file inside a commit cannot contain that same commit's final SHA as `approved_code_sha`, because changing the file changes the commit SHA. The maintainer record must be committed to a policy-protected `main` after the exact release code SHA and tag are known, and must explicitly bind `approved_code_sha`, `approved_tag`, an identified authorizing maintainer, a sufficiently specific scope, and reviewable authorization evidence. The tag workflow records the approval-source commit SHA and approval-file SHA-256 in `release-approval-provenance.txt`.

The independent license/NOTICE disposition is a separate JSON record with schema version 1. It must bind `source_sha` and `approved_tag`, identify an `INDEPENDENT_LICENSE_REVIEWER`, include a UTC review timestamp, and provide SHA-256 values for the exact Cargo, Gradle, Android, Apple, Rust, NOTICE, SBOM, package-metadata and checksum evidence files. Its `reviewed_record_keys` must enumerate every row in `android-component-license-inventory.tsv`; its `unresolved_exceptions` must account for every row lacking declared license metadata or copied license/NOTICE text exactly once, with component, scope, legal basis, notice disposition, rationale and evidence reference. Its `toolchain_reviews` must cover every required toolchain and NOTICE evidence file. The tag-time validator checks those hashes against the assembled bundle and fails on any missing, stale, duplicate or unreviewed record. The release workflow rechecks the main SHA and branch-protection response after artifact assembly to prevent a changed authorization source from being silently reused.

The current release work item must not create either approval record or populate the CLOSED values. The source-rights, fixture-origin, build-tool-license and NOTICE/attribution gates remain OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION until independent review and an authorized maintainer decision establish the required evidence. The validation scripts use only synthetic temporary records in tests; they never create a live approval, tag or release.

All third-party GitHub Actions in the release workflow are pinned to full commit SHAs and retain human-readable version comments. Synthetic tests exercise missing and mismatched approvals, main-protection bypass, every OPEN gate, Cargo NOASSERTION/missing texts, incomplete reviewed-record coverage, missing exception entries, stale evidence hashes and modified package checksums. No real tag is created or published by these tests.


## 9. Explicit release review contract and current external configuration dependency

The release authorization validator is `bindings/scripts/validate-release-authorization.py`; its synthetic-only tests are `bindings/scripts/test-release-authorization.py`. A tag may publish only when all of the following independently hold:

1. GitHub's live branch-protection API confirms `main` requires at least one approving pull-request review and applies protection to administrators. The `RELEASE_POLICY_TOKEN` repository secret must have read-only Administration permission. Failure to provide the token or read/validate this policy is a hard failure.
2. The exact tagged source inventory reports all four gates CLOSED, and the separate maintainer approval record identifies the authorizing maintainer, exact code SHA and exact tag, with a substantive scope and reviewable rights evidence.
3. The separate license disposition from the same `main` source commit matches the exact code SHA/tag and exact SHA-256 of the assembled Cargo, Android/Gradle/SDK, Apple/Rust toolchain, SBOM, NOTICE and checksum evidence. It reviews every component row and each toolchain/NOTICE evidence file. Any row with NOASSERTION or missing license/NOTICE text requires an individually approved, scope-specific exception; an absent or incomplete ledger fails closed.
4. The final SHA256SUMS file has exactly the 20 release assets and every hash verifies. The tag workflow revalidates the main source commit, branch-protection response, approval records and asset hashes immediately before upload.

This remediation does not modify repository branch settings. The prior independent audit observed `main` as unprotected. The connected GitHub integration cannot administer branch-protection settings, and its current read attempt returns HTTP 403. Therefore RGL-003 remains externally blocked until an authorized maintainer configures the required main protection policy and the actual tag-time GitHub Actions check passes. No branch protection, rights grant, fixture origin, license approval or NOTICE decision is claimed by this code change. All four gate fields at the top of this file intentionally remain OPEN.
