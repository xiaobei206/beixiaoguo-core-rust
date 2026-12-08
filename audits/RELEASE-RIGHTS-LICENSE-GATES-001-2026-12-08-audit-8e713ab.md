# Independent Release-Rights and License-Gate Audit

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Audit role: independent AUDITOR
- Live main SHA during audit: `8e713ab94963be450059e11098081e382c3ea08a`
- M8 implementation code SHA already technically accepted: `97ca3a392391449e572501e9412d7d97128b3a43`
- PR #8 merge SHA: `8b1805a2a188476d87bc29cfab76491b77c0c921`
- Live rotator-state ref before this report: `930fbedc907c54d228506d4b2bce81d698313d78`
- Audit disposition: **RETURN_TO_DEVELOPER_FOR_RELEASE_PIPELINE_REMEDIATION; RELEASE BLOCKED ON RIGHTS**
- Release-gate findings: **P0 = 0; P1 = 3; P2 = 1**. These severities concern release/distribution readiness; this report does not reopen the accepted M8 runtime/code findings.
- GitHub Releases API currently returns no published Releases/assets for this repository. The Release workflow has no successful tag-release evidence in the reviewed material. No local Cargo, Gradle or Xcode commands are claimed by this Rotator execution.

## Evidence examined

The audit re-read the live M8 release inventory, project charter, Go API baseline inventory, M8 fixture manifest/provenance notes, Cargo manifest/lockfile/deny policy, Android Gradle project files, release workflow, header verifier and current parity CLI dispatcher. It independently checked the relevant public repository refs and license files without reading source files from `Amor5207/lvguo-core`.

| Evidence | Exact current evidence |
|---|---|
| Rust main / current acceptance ledger | `8e713ab94963be450059e11098081e382c3ea08a` |
| Root MIT license | `LICENSE`, blob `bfcc8d5b2e4fa1f0949e040455f81323a79be441` |
| Project charter | `docs/PROJECT_CHARTER.md`, blob `bf25f65eb6fdde82d5e7c0a38c6b4763f2e174aa` |
| Current rights inventory | `docs/RELEASE_RIGHTS_INVENTORY.md`, blob `96a1b563c071eaf02b4efcdc8221db0891980359` |
| Go API baseline inventory | `docs/GO_API_INVENTORY.md`; states that the pinned Go source tree did not establish permission to copy Go implementation/tests and that AUD-M0-002 remains pre-Release |
| M8 fixture manifest | `fixtures/m8/fixture_manifest.json`, blob `5755b27f9eb3b2be2cbad02ca2e8d73073556e79` |
| M8 provenance summary | `fixtures/m8/PROVENANCE.md`, blob `0c6b35f520dc8da4ba0d81ef5619b14bf264b2dd` |
| Cargo dependency policy | `deny.toml`, blob `99e5a68e28960316915fc8ea34500266ad9fcbea` |
| Cargo lockfile | `Cargo.lock`, blob `ec1f9677bb587e8a8ff6196c983441f1fabb8f8d` |
| Android library Gradle configuration | `bindings/android/beixiaoguo-core/build.gradle.kts`, blob `3d1d8acaace1e031c52de9ca951345f3948d8fe4` |
| Mobile CI workflow | `.github/workflows/mobile-bindings-ci.yml`, blob `030e208e1585d61b4b687959fa44d7a5b61924d6` |
| Release workflow | `.github/workflows/release.yml`, blob `9fed6e88bc1b29059e3a91a612efc3b696f6de80` |
| Current parity CLI | `crates/parity-cli/src/main.rs`, blob `3724d6425dafbb2cea4d709b5d7cf0aba1a2bd3f` |
| Pinned Go Core source/test checkpoint documented by M0 | `b4e4685d1f41246b2d418c68322853c4b88a3541` |
| Go Core current public main | `023eb853e2c784ea23429d25418d7b3a0ae93537`; current tree has no root `LICENSE` or `LICENSE.md` |
| GPL technical reference current public main | `Amor5207/lvguo-core@1f9d297edeb87c2b889234f5679b8251184d1019`; root `LICENSE` is GPL-3.0, blob `f288702d2fa16d3cdf0035b15a9fcbc552cd88e7` |
| Exact current M8-head CI | Rust Fast run `48066887146`, Android/iOS run `48066887169`, all successful on PR head `6ff165347233b5b135d9977a50781e4444526770`; these are technical CI results, not rights evidence |

## Findings

### RGL-001 — P1 — No reviewable authorization for Go source/reuse or public distribution

