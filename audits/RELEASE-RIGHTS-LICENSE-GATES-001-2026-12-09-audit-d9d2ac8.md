# Independent Audit — Release Rights/License Gate Remediation — d9d2ac8

- Work item: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Audit timestamp (UTC): 2026-12-09T06:53:26.091Z
- Role: independent AUDITOR
- Candidate repository: `xiaobei206/beixiaoguo-core-rust`
- Exact candidate SHA reviewed: `d9d2ac8f8dc2adbd613a14e794304d2671817c7b`
- Branch / PR: `rotator/release-pipeline-gates-20261208` / [PR #9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9)
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate diff: 59 commits ahead, 0 behind; 15 files changed, +6,257 / -48
- Decision: **RETURN_TO_DEVELOPER — 1 P1 and 1 P2; no merge or publication.**
- Findings: P0 = 0, P1 = 1, P2 = 1.

## 1. Live GitHub facts

At audit time, `main` remained `8e713ab94963be450059e11098081e382c3ea08a`; `rotator-state` before this audit record was `7bfa5f762610e1c41637348ddf6b3ca61de81d22`. PR #9 remained OPEN, DRAFT, unmerged, with base `main` and head `d9d2ac8f8dc2adbd613a14e794304d2671817c7b`. It is the sole open PR and sole active release-remediation branch. The M6/M7/M8 refs are retained historical refs; their presence is not a blocker and cleanup remains deferred.

The current `main` does not contain `docs/RELEASE_RIGHTS_APPROVAL.md` or `docs/RELEASE_LICENSE_DISPOSITION.json` (both current reads returned 404). The connected integration cannot read `/branches/main/protection` (403 Resource not accessible by integration); this is not treated as proof that protection is enabled or disabled. The release publisher itself requires a successful protection check and a per-release authorization, so this permission limitation does not authorize publication.

The four rights/license fields in the candidate inventory are **CLOSED / OWNER-ACCEPTED UNVERIFIED** as explicitly directed by the maintainer. They are not independent legal/source-rights verification. Residual uncertainties RGL-001 (upstream source rights), RGL-002 (fixture provenance), and RGL-004 (build/toolchain license/NOTICE) remain accepted but unverified. No per-release approval, tag, published Release, or DONE status is authorized by this remediation.

## 2. Exact-SHA CI evidence

Live run metadata was fetched by run ID and each run's `head_sha` matched `d9d2ac8f8dc2adbd613a14e794304d2671817c7b`:

| Workflow / event | Run | Relevant job conclusions |
|---|---:|---|
| Rust Fast CI / pull_request | [48241396864](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241396864) | Format, Clippy, build, test, safety/policy and dependency-license checks passed |
| Release Core SDK / pull_request | [48241397055](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241397055) | Verify 148089068705, Android 148090265166, iOS 148090265310 and freeze 148091641026 passed; publish guard 148089070665 was skipped as expected for a PR |
| Mobile Bindings CI / pull_request | [48241396885](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241396885) | Android 148089258133 and iOS 148089258537 passed |
| Release Core SDK / push | [48241388662](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241388662) | Verify 148089041253, Android 148089877720, iOS 148089877682 and freeze 148091736117 passed; publish guard 148089044233 was skipped as expected for a non-tag branch push |

The Release Core SDK verification job passed the locked workspace format/build/test checks, parity verifiers through M8, cargo-deny checks, generated header/ABI checks, SPDX validation, package generation, Gradle inventory and release authorization tests. Platform jobs completed successfully. These CI results are test evidence for this candidate, not independent legal clearance, actual-release evidence, or permission to merge.

## 3. Independent artifact verification

Downloaded both live artifacts using the IDs in the developer handoff and inspected their bytes locally.

| Artifact | Run / artifact ID | Size | Recomputed SHA-256 | Result |
|---|---|---:|---|---|
| PR candidate bundle | 48241397055 / 16253409852 | 36,566,980 bytes | `d78f5462f00ee491615eb4ae69f512677947c502ccbbc2df86cee3646fd9abda` | PASS |
| Branch-push candidate bundle | 48241388662 / 16254996264 | 36,566,988 bytes | `9386054b1af55956f95dee8e5c584ef6cd70da3a39df56eb0ffe74671bd3fa23` | PASS |

For both bundles, the outer ZIP had 21 entries, no duplicate names, and passed ZIP integrity checks. `SHA256SUMS.txt` listed exactly the 20 payload files; its paths exactly matched the payload set and all 20 SHA-256 values passed. Nested XCFramework, AAR, SDK-docs, third-party notices and Android license evidence ZIPs passed integrity checks without duplicate paths. The AAR contained both `arm64-v8a` and `x86_64` shared-library entries.

The bundle provenance was bound to `d9d2ac8f8dc2adbd613a14e794304d2671817c7b` and the matching run ID. The PR bundle correctly identifies `pull_request` and `refs/pull/9/merge` as non-publishing provenance; the push bundle identifies the exact branch-push source. Both are candidate evidence only, not publication authorization.

The Android evidence is transparently incomplete: 168 resolved Gradle coordinates, 182 inventory rows, 67 copied license/NOTICE texts, 15 rows with `NOASSERTION` license metadata, 118 resolved modules without copied license text, and 166 unresolved evidence items. Its status remains `OPEN_PENDING_INDEPENDENT_REVIEW`. This is reported as evidence uncertainty rather than compliance.

## 4. Prior remediation findings rechecked

- **RGL-031 — P2, remediated on this candidate:** POM files are opened with no-follow/nonblocking descriptor traversal, checked with `fstat`, limited to `MAX_POM_FILE_BYTES`, and read with a limit-plus-one guard. Synthetic tests cover oversized sparse POM files and a regular-file-to-FIFO replacement. A separate archive call-site issue is recorded as RGL-034 below; it does not negate the POM-specific mitigation.
- **RGL-032 — P2, remediated on this candidate:** Cargo license files are copied through retained directory/file descriptors with `O_NOFOLLOW`, `O_NONBLOCK`, regular-file checks, per-file and aggregate limits, streaming growth checks, temporary output and atomic replacement. Tests cover symlink replacement to an external sentinel, regular-to-FIFO replacement, package-root symlink replacement, path replacement after open, and growth beyond both byte budgets.

## 5. Findings

### RGL-033 — P1 — Independent APPROVED disposition can ignore unresolved Cargo license/NOTICE rows

**Location:** `bindings/scripts/validate-release-authorization.py:500-517`, called from the provenance and final validation paths at lines 616 and 723-729; status-specific Android review logic at lines 392-400; `bindings/scripts/test-release-authorization.py:590-596`; documented promise at `docs/RELEASE_RIGHTS_INVENTORY.md:67`.

**Evidence:** `validate_cargo_inventory()` collects missing/unknown license declarations and missing LICENSE/NOTICE paths into a local `unresolved` list but neither returns that list nor rejects it. The synthetic test at lines 590-596 writes a registry-sourced row with `license_declared=NOASSERTION` and `license_files=NOT_FOUND`, then calls the validator without expecting an error. The independent `APPROVED` disposition path requires review keys and exception coverage for the Android/Gradle/SDK inventory rows, but the Cargo inventory has no corresponding per-row review or exception ledger. Consequently, a bundle with a matching evidence hash can reach the `APPROVED` authorization path despite unresolved Cargo license/NOTICE data. This contradicts the current inventory's statement that a public-tag build rejects these unresolved Cargo cases.

**Impact:** An independent `APPROVED` disposition may authorize the tag while one or more registry/Git Cargo package license declarations or required license/NOTICE texts remain unresolved. The current maintainer-selected `OWNER_ACCEPTED_UNVERIFIED` path is intentionally permitted by policy; this finding does **not** ask to reopen the four gates or remove that explicit owner-risk option. It concerns false assurance in the separate `APPROVED` path.

**Reproduction:** In a synthetic end-to-end bundle, set a registry/Git Cargo inventory row to `NOASSERTION` and `NOT_FOUND`; update the inventory hash, manifest and evidence hashes consistently; keep a syntactically complete independent `APPROVED` disposition that covers the current Android inventory rows. Current validation only checks the Cargo inventory schema, not the collected unresolved conditions, so this case is not rejected by `validate_cargo_inventory()`.

**Required fix / closure standard:** Make unresolved Cargo inventory results available to the release-disposition validator. For `APPROVED`, either reject unresolved Cargo declarations/text or require an explicit per-package independent review/exception record bound to each inventory row. Preserve the current `OWNER_ACCEPTED_UNVERIFIED` route, its exact evidence hashes, and its explicit UNVERIFIED wording without fabricating legal clearance. Add a regression proving the independent `APPROVED` route fails closed for an unresolved Cargo row while the explicitly owner-accepted route remains clearly unverified. Keep documentation accurate for both paths.

### RGL-034 — P2 — Gradle archive opening incorrectly inherits the 1 MiB POM-size cap

**Location:** `bindings/scripts/collect-gradle-license-inventory.py:47,229-233,795-803,813-820`.

**Evidence:** `open_regular_file_beneath()` defaults `max_file_bytes` to `MAX_POM_FILE_BYTES` (1 MiB). The POM caller is appropriate, but the archive scanner calls the same helper at lines 795-797 without supplying an archive limit. Therefore JAR/AAR/ZIP files larger than 1 MiB are rejected before the later archive-size check can apply, even though the archive-specific cap is 128 MiB per file and 512 MiB per component. The actual candidate artifact's Android summary records large real archives as omitted with the misleading message `POM file size cap 1048576 bytes exceeded`; examples include `builder-8.7.3.jar` (15,067,552 bytes), `bundletool-1.17.1.jar` (13,265,484 bytes), and `guava-32.0.1-jre.jar` (3,037,368 bytes).

**Impact:** License/NOTICE text from otherwise eligible cached archives is not inspected. The collector marks this as truncated/unresolved instead of claiming successful review, which is safe against false compliance but materially reduces the completeness of release evidence and inflates unresolved findings.

**Reproduction:** Use a coordinate cache containing a valid ZIP/JAR larger than 1 MiB but smaller than `MAX_COMPRESSED_ARCHIVE_BYTES`, with `META-INF/LICENSE`; the default helper rejects it before ZIP parsing.

**Required fix / closure standard:** Supply an explicit archive-size limit when opening cached archive files (while retaining no-follow/nonblocking descriptor checks, the 128 MiB per-archive limit, the 512 MiB per-component budget, and bounded ZIP-member/file/byte budgets). Keep the 1 MiB limit on POM files. Add regressions for an archive >1 MiB and under the archive cap that is successfully scanned, an archive exceeding its configured cap that remains unresolved, and the existing symlink/FIFO safety cases.

## 6. Final disposition

- P0: **0**
- P1: **1** — RGL-033
- P2: **1** — RGL-034
- Previous RGL-031/RGL-032: remediation verified; no longer open on this exact candidate.
- Decision: **return to DEVELOPER for one remediation batch on the existing branch and PR #9.**
- Do not merge, create a tag, publish a Release, or mark DONE. Keep PR #9 DRAFT/unmerged.
- Retain the maintainer-directed four-gate status as **CLOSED / OWNER-ACCEPTED UNVERIFIED**. This audit does not claim independent rights/license clearance.
- After one batch fixes RGL-033 and RGL-034, run the applicable checks and exact new-head CI; then hand the new exact SHA back to an independent AUDITOR for re-review.
