# DEVELOPER to independent AUDITOR handoff — RELEASE-RIGHTS-LICENSE-GATES-001

Recorded UTC: 2026-12-09T08:05:21.266Z

## Live candidate

Repository: xiaobei206/beixiaoguo-core-rust
main SHA: 8e713ab94963be450059e11098081e382c3ea08a
Active branch: rotator/release-pipeline-gates-20261208
PR #9: OPEN / DRAFT / UNMERGED
Base SHA: 8e713ab94963be450059e11098081e382c3ea08a
Head SHA: c299bd7f91aedbfe5b50f992cb1ba84b638a0037
Compare: 66 commits ahead, 0 behind; 15 files; +6,708 / -48.
No other open PR. M6/M7/M8 refs are merged historical refs; cleanup remains deferred and is not a gate.

## RGL-035 remediation

The prior independent audit on d2a8ee292ccc33953f4e56f4ef08f35dffde681d found P1 RGL-035: independent APPROVED could accept an invalid, non-empty Cargo SPDX string when the license file had been copied, because the raw TSV declaration was not parsed/bound to the SBOM package and normalization errors were not included in the unresolved set.

Five commits on the same branch/PR remediate it:
- 10abb3c4c9255d2d6ede239d11edf9b872b09940 — bind Cargo inventory, SBOM and package metadata; add fixtures.
- 4f253b1ae628867eceace7700464eface35e7aeb — reuse the pinned SPDX normalizer/parser and add publish-only parser setup.
- b493e3f0ec1e794b623a4c79cfd86e7f9d9909a4 — include pinned SPDX requirements in immutable input comparison.
- 7881f6aea38db3fcc002d75849507ca078bd52a5 — install from trusted authorization checkout only after source-trust checks.
- c299bd7f91aedbfe5b50f992cb1ba84b638a0037 — fix row-specific SPDX mismatch diagnostic formatting.

Developer review of current bindings/scripts/validate-release-authorization.py found: it imports the same normalize_spdx_license_expression function from spdx_sbom.py; invalid expressions become unresolved even when a LICENSE path is recorded; Cargo package identities must be unique and exactly match SPDX package identities; each Cargo PURL must match exactly once; normalized license declarations are compared with SPDX licenseDeclared; Cargo.lock SHA-256 checksums are bound to the corresponding SPDX checksum; release-package-metadata.json is bound to source SHA, package version, SBOM path and package count; diagnostics must be sorted, unique, nonempty and package-bound, and all are added to the unresolved result. Independent APPROVED rejects any unresolved Cargo finding. OWNER_ACCEPTED_UNVERIFIED keeps the unverified path and does not fabricate per-row review.

Regression coverage in bindings/scripts/test-release-authorization.py includes invalid non-empty MIT/Unknown-License with a copied LICENSE file (must reject), unresolved package metadata diagnostic, missing local-path license text, valid MIT positive control, and owner-accepted unresolved evidence control. Developer review is not an independent audit; verify all logic, call sites, parser inputs and adversarial cases afresh.

## Exact-candidate CI

All four runs have exact head SHA c299bd7f91aedbfe5b50f992cb1ba84b638a0037 and completed successfully:
- Rust Fast CI PR: run 48255786925; job 148137036413 SUCCESS.
- Release Core SDK PR: run 48255786929; verify 148137037213, Android 148138327788, iOS 148138327814, freeze 148140140692 all SUCCESS. PR publish guard 148137039247 was skipped as expected.
- Mobile Bindings CI PR: run 48255787044; Android 148137185143 and iOS 148137185596 SUCCESS.
- Release Core SDK branch push: run 48255778215; verify 148137006893, Android 148138149254, iOS 148138149217, freeze 148141695888 all SUCCESS. Non-tag publish guard 148137010987 was skipped as expected.
No failed jobs or steps were found. Local Rust/Cargo/Rustfmt/Clippy/Gradle/Xcode toolchains were unavailable; no local execution is claimed. CI is GitHub Actions evidence only.