**Paths/lines:** `docs/RELEASE_RIGHTS_INVENTORY.md:3-7, 20-23, 32-45`; `docs/PROJECT_CHARTER.md:8-9, 27-31`; `.github/workflows/release.yml:19-25`; `docs/GO_API_INVENTORY.md` §1 and §7.

**Evidence:** The live rights inventory explicitly labels the Go Core source/reuse decision PENDING and the public Release gate OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. The project charter names Go Core as a behavior baseline and `lvguo-core` as GPL-3.0 technical reference only. The Go Core repository at public main SHA `023eb853e2c784ea23429d25418d7b3a0ae93537` has no root `LICENSE` or `LICENSE.md`; the exact `LICENSE` and `LICENSE.md` content lookups returned 404, although some subdirectories have their own licenses and the repository has a dependency-license inventory. The project’s Go API inventory itself says the pinned Go source tree did not establish permission to copy Go implementation or tests. The `lvguo-core` root license is GPL-3.0; no independent approval to reuse its code in this MIT-only project was found. The current Rust tree contains no `docs/RELEASE_RIGHTS_APPROVAL.md`; the lookup returned 404 and the repository search had no result. No published Release, actual release asset, or maintainer source-rights authorization tied to the approved source/asset scope was found.

**Impact:** The root MIT license covers the project’s own licensed contributions; it does not grant rights to Go Core implementation/tests, any GPL technical-reference implementation, upstream contributions, or captured media/data. Public release is not authorized.

**Reproduction:** Read the paths above on live main; check the Go Core default-branch tree and the two root license paths; check `lvguo-core/LICENSE`; check whether `docs/RELEASE_RIGHTS_APPROVAL.md` exists. The Release workflow itself requires the missing approval file and the literal line `status: APPROVED`.

**Fix/closure standard:** Do not fabricate or add an approval document with `status: APPROVED`. A valid maintainer/source-rights authorization and evidence must identify exactly what material may be reused/distributed, under what rights, and the precise reviewed code SHA and release assets. If no grant exists, remove/replace the relevant reused material and independently establish a clean-room lineage where appropriate. Keep `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` OPEN until evidence supports closure.

### RGL-002 — P1 — Global fixture-origin gate is not satisfied by the manifest or self-authored provenance notes

**Paths/lines:** `fixtures/m8/fixture_manifest.json:3-8`; `fixtures/m8/PROVENANCE.md:4-7, 20-22, 37-42`; `docs/RELEASE_RIGHTS_INVENTORY.md:22, 35-45`.

**Evidence:** The manifest correctly enumerates 120 files: 116 inherited M1–M7 regular files from base SHA `5bf7a6325001b95307760f2cfc32022947fa1570`, plus four M8-created provenance supplements. Each manifest entry identifies a byte blob and provenance document, and calls the item a synthetic fixture. The manifest explicitly says Git blob IDs detect drift but are not signatures or legal provenance proof. The provenance note likewise says the historical origin revision records when a file entered this repository, not independent proof of authorship, copyright ownership, source rights or redistribution permission. No item-level external source/author/rights receipts were located that independently establish the origin and distribution rights of all 116 inherited files.

**Impact:** Passing the manifest verifier and all semantic verifiers proves bounded file identity and technical fixture checks; it does not establish that every fixture is independently authored, lawfully reusable, free of copied test vectors, or safe to distribute. The global fixture gate remains an independent public-release blocker.

**Reproduction:** Read manifest `schema_version`, `file_count`, `scope`, `source_policy`, and `digest_semantics`; compare the per-entry fields (blob ID, kind, provenance document) with the evidence requirements in the rights inventory. The manifest contains no per-entry authorization grant or externally verifiable authorship evidence.

**Fix/closure standard:** Produce an auditable per-file ledger for all 120 items with author/origin, creation method/date, upstream derivation or independent-generation evidence, associated rights/permission, and a result from the independent Auditor. Replace any uncertain/non-synthetic item with a newly generated independent synthetic fixture while retaining semantic test coverage and KEEP requirements. Do not close `PM-FIXTURE-029_GLOBAL_AUDIT` based solely on blob IDs, code assertions, or provenance statements written by the same project.

### RGL-003 — P1 — Current tagged Release workflow is not executable to completion and does not publish SDK assets

**Paths/lines:** `.github/workflows/release.yml:19-25, 30-42, 48`; `crates/parity-cli/src/main.rs:1640-1669`; absent path `bindings/scripts/package-headers-docs.sh`.

