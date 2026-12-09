# Independent AUDITOR report — RELEASE-RIGHTS-LICENSE-GATES-001

- Reviewed UTC: 2026-12-09T08:13:16.471Z
- Repository: xiaobei206/beixiaoguo-core-rust
- Reviewed candidate: c299bd7f91aedbfe5b50f992cb1ba84b638a0037
- Base: main@8e713ab94963be450059e11098081e382c3ea08a
- Branch / PR: rotator/release-pipeline-gates-20261208 / #9
- Live PR: OPEN / DRAFT / UNMERGED
- Diff: 66 commits ahead, 0 behind; 15 files; +6,708 / -48
- Decision: PASS TO INDEPENDENT REVIEWER
- Findings: P0=0; P1=0; P2=2

## Scope and live facts

I independently refreshed main, rotator-state, all remote branch refs, open PRs, PR #9 metadata, the complete changed-path inventory, the latest developer handoff, the prior RGL-035 audit, current candidate source files, workflow evidence and both exact-candidate bundle artifacts.

Live main is 8e713ab94963be450059e11098081e382c3ea08a. Live rotator-state before this audit was a84f5ee9875b93641eec6b2bb8680cebf159e14e. PR #9 is the sole open PR and remains DRAFT / UNMERGED, with base 8e713ab94963be450059e11098081e382c3ea08a and exact head c299bd7f91aedbfe5b50f992cb1ba84b638a0037. The only active post-M8 work branch is rotator/release-pipeline-gates-20261208. M6/M7/M8 refs are merged historical refs; their retained refs do not constitute additional active Milestone branches or block this work. No branch cleanup was attempted.

The 15 changed paths are confined to release workflow, packaging and license-evidence tooling/tests, the release-rights inventory and Rotator policy. No Go baseline, Rust production crate, KEEP record, fixture corpus, PARITY_MATRIX or PARITY_ACCEPTANCE path is modified by this PR. The policy and rights-inventory changes accurately record the maintainer's explicit four-gate disposition as CLOSED / OWNER-ACCEPTED UNVERIFIED and expressly avoid claiming independent legal/source-rights verification.

## Exact-candidate CI

All four current-candidate runs were refreshed and every listed run has head_sha c299bd7f91aedbfe5b50f992cb1ba84b638a0037. All required jobs and steps completed successfully:

| Workflow / event | Run | Verified jobs | Result |
|---|---:|---|---|
| Rust Fast CI / pull_request | 48255786925 | 148137036413 | SUCCESS |
| Release Core SDK / pull_request | 48255786929 | verify 148137037213; Android 148138327788; iOS 148138327814; freeze 148140140692 | SUCCESS |
| Mobile Bindings CI / pull_request | 48255787044 | Android 148137185143; iOS 148137185596 | SUCCESS |
| Release Core SDK / push | 48255778215 | verify 148137006893; Android 148138149254; iOS 148138149217; freeze 148141695888 | SUCCESS |

The publish-only guard jobs were skipped as expected for pull_request and non-tag push events. No publish-only workflow_dispatch, tag, GitHub Release or public asset publication was run or verified. Local Rust/Cargo/Rustfmt/Clippy/Gradle/Xcode toolchains were unavailable; no local execution is claimed.

## Exact-candidate artifact verification

Both workflow artifacts were independently downloaded and checked from their local bytes:

| Source | Run / artifact | Bytes | Recomputed SHA-256 |
|---|---|---:|---|
| PR candidate | 48255786929 / 16260744971 | 36,569,848 | 1c7f7c60155a6669ab48d0791c115706d583213e0a5904dbd82a1b804d55547f |
| Branch-push candidate | 48255778215 / 16261696431 | 36,569,872 | 90eb5320254882d12b0b40d3395914fd6a5f77ff023a211ad4d39d8acbafeec9 |

Each outer ZIP has 21 unique entries, exactly 20 manifest payloads, a successful ZIP integrity check, and all 20 recomputed payload hashes match SHA256SUMS.txt. Both provenance files bind source SHA c299bd7f91aedbfe5b50f992cb1ba84b638a0037 and their respective run IDs / event / ref. Each nested archive was also opened and passed its integrity test: Android AAR (12 unique entries), iOS XCFramework ZIP (12), SDK docs ZIP (8), Cargo license/NOTICE ZIP (76), Android license-evidence ZIP (74).

For both bundles, Cargo inventory has 44 rows and SPDX SBOM has 44 packages. The declared 73 copied Cargo license paths are all present in the NOTICE ZIP; all 80 non-empty Cargo TSV path references resolve to archive entries. Package metadata preserves 40 unresolved Cargo diagnostics. Android evidence remains 168 resolved coordinates, 182 rows, 73 copied license texts, 15 NOASSERTION rows, 112 modules without copied text and 128 unresolved items. The Android review status remains OPEN_PENDING_INDEPENDENT_REVIEW. The two bundles contain expected run-specific generated metadata differences; they are independently valid against their own manifests and are not claimed byte-for-byte reproducible across runs.

## Previous findings reassessed

