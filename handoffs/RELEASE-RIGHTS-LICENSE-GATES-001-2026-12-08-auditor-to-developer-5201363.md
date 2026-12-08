# Auditor-to-Developer handoff — release pipeline remediation; rights remain blocked

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Audit report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-8e713ab.md`
- Audit report blob SHA: `9d6df3a7721c07c4a12434ed0ca6225d10a9c0dd`
- Audit report commit SHA: `52013634f6d91538189a62d1a72c6ef75f86a112`
- Current main base verified for the release remediation task: `8e713ab94963be450059e11098081e382c3ea08a`
- M8 technical merge SHA: `8b1805a2a188476d87bc29cfab76491b77c0c921`
- Audit result: P0=0, P1=3, P2=1. These are release-readiness findings; M8 runtime acceptance is retained.
- Next role: **DEVELOPER** for one consolidated release-pipeline remediation batch. Public publication remains **BLOCKED_ON_RIGHTS**.

## Required engineering remediation (RGL-003; mechanical part of RGL-004)

Create one dedicated post-M8 release-gate remediation branch from the freshly re-verified `main` SHA above and one PR for the complete batch. This is not a new numbered Milestone, must not reuse or force-update the merged M8 branch, and must not be split into slice PRs. Suggested work-branch identity: `rotator/release-pipeline-gates-20261208`.

Allowed paths for this remediation:
- `.github/workflows/release.yml`
- add `bindings/scripts/package-headers-docs.sh` and focused tests for it
- `docs/RELEASE_RIGHTS_INVENTORY.md` and a generated license/SBOM output or additional notice files only to record actual reviewed obligations
- narrowly necessary workflow validation/test files for a no-publish CI path

The current Release workflow has three independent engineering gaps:
1. `cargo run --release -p parity-cli -- verify-all` is unsupported by current `crates/parity-cli/src/main.rs`; use only supported `verify-m1`…`verify-m8` commands or implement and test an aggregate without weakening any verifier.
2. `bindings/scripts/package-headers-docs.sh` is referenced by the workflow but absent from the current tree.
3. The 48-line `release.yml` ends by uploading only `release-meta`; it does not build the Android AAR and iOS 15 XCFramework on appropriate runners, create and validate the headers/docs/SBOM output, create a GitHub Release, or attach the required assets.

Before finalizing the remediation candidate, independently verify the resulting full diff, preserve the rights fail-closed gate, run a no-publish/test-mode workflow against the exact candidate SHA, and confirm the Android/iOS/package outputs can be generated and hashed. Required release assets must include at least the AAR, XCFramework, C header, SDK documentation, and SBOM. The final real tag/Release must bind to its approved exact code SHA and actual asset hashes.

## Non-negotiable retained blockers

- **Do not create `docs/RELEASE_RIGHTS_APPROVAL.md` or set `status: APPROVED` without a real, reviewable maintainer/source-rights authorization.** A Developer or technical Auditor cannot create a legal grant.
- Keep `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. The current Go Core main has no root LICENSE/LICENSE.md, and the documented pinned Go code/test checkpoint does not convey copy/redistribution permission. The GPL-3.0 reference remains technical-reference-only unless a separate approved licensing decision exists.
- Keep `PM-FIXTURE-029_GLOBAL_AUDIT` OPEN until each of the 120 fixture-corpus files has independently reviewed origin/authorship/rights evidence; Git blob IDs and self-authored provenance notes are not enough.
- Keep the dependency/toolchain license and NOTICE/attribution determination open until the exact resolved Cargo, cbindgen, Gradle/AGP/Kotlin/AndroidX, Java, SDK/NDK/CMake and applicable Xcode components are inventoried and their inclusion in final distributable assets is understood.
- No tag, public Release, public SDK assets, or DONE while any rights/license gate remains open. Do not use a workflow run or workflow ZIP SHA as a substitute for the final published-asset SHA-256.
- Do not run local toolchain commands unless the tools actually become available, and never claim successful commands that did not run.

## Exit and return

On the one release-pipeline candidate, record its branch/base/head, complete diff, no-publish test/CI run and artifact identities, and current audit/rights disposition in the handoff. Do not call any rights gate closed because of this technical workflow change. Then return the exact candidate to an independent AUDITOR before any Reviewer acceptance or merge decision. Preserve root_attempt_count=204, strategy_switch_count=34, infra_failure_count=2, and same_root_failure_streak=0.