**Evidence:**
1. The workflow requires `docs/RELEASE_RIGHTS_APPROVAL.md`, which is absent. This is a correct fail-closed gate today, but cannot pass until a real approval exists.
2. At workflow line 32, it runs `cargo run --release -p parity-cli -- verify-all`. The current CLI dispatcher at lines 1640-1669 supports `verify-m1` through `verify-m8`; neither a `verify-all` arm nor that command in the usage text exists.
3. At lines 40-41 it requires and executes `bindings/scripts/package-headers-docs.sh`, but that file is absent from the current main tree (lookup 404). The only file currently present under `bindings/scripts/` is `verify-headers.sh`.
4. The workflow ends after uploading a `release-meta` workflow artifact (line 42); its 48-line body has no Android AAR build, iOS XCFramework build, GitHub Release creation, or publication/upload of the required SDK assets. The live Releases API returned an empty list.

**Impact:** Even after a legitimate rights approval is supplied, a tag-triggered Release job will fail at the unsupported verifier command or missing script. If those steps were patched alone, the workflow still would not produce and publish the AAR, XCFramework, C header, SDK documentation and SBOM whose hashes the roadmap requires.

**Fix/closure standard:** On a single dedicated release-pipeline remediation branch/PR, make the verifier invocation match supported commands (or implement and test a real `verify-all` aggregate), add and test the actual packaging script, build the Android AAR and iOS 15 XCFramework on appropriate runners, include reproducible header/docs/license/SBOM outputs, upload each intended Release asset and record exact hashes. Keep the approval check fail-closed. Validate the pipeline in a non-publishing/test mode before any authorized tag; do not create a tag or publish assets during remediation. This is a technical fix and cannot close RGL-001 or RGL-002 by itself.

### RGL-004 — P2 — Resolved build/tooling license and NOTICE/attribution inventory is incomplete

**Paths/lines:** `deny.toml:4-18`; `Cargo.toml`; `Cargo.lock`; `bindings/android/build.gradle.kts:1-3, 56-62`; `bindings/android/release-aar-smoke/build.gradle.kts:50-60`; `.github/workflows/mobile-bindings-ci.yml` (SDK/NDK/CMake/Gradle setup); `docs/RELEASE_RIGHTS_INVENTORY.md:23, 38`.

**Evidence:** The workspace declares MIT and `deny.toml` permits only MIT Cargo dependencies, denies unknown registries and unknown Git sources, and allows no Git sources. The exact M8 Rust Fast CI did pass Cargo advisories/bans/licenses/sources checks. That is useful evidence for the locked Cargo graph only. It is not an inventory of the separately installed cbindgen tool, Gradle distribution and plugins, Kotlin/AndroidX test/runtime dependencies, Java distribution, Android SDK/build-tools/NDK/CMake/system image, or Apple/Xcode toolchain. The Rust tree has no root `NOTICE` or `THIRD_PARTY_NOTICES` file, no committed `docs/RELEASE_RIGHTS_APPROVAL.md`, and no checked-in generated dependency/SDK license report or SBOM. The M8 rights inventory correctly says the need for NOTICE/attribution must be determined rather than inferred absent. The Go Core repository’s own `docs/release/DEPENDENCY_LICENSES.md` is a separate project’s inventory and is not a license inventory for this Rust SDK.

**Impact:** Current evidence cannot establish all notices/attribution obligations or whether any build-time and transitive components are copied into or redistributed with final SDK assets. The absence of a NOTICE file alone does not prove a violation; the unresolved determination is the blocker.

**Fix/closure standard:** Generate and independently review an exact-version inventory for production, test, generated and build-time dependencies/toolchains. Separate components used only by the CI host from components embedded in the AAR/XCFramework. Record each applicable license text, attribution/NOTICE obligations and source revision, generate a final-SHA SBOM, add required third-party notices/licenses to the packaging output, and make the Release verifier check that inventory. Do not treat Cargo-only `cargo-deny` success as the complete cross-platform distribution audit.

## Reviewer-facing disposition

- Technical M8 findings remain as previously reviewed: `AUD-M8-001` and `AUD-M8-004` CLOSED / FIX VERIFIED; `AUD-M6-007` technically accepted; `AUD-M7-018` API-24 package alternative accepted; `AUD-M8-005` CLOSED / FIX VERIFIED. No new M8 runtime P0/P1 is asserted here.
- `PM-FIXTURE-029_GLOBAL_AUDIT`: **OPEN**.
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**.
- Technical status remains at most `RELEASE_CANDIDATE`; public Release/tag/SDK publication and `DONE` remain **NOT AUTHORIZED**.
- **Decision:** Return to DEVELOPER for a single release-pipeline remediation batch covering RGL-003 and the mechanically producible parts of RGL-004. The Developer must not invent rights authorization or claim the fixture/source-rights gates closed. Preserve RGL-001 and RGL-002 as open external/evidence gates; continue safe work, and do not publish.
