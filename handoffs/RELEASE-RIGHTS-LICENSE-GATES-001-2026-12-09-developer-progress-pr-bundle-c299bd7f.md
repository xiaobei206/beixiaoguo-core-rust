# Developer progress — RGL-035 — PR bundle independently byte-checked; push/mobile CI pending

Recorded: 2026-12-09T08:01:39.703Z

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Active branch: `rotator/release-pipeline-gates-20261208`
- PR #9: OPEN / DRAFT / unmerged; base `8e713ab94963be450059e11098081e382c3ea08a`; head `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`; 66 commits, 15 paths (+6,708 / -48).
- PR candidate Release Core SDK CI run 48255786929 completed SUCCESS at exact head c299; required verify, Android, iOS and freeze jobs all passed. PR publish guard was skipped as expected.
- Rust Fast CI PR run 48255786925 completed SUCCESS at exact head c299. All required job steps passed, including format, clippy, locked build/test, M8 fixture verifier and cargo-deny checks.
- PR candidate bundle artifact 16260744971 from run 48255786929: 36,569,848 bytes; GitHub digest and independently recomputed SHA-256 both `1c7f7c60155a6669ab48d0791c115706d583213e0a5904dbd82a1b804d55547f`. ZIP integrity passes; 21 unique entries including checksum file; exactly 20 payload paths match manifest; all 20 payload hashes pass. Nested AAR (12 entries), XCFramework (12), SDK docs (8), Cargo NOTICE archive (76), and Android license evidence archive (74) all pass ZIP integrity. `release-build-provenance.txt` binds source SHA c299 to PR run 48255786929 and indicates non-publishing PR artifact.
- Mobile Bindings CI run 48255787044 is exact-head: Android job 148137185143 SUCCESS; iOS job 148137185596 has uploaded its artifact but is still at GitHub's final Complete job state. Treat the workflow as pending until final job/run conclusion is SUCCESS.
- Release Core SDK branch-push run 48255778215 is exact-head: verify job 148137006893 SUCCESS; Android job 148138149254 SUCCESS; iOS job 148138149217 IN_PROGRESS; freeze candidate bundle not yet produced. Expected non-tag publish guard skipped.
- No failures observed at the latest poll. Do not count pending workflows as infrastructure failure. All other current-head CI evidence is exact c299; prior SHA artifacts are not reusable.

## RGL-035 change summary

- The independent APPROVED validator imports the same SPDX normalizer and pinned parser as SBOM generation; invalid non-empty expressions now add unresolved findings even when copied license text exists.
- Cargo inventory package identity set is matched exactly to SPDX package identity set. Each record must carry the corresponding Cargo PURL; normalized license declaration must match SPDX `licenseDeclared`; Cargo.lock SHA256 is checked against SPDX checksums.
- Package metadata source SHA/version/SBOM path/package count are bound. Unresolved diagnostics must be nonempty, sorted/unique and package-bound; all diagnostics are added to the unresolved set.
- Independent APPROVED rejects any unresolved Cargo evidence. OWNER_ACCEPTED_UNVERIFIED retains exact evidence and UNVERIFIED semantics without claiming per-row review.
- Regression tests include invalid non-empty SPDX with a copied LICENSE path, unresolved package metadata diagnostic, missing local path license, valid MIT control, and owner-accepted unresolved control.
- Current branch workflow installs pinned SPDX dependencies for verification. Publish-only installs from the trusted authorization checkout after immutable source checks; requirements file is included in the source/main equality input set.

## Preserved boundaries

Four canonical rights/license gates remain CLOSED / OWNER-ACCEPTED UNVERIFIED. This is risk acceptance only, not independent legal/source-rights verification and not public release approval. Android Gradle/toolchain inventory remains OPEN_PENDING_INDEPENDENT_REVIEW. No merge, tag, publication or DONE is authorized. Main branch protection is still NOT VERIFIED due endpoint permission restriction. Local Rust/Cargo/Gradle/Xcode toolchains are unavailable; no local execution is claimed. M6/M7/M8 refs are retired merged refs; cleanup is deferred, not a gate. No background worker is running. Failure counters remain root_attempt_count=228, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0.

## Next action

Finish exact-c299 Mobile Bindings CI and Release Core SDK branch-push CI. Inspect all remaining jobs/steps; if any fail, collect full logs and batch-fix on existing PR #9, then rerun exact-head CI. Download and independently verify the exact-c299 branch-push release-candidate-bundle and every payload hash. Once all required checks and bundles pass, create a final developer-to-auditor handoff. Independent AUDITOR must review exact SHA c299 and RGL-035 plus retained controls. No merge, tag, publication or DONE.
