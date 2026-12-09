# Independent AUDITOR report — RELEASE-RIGHTS-LICENSE-GATES-001

- Reviewed (UTC): 2026-12-09T07:30:54.926Z
- Exact candidate: `d2a8ee292ccc33953f4e56f4ef08f35dffde681d`; base `main@8e713ab94963be450059e11098081e382c3ea08a`
- Branch / PR: `rotator/release-pipeline-gates-20261208` / [PR #9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9)
- Live PR state: OPEN / DRAFT / UNMERGED
- Diff: 61 commits ahead, 0 behind; 15 files, +6,351 / -48
- Decision: **RETURN TO DEVELOPER — one consolidated remediation batch**
- Findings: **P0=0, P1=1, P2=0**

## Scope and retained dispositions

Independently re-read the live main/state refs, PR #9, branch head, all changed paths and candidate diff, current Rotator policy, AGENTS, ROADMAP, PARITY_MATRIX, PARITY_ACCEPTANCE, release-rights inventory, prior RGL-031–034 audit/handoff and exact-head CI evidence. The changed paths are limited to release workflow, release packaging/license/NOTICE/SBOM/authorization scripts and tests, release-rights inventory and Rotator policy. No production Rust crates, KEEP rows or Go baseline are changed.

The maintainer disposition remains four gates CLOSED / OWNER-ACCEPTED UNVERIFIED. This is not an independent legal review, proof of source reuse rights, third-party license verification or public release authorization. Android collector status stays OPEN_PENDING_INDEPENDENT_REVIEW.

## Exact candidate CI

Every run below has exact `head_sha=d2a8ee292ccc33953f4e56f4ef08f35dffde681d`. All relevant jobs and required steps completed successfully.

| Workflow | Run | Jobs / conclusion |
|---|---:|---|
| Rust Fast CI (PR) | 48249430966 | 148115865548 — SUCCESS |
| Release Core SDK (PR) | 48249430995 | verify 148115865868; Android 148116860420; iOS 148116860430; freeze 148118723316 — all SUCCESS |
| Release Core SDK (branch push) | 48249419775 | verify 148115829617; Android 148117048660; iOS 148117048687; freeze 148118975318 — all SUCCESS |
| Mobile Bindings CI (PR) | 48249431162 | Android 148116063311; iOS 148116063900 — SUCCESS |

Publish guards were skipped as expected for PR/non-tag branch-push events. They are not a publish-only test. No local Cargo/Rustfmt/Clippy, Gradle or Xcode execution is claimed.

## Candidate bundle verification

Both exact-head `release-candidate-bundle` archives were downloaded and checked locally.

| Source | Run / artifact | Bytes | GitHub digest = recomputed SHA-256 |
|---|---|---:|---|
| PR | 48249430995 / 16258518139 | 36,569,814 | `72e8bca76c0f992cf2b8b1a08c99abfca6df15978869ba7485e9f35535ac136b` |
| Branch push | 48249419775 / 16258691126 | 36,569,796 | `67948e31ffe1e453b64ebe343b68d2fbc360686e747a41231a9e27d7c424d94b` |

Both outer archives contain 21 unique entries and pass ZIP integrity checks. Each `SHA256SUMS.txt` has exactly 20 payloads and all 20 payload hashes match. Nested SDK-docs, NOTICE/license, Android evidence, AAR and XCFramework archives also pass integrity checks. These are non-publishing candidate artifacts bound to the candidate source/run IDs, not published Release assets.

Observed evidence: SPDX-2.3 SBOM has 44 packages; Cargo inventory has 44 rows. Its generated metadata retains unresolved Cargo evidence for `libc@0.2.191` because of the bounded depth-4 scan. Android inventory reports 168 resolved Gradle coordinates, 182 rows, 73 copied texts, 15 NOASSERTION rows, 112 modules without copied license text and 128 unresolved items; its status remains OPEN_PENDING_INDEPENDENT_REVIEW. These are evidence counts, not legal conclusions.

## Previous findings reassessed

- **RGL-031 — CLOSED.** Rechecked bounded no-follow descriptor traversal and POM/file handling; no regression found.
- **RGL-032 — CLOSED.** Rechecked package-root/file-descriptor based copy, non-following opens, regular-file validation, bounded streaming copy and cleanup; no regression found.
- **RGL-033 — CLOSED on this SHA.** Independent APPROVED now rejects missing/NOASSERTION Cargo declarations and missing copied registry/Git license text. OWNER_ACCEPTED_UNVERIFIED continues to retain exact unresolved evidence without claiming row review.
- **RGL-034 — CLOSED on this SHA.** Archive open has its own 128 MiB file cap while POM default remains 1 MiB. Tests cover an archive larger than the POM cap but within archive cap, and an archive above its configured cap.

## Open finding

### RGL-035 — P1 — Independent APPROVED can accept an invalid non-empty Cargo SPDX expression

**Evidence**
- `bindings/scripts/package-headers-docs.sh:242–247` calls `normalize_spdx_license_expression(declared_license)`; on invalid/unknown SPDX text it emits an unresolved diagnostic and normalizes the SBOM declaration to `NOASSERTION`.
- The same file at `457–463` writes the **raw** Cargo `declared_license` string into `cargo-license-inventory.tsv`.
- `bindings/scripts/spdx_sbom.py:185–192` returns `("NOASSERTION", error)` for an expression rejected by the pinned SPDX parser.
- `bindings/scripts/validate-release-authorization.py:507–527` checks only blank/`NOASSERTION` declarations and missing copied text. It does not parse a non-empty expression, compare the raw TSV entry with its SPDX package record, or reject package metadata's SPDX-normalization error.
- `validate_license_disposition` at approximately `387–397` relies on this Cargo unresolved list before allowing independent `APPROVED`.
- `bindings/scripts/test-release-authorization.py:602–621` covers NOASSERTION + NOT_FOUND, but not a non-empty invalid SPDX expression with a copied license file.

**Impact and reproduction**

For a registry/Git Cargo row with `license_declared="Bogus-License"` (non-empty invalid SPDX text) and `license_files="licenses/example/LICENSE"` (non-empty copied-text evidence), the packager flags the SPDX expression as invalid and emits SBOM `NOASSERTION`, but the TSV retains the raw non-empty string. The current `validate_cargo_inventory` sees neither a blank/NOASSERTION declaration nor missing license text and can return no unresolved row. An otherwise complete independent `APPROVED` disposition can therefore pass this Cargo-specific gate despite a license expression that the SBOM could not represent. This is a validator bypass in the independent approval path; the two current candidate artifacts do not show such an invalid declaration.

**Required fix and acceptance**
1. In the independent APPROVED route, validate every Cargo expression using the same pinned SPDX parser/normalizer used by SBOM generation; reject parse errors/unknown identifiers, even when license text exists.
2. Bind the Cargo TSV package identity/declaration to the corresponding SPDX package record or an equivalent machine-verifiable per-package validation result, so SPDX `NOASSERTION` caused by parse failure cannot be approved using raw TSV text.
3. Ensure `release-package-metadata.json` unresolved SPDX-normalization diagnostics are included in the independent approval failure condition.
4. Preserve OWNER_ACCEPTED_UNVERIFIED unchanged: exact bundle/evidence remains bound, verification stays UNVERIFIED, no per-row approval is fabricated.
5. Add a synthetic end-to-end test with invalid non-empty SPDX expression plus copied LICENSE path; independent APPROVED must reject. Keep valid SPDX positive coverage and owner-accepted regression coverage.
6. Run applicable tests and fresh exact-new-SHA Rust Fast, Release Core SDK PR and branch-push, and Mobile Bindings CI. Download and recheck both new candidate bundles and all payload hashes before independent re-audit.

**Severity:** P1, because unresolved license metadata can bypass a mandatory independent distribution-authorization check. The owner-accepted path is not affected, and the current two bundles do not demonstrate this malformed input; nevertheless, the APPROVED gate is not fail-closed for the stated input.

## Decision

- P0=0; P1=1 (RGL-035); P2=0.
- Return RGL-035 to DEVELOPER as one batch on existing PR #9. No new branch/PR.
- Do not merge, tag, publish or mark DONE. Preserve all four owner-accepted gates and Android OPEN_PENDING_INDEPENDENT_REVIEW.
- PR #9 remains OPEN/DRAFT/UNMERGED; next role DEVELOPER, followed by independent AUDITOR re-review.

## Limitations

The integration could not read main branch protection configuration because the protection endpoint is permission-restricted; main protection is therefore NOT VERIFIED here. The release workflow still requires a valid protection response and a per-release authorization snapshot in its publish-only path. No publish-only workflow or actual published Release was tested. No live-upstream, production credential/signing, physical-device, third-party rights or independent legal/license clearance is claimed.