## Candidate bundle evidence

Both exact-source bundles were downloaded and independently checked. Both have 21 unique outer ZIP entries (including SHA256SUMS.txt), exactly 20 payloads, and all 20 payload SHA-256 values match their manifests. Both nested archives pass integrity checks: Android AAR 12 entries, iOS XCFramework ZIP 12, SDK docs ZIP 8, Cargo LICENSE/NOTICE ZIP 76, Android license-evidence ZIP 74.

PR bundle: run 48255786929 / artifact 16260744971; 36,569,848 bytes; GitHub digest equals recomputed SHA-256 1c7f7c60155a6669ab48d0791c115706d583213e0a5904dbd82a1b804d55547f.
Branch-push bundle: run 48255778215 / artifact 16261696431; 36,569,872 bytes; GitHub digest equals recomputed SHA-256 90eb5320254882d12b0b40d3395914fd6a5f77ff023a211ad4d39d8acbafeec9.

Both provenance files bind source SHA c299. The PR artifact identifies event pull_request, run 48255786929, ref refs/pull/9/merge, PR merge build SHA 03a2367f074f6056a54eea12094629e7bf421589. The push artifact identifies event push, run 48255778215, ref refs/heads/rotator/release-pipeline-gates-20261208, build SHA c299.

Cross-bundle comparison: same 20 payload names; 9 payloads are byte-identical and 11 differ due separate run context. The XCFramework ZIP differs only in Info.plist AvailableLibraries array ordering (device ios-arm64 entry position relative to simulator); all other XCFramework inner file contents including native libraries are byte-identical. The Cargo notices archive differs only in its embedded inventory markdown generated timestamp. Android summary's inventory hash is identical; Gradle reports differ in measured build duration and corresponding input-report hashes. SPDX difference is creation timestamp; package metadata/NOTICE timestamps and release provenance/toolchain workflow ref/SHA differ by expected run context. Both bundles independently pass their own exact manifests. Do not claim byte-for-byte reproducible cross-run artifacts.

## Retained evidence and restrictions

Both bundles have 44 Cargo inventory rows and 44 SPDX packages. There are 40 unresolved Cargo metadata diagnostics (including libc nested-scan depth-4 limits). These stay visible; the owner-accepted route does not convert them into independent package clearance.

Android evidence: 168 resolved Gradle coordinates, 182 inventory rows, 73 copied license/NOTICE texts, 15 NOASSERTION rows, 112 modules with no copied license text, 128 unresolved items. Status remains OPEN_PENDING_INDEPENDENT_REVIEW.

The four source/fixture/build-license/NOTICE gates remain CLOSED / OWNER-ACCEPTED UNVERIFIED. That is explicit owner risk acceptance, not independent legal/source-rights/third-party-license verification. Actual public release authorization remains false. Main protection remains NOT VERIFIED because the API endpoint is permission-restricted. No merge, tag, publication or DONE is authorized. Local toolchains unavailable. Failure counters remain root_attempt_count=228, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0. No background worker is running.

## Auditor action

Independently re-read live main/state, PR #9 complete 66-commit diff, exact candidate SHA, KEEP controls, RGL-035 implementation/tests, prior RGL-031–034 closures, exact-head CI jobs/steps, both candidate bundles and provenance. Reassess RGL-031 through RGL-035 on this new SHA. Produce a fresh report with P0/P1/P2, file/line evidence, impact, reproduction and closure criteria. Preserve four owner-accepted gates and Android OPEN_PENDING_INDEPENDENT_REVIEW. Do not modify production code/tests or merge. Return to DEVELOPER for any P0/P1 remediation. Forward to independent REVIEWER only if P0/P1 are zero. Keep PR #9 DRAFT; no tag, public Release, publication or DONE.

Previous audit: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-d2a8ee2.md (blob 4fb8262bfe08f521b379ad925344144ffc73d47a; reviewed SHA d2a8ee292ccc33953f4e56f4ef08f35dffde681d).