- RGL-031 — CLOSED on this candidate. The shared portable path policy rejects traversal, absolute/backslash, Win32 alias/device and invalid path components (bindings/scripts/bounded_scan.py:17-55). Directory enumeration is capped and deterministic (67-88). Gradle cache coordinate traversal uses descriptor-relative no-follow opens (collect-gradle-license-inventory.py:129-210), and recursive cache enumeration is bounded and reports omissions (639-689). The regression suite includes Win32 aliases, symlinked cache paths/ancestors and bounded enumeration.
- RGL-032 — CLOSED on this candidate. Cargo package roots and path components are opened with O_NOFOLLOW/O_DIRECTORY descriptor traversal (bindings/scripts/release_license_copy.py:22-55, 58-104); leaf files are opened nonblocking and checked as regular files. Copying is streamed under per-file and aggregate limits with temporary-file cleanup and atomic replacement (106-166). Race, symlink replacement, non-regular file and byte-budget regressions are present.
- RGL-033 — CLOSED on this candidate. Missing/NOASSERTION declarations, invalid expressions and missing license text are unresolved for every source type (validate-release-authorization.py:555-572). Independent APPROVED rejects any unresolved Cargo item (399-403). OWNER_ACCEPTED_UNVERIFIED deliberately preserves unresolved evidence and does not fabricate per-row review.
- RGL-034 — CLOSED on this candidate. POM files retain their 1 MiB cap while compressed archive inputs have a separate 128 MiB cap and aggregate/member limits (collect-gradle-license-inventory.py:35-48, 815-857). ZIP members are streamed under an actual decompressed-byte cap (692-713). Regression tests cover archives over the POM cap, over the archive cap, forged sizes and member-count preflight.
- RGL-035 — CLOSED on this candidate. The release validator imports the same pinned SPDX normalizer used by SBOM generation (validate-release-authorization.py:534-539; spdx_sbom.py:185-192). Every Cargo expression is normalized and parse errors are added to unresolved findings even when a file path is present (555-572). Cargo and SPDX package identity sets must match exactly, each PURL must bind once, normalized declarations must match SPDX licenseDeclared, and Cargo.lock SHA256 checksums are bound to SPDX checksums (582-654). Package metadata is bound to source SHA/version/SBOM path/package count; diagnostics must be canonical, non-empty and package-bound, then join the unresolved set (656-690). Independent APPROVED rejects that complete set (399-403). The new end-to-end regression supplies invalid non-empty MIT/Unknown-License with an actually copied LICENSE path and an SBOM NOASSERTION, verifies the archive entry, then asserts independent approval rejects it (test-release-authorization.py:737-757). Positive valid-MIT, metadata-diagnostic and owner-accepted-unverified cases are retained.

No P0/P1 defect was found in the reviewed exact candidate or retained RGL-031–034 controls.

## P2 follow-ups

### RGL-036 — P2 — PR description is stale

The current PR body still presents 775f70598db88c1ca869bd033ac11e129fdd1a13 as the live candidate and reports 49 commits / 12 paths with earlier CI evidence. The live PR is at c299bd7f91aedbfe5b50f992cb1ba84b638a0037, 66 commits / 15 paths (+6,708/-48), and its exact-head runs are those listed above. This is a traceability/documentation issue, not a candidate-code defect.

Acceptance: update the PR's leading live-status section to the current base/head/diff, current exact-head CI runs and latest audit; preserve older candidate notes only as clearly labeled history.

### RGL-037 — P2 — main branch protection is currently absent and blocks the publish-only gate

The live branches endpoint reports main protected=false. The direct branch-protection endpoint returned 403 Resource not accessible by integration, so the exact protection JSON could not be inspected. The release validator requires at least one approving PR review, stale-review dismissal, latest-push approval and administrator enforcement (validate-release-authorization.py:218-238). The publish-only workflow fetches and validates that protection response before authorization/publication (.github/workflows/release.yml:526-573). The current candidate CI did not exercise publish-only; its publish guards were expectedly skipped.

This is fail-closed rather than a bypass, but it is a real external release prerequisite. Acceptance: the maintainer configures the required main protection/ruleset and independently verifies the protection response and a controlled publish-only authorization run before any public release. Do not weaken or skip the check.

## Retained dispositions and restrictions

The four rights/license gates remain CLOSED / OWNER-ACCEPTED UNVERIFIED. This is explicit maintainer risk acceptance only, not independent source-similarity, source-rights, fixture-origin, complete third-party license or NOTICE clearance. Android inventory remains OPEN_PENDING_INDEPENDENT_REVIEW. The current audit does not authorize a tag, public Release, publication or DONE.

PR #9 remains OPEN / DRAFT / UNMERGED. No code or test was modified by the Auditor; no merge, tag, publication, branch deletion or rights-gate reclassification was performed. Branch cleanup for merged M6/M7/M8 refs remains deferred and is not a gate.

## Decision

P0=0; P1=0; P2=2 (RGL-036, RGL-037). RGL-031 through RGL-035 are closed on exact candidate c299bd7f91aedbfe5b50f992cb1ba84b638a0037. Hand off to the independent REVIEWER for a fresh decision. The Reviewer must independently refresh live state, PR diff, exact-SHA CI, artifact evidence and this report. Keep PR #9 DRAFT pending that decision. RGL-037 remains a hard external prerequisite for actual publication; no public release is authorized by this audit.
