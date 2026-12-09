# DEVELOPER → AUDITOR Handoff — Release Rights/License Gate Remediation — d2a8ee2

- Recorded at (UTC): 2026-12-09T07:16:15Z
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Exact candidate SHA: `d2a8ee292ccc33953f4e56f4ef08f35dffde681d`
- Parent candidate: `a3dc62bf948f8cf7732cdaa3f808108655a19bb3`
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Existing branch / PR: `rotator/release-pipeline-gates-20261208` / PR #9
- PR remains OPEN / DRAFT / UNMERGED. This is the only active release-remediation branch and open PR.
- Developer decision: remediation batch complete; exact-head CI and both non-publishing candidate bundles independently verified; request independent AUDITOR re-review.
- No merge, tag, published Release, or DONE status is requested or authorized.

## RGL-033 — P1 — Independent APPROVED disposition with unresolved Cargo evidence

Implemented in `bindings/scripts/validate-release-authorization.py` and its tests:

- `validate_cargo_inventory()` now returns unresolved evidence rows (blank/NOASSERTION license declarations and missing LICENSE/NOTICE text for registry/Git-sourced packages).
- The independent `APPROVED` disposition rejects any such unresolved Cargo evidence. The Android/Gradle exception ledger cannot be implicitly used to cover Cargo rows.
- `OWNER_ACCEPTED_UNVERIFIED` remains an explicit owner-risk route: evidence hashes remain bound to the exact candidate bundle, unresolved Cargo rows are preserved, and the disposition remains UNVERIFIED. No independent review or legal clearance is claimed.
- Regression tests prove independent APPROVED rejects an unresolved Cargo row and the owner-accepted route retains it as UNVERIFIED.
- `docs/RELEASE_RIGHTS_INVENTORY.md` documents the mode-specific behavior.

## RGL-034 — P2 — Gradle archives incorrectly using the 1 MiB POM cap

Implemented in `bindings/scripts/collect-gradle-license-inventory.py`:

- The archive caller now explicitly passes `MAX_COMPRESSED_ARCHIVE_BYTES` (128 MiB) to `open_regular_file_beneath()`.
- POM reads retain the 1 MiB default.
- Existing no-follow/nonblocking descriptor traversal, regular-file validation, 128 MiB per-archive cap, 512 MiB per-component archive budget, ZIP-member cap and bounded license/NOTICE member reads remain in place.
- Tests cover an archive larger than 1 MiB but below the archive cap being scanned, an over-cap archive remaining unresolved, and the existing malicious/oversized archive cases.
- The first a3dc62 CI attempt exposed a stale diagnostic-string expectation in the older 64-byte cap regression: the descriptor opener rejects the file before the later ZIP-size guard, and now reports a generic regular-file size-cap error. The follow-up commit changes only that assertion to require both the no-follow traversal omission and the regular-file cap diagnostic. The unresolved status and omission-count checks are retained. No production logic was changed by this follow-up.

## Exact-head CI — all required jobs passed

Every listed run was fetched by run ID and its `head_sha` matched `d2a8ee292ccc33953f4e56f4ef08f35dffde681d`.

| Workflow / event | Run | Required jobs |
|---|---:|---|
| Rust Fast CI / pull_request | 48249430966 | 148115865548 — SUCCESS |
| Release Core SDK / pull_request | 48249430995 | Verify 148115865868 — SUCCESS; Android 148116860420 — SUCCESS; iOS 148116860430 — SUCCESS; Freeze 148118723316 — SUCCESS; publish guard 148115868043 — SKIPPED as expected for PR |
| Release Core SDK / branch push | 48249419775 | Verify 148115829617 — SUCCESS; Android 148117048660 — SUCCESS; iOS 148117048687 — SUCCESS; Freeze 148118975318 — SUCCESS; publish guard 148115832035 — SKIPPED as expected for non-tag push |
| Mobile Bindings CI / pull_request | 48249431162 | Android 148116063311 — SUCCESS (including emulator library/minified Release AAR smoke tests); iOS 148116063900 — SUCCESS (including simulator ABI/client lifecycle smoke) |

The Release Core SDK verify jobs passed formatting, Clippy, locked workspace build/test, parity verifiers M1–M8, cargo-deny, generated C header/ABI, SPDX, package-generator tests, Android/Gradle license inventory tests, fail-closed release-authorization tests, SDK docs and SBOM generation.

## Independently verified non-publishing release bundles

| Bundle | Run / artifact ID | Bytes | GitHub digest = recomputed SHA-256 |
|---|---|---:|---|
| PR candidate | 48249430995 / 16258518139 | 36,569,814 | `72e8bca76c0f992cf2b8b1a08c99abfca6df15978869ba7485e9f35535ac136b` |
| Branch-push candidate | 48249419775 / 16258691126 | 36,569,796 | `67948e31ffe1e453b64ebe343b68d2fbc360686e747a41231a9e27d7c424d94b` |

For both bundles independently:
- Outer ZIP has 21 unique entries and passes integrity checks.
- `SHA256SUMS.txt` names exactly 20 unique payload files; all 20 payload hashes pass.
- Nested XCFramework, AAR, SDK docs, third-party notices and Android license evidence ZIPs have no duplicate paths and pass ZIP integrity checks.
- AAR contains both `arm64-v8a` and `x86_64` entries.
- `release-build-provenance.txt` and package metadata bind the bundle to the exact source SHA, corresponding run ID and non-publishing event (`pull_request` or branch `push`).
- SPDX SBOM contains 44 packages.

The generated Android license summary remains `OPEN_PENDING_INDEPENDENT_REVIEW`: 168 resolved Gradle coordinates, 182 inventory rows, 73 copied license/NOTICE texts, 15 NOASSERTION rows, 112 resolved modules without copied license text, and 128 unresolved items. This is deliberately not represented as license approval or legal clearance.

## Preserved maintainer disposition and remaining controls

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, and `NOTICE_ATTRIBUTION_GATE` remain CLOSED / OWNER-ACCEPTED UNVERIFIED as directed by the maintainer.
- RGL-001 upstream source rights, RGL-002 fixture provenance and RGL-004 build-tool license/NOTICE uncertainty remain OWNER-ACCEPTED UNVERIFIED.
- No independent legal/source-rights verification is claimed.
- Both candidate bundles are non-publishing only. Per-release owner approval, tag and publication authorization remain separate and are not supplied by these CI results.
- Local Rust/Cargo/Gradle/Xcode toolchains were unavailable in this execution environment; no local execution is claimed. The stated checks are GitHub Actions evidence.

## AUDITOR request

Independently re-read live main, rotator-state, PR #9 diff, exact candidate `d2a8ee292ccc33953f4e56f4ef08f35dffde681d`, all KEEP and release-rights/license constraints, this handoff, the prior audit and the exact-head CI/artifacts. Reassess RGL-033 and RGL-034 on the new SHA and report all new P0/P1/P2 findings with evidence, impact, reproduction and closure criteria. Confirm the owner-accepted paths remain explicitly UNVERIFIED. Do not merge, tag, publish, or mark DONE. If P0/P1 are zero and all acceptance gates hold, hand the candidate to the independent REVIEWER.
