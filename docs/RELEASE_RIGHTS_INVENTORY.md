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

- The package step resolves the Cargo graph using `cargo metadata --all-features --locked` plus the checked-in `Cargo.lock`. It emits an SPDX 2.3 JSON SBOM and a TSV containing the declared license expression/source/checksum and copied license/NOTICE paths. Collection honors Cargo metadata's explicit license_file and performs a deterministic bounded nested scan (depth, entry, file-count and byte caps); symlinks and path-traversal paths are rejected, and missing paths or scan-limit omissions remain unresolved.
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


## 8. Two-phase immutable bundle review and publish-only authorization

The previous tag-triggered design captured authorization from `main` before the final Android/iOS and license evidence existed. That ordering is retired. A tag push no longer builds or publishes anything. The supported lifecycle separates bundle generation from authorization and publication:

1. **Build the exact release candidate.** An authorized operator dispatches `.github/workflows/release.yml` from `main` with `mode=build-candidate`, an exact 40-character `source_sha`, and the intended semantic `release_tag`. The workflow requires the dispatched ref to be `refs/heads/main`, the selected source SHA to equal the dispatched main SHA, and main not to move before the build starts. It builds the exact source SHA, including Android AAR, iOS 15 XCFramework, generated C header, SDK documentation, Cargo/Gradle/toolchain/license evidence and SPDX SBOM. The assembly job adds `release-build-provenance.txt`, checks the exact 20-file asset set, computes `SHA256SUMS.txt`, and uploads the `release-candidate-bundle` artifact. It creates no maintainer approval, license disposition, tag, GitHub Release or public asset.
2. **Independently inspect and authorize those exact bytes.** After the build run completes, the independent license reviewer downloads and reviews that exact artifact. The reviewer records schema-version-2 `docs/RELEASE_LICENSE_DISPOSITION.json` on protected `main`, bound to the source SHA, tag, build run ID, artifact ID, GitHub artifact digest, bundle-manifest SHA-256, each required evidence-file SHA-256, every Android/Gradle/SDK/toolchain review key, every unresolved exception, and the complete toolchain/NOTICE review set. The authorized maintainer separately records `docs/RELEASE_RIGHTS_APPROVAL.md` on protected `main`, binding the approved source SHA, exact tag, maintainer, scope and reviewable rights evidence. The four rights/license gate fields are read from the same current protected-`main` authorization snapshot as the approval and disposition, not from the immutable tagged source tree. This is intentional: the final evidence bundle must exist before its independent license/NOTICE review can be completed. After reviewing that exact bundle, the independent reviewer and authorized maintainer may commit the disposition, approval, and corresponding gate-closure evidence to protected `main`. The publish-only job then requires those four fields to be CLOSED in that authorization snapshot and binds its SHA and inventory hash into the ephemeral authorization provenance. The tagged source SHA and its build artifact remain unchanged; the rights inventory is a policy/authorization record, not an input to the built SDK assets. The current inventory still remains OPEN until real independent findings and maintainer authorization justify changing it.
3. **Publish-only from the authorization snapshot.** After a matching tag points to the exact source SHA and the authorization records are present on protected `main`, an operator dispatches `mode=publish-only` from `main`, supplying the same source SHA/tag and the original build run/artifact IDs. This job does not depend on the build jobs and does not run Cargo, Gradle, Xcode, the license collectors, the package generator or the bundle assembler. It verifies the successful `workflow_dispatch` build run, checks the selected artifact ID/name/expiry/digest through the Actions API, downloads that exact artifact from that run, and validates the tag/source binding. It also requires the release workflow, validator, package and collector script blobs to be unchanged between the built source SHA and the authorization snapshot on `main`. The rights inventory is deliberately read from the later authorization snapshot on `main`, because its gate statuses may be closed only after the exact build evidence has been independently reviewed.
4. **Fail-closed validation and byte-for-byte publication.** Immediately before upload, the publish-only job reads the current `main` approval/disposition snapshot, verifies the live branch-protection API response (at least one approving PR review and administrator enforcement), captures approval/disposition/protection/main/bundle hashes in an ephemeral runner-side `release-authorization-provenance.txt`, and validates the bundle without modifying it. Any change in the approval file, disposition, main SHA, protection policy, artifact digest, manifest, individual evidence file, tag, source SHA, record coverage or exception coverage rejects publication. Only the already-reviewed bundle files and its `SHA256SUMS.txt` are uploaded. The job then downloads the actual Release assets and compares the exact file set and SHA-256 of every published byte against the reviewed bundle.

The Actions artifact is retained for 90 days. If it expires, the build must be repeated and the newly generated exact artifact independently reviewed; an older disposition cannot be reused for a new run/artifact/manifest. PR and branch-push CI bundles are test evidence only: the publisher explicitly requires a successful manual build from `main` at the exact source SHA.

The file inside the candidate bundle is now `release-build-provenance.txt`. It records the source SHA, package version, build run/event/ref/SHA and immutable workflow/validator blob IDs; it contains no approval or authorization hashes because approval does not exist at build time. The separate authorization provenance is generated only on the publish runner, outside the bundle, after authorization has been committed. It never changes the artifact reviewed by the independent reviewer.

## 9. Version-2 authorization contract and retained external gates

The release authorization validator is `bindings/scripts/validate-release-authorization.py`; synthetic non-publishing end-to-end tests are in `bindings/scripts/test-release-authorization.py`. The schema-version-2 independent disposition must include:

- Exact `source_sha` and `approved_tag`.
- Exact `build_run_id`, `build_artifact_id`, GitHub Actions `build_artifact_digest` (`sha256:<64 lowercase hex>`) and `bundle_manifest_sha256`.
- SHA-256 for the exact required evidence-file set, including `release-build-provenance.txt`, all Android component inventory/report/license archive/summary outputs, Cargo/Gradle/Android/Apple/Rust toolchain evidence, SBOM, package metadata and third-party license/NOTICE outputs.
- Every row's exact Android/Gradle/SDK/toolchain `review_key`, including all rows with unresolved license metadata or absent copied license text.
- Exactly one complete, scope-specific exception entry for every unresolved row and no extra entries, plus explicit disposition of every required toolchain/NOTICE evidence file.

The publish-only validator separately confirms that the maintainer approval, independent disposition and rights inventory were read from the same selected protected-`main` commit and that the approval file, disposition file, branch-protection response, rights inventory, source SHA, tag, run ID, artifact ID/digest and bundle manifest have not drifted since the authorization snapshot was captured. The artifact's own `SHA256SUMS.txt` must contain the exact 20-file release contract and every hash must match. The actual published Release asset set is downloaded again and independently hashed after upload.

This engineering remediation creates no `docs/RELEASE_RIGHTS_APPROVAL.md` or `docs/RELEASE_LICENSE_DISPOSITION.json`, approves no component, closes no gate, configures no branch protection, creates no tag and publishes no Release. The following remain **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION** until genuine evidence and authorized independent/maintainer decisions exist:

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` — upstream source and redistribution rights.
- `PM-FIXTURE-029_GLOBAL_AUDIT` — provenance, authorship and rights for the full fixture corpus.
- `resolved_build_tool_license_gate` — resolved build/test/runtime tool and dependency licensing.
- `NOTICE_ATTRIBUTION_GATE` — complete attribution and NOTICE obligations.

A successful synthetic test, CI run, generated inventory, Git blob ID, Actions artifact digest or technical audit is not a copyright grant, rights approval or legal opinion. No merge, public tag, Release, public SDK asset or DONE status is authorized by this remediation.

## CI-only SPDX 2.3 validation toolchain — pending independent disposition

The release verification workflow uses pinned `spdx-tools==0.8.5` for complete SPDX 2.3 parsing/document validation and `license-expression==30.4.4` for repeatable license/exception identifier validation. These Python tools are used only in CI and are not packaged into the Android AAR or iOS XCFramework. Their transitive runtime dependencies and applicable notices remain in scope for the open `resolved_build_tool_license_gate` and `NOTICE_ATTRIBUTION_GATE`; this technical validation change is not a license approval or distribution authorization. All external rights/license gates remain OPEN.
