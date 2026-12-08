# Reviewer → M8 Developer Handoff — M7-FFI-MOBILE-001

- Reviewer disposition: **M7 technical acceptance PASS; PR #7 merged**
- Work item completed: `M7-FFI-MOBILE-001`
- Reviewed candidate head: `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`
- Independent audit report blob: `c401460bc270270c54d7cc04e67458fd6fa14f70`
- Reviewer report: `reviews/M7-FFI-MOBILE-001-2026-12-08-reviewer-ae2677bf.md`
- PR: [#7](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/7), merged at 2026-12-08T08:39:43Z
- Verified merge commit / new `main` HEAD: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Old M7 remote branch is now `RETIRED_MERGED`; branch deletion is optional and must not gate M8.
- Next milestone: M8, work item `M8-FULL-AUDIT-RELEASE-GATES-001`
- Created and verified M8 branch: `rotator/m8-full-audit-release-gates-20261208`, exact branch HEAD `5bf7a6325001b95307760f2cfc32022947fa1570`, identical to the verified new `main` HEAD. The M7 merge/reviewer decision checkpoint was persisted on `rotator-state` before creating this branch.

## Review and exact-head evidence

The final reviewed M7 candidate `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` passed:
- Rust Fast CI run `48017469454`, job `147309937985`: completed/success; format, Clippy, build, workspace tests (253 passed / 0 failed), panic/unsafe policy and cargo-deny checks succeeded.
- Mobile Bindings CI run `48017469462`, exact head match: Android job `147309937952` success; iOS 15 job `147309937421` success.
- Android: 27 core-FFI tests, `parity-cli verify-m7`, AAR build/package/ELF inspection, emulator smoke, and minified Release consumer instrumentation `OK (2 tests)`, `INSTRUMENTATION_CODE: -1`.
- iOS 15: 27 core-FFI tests, `verify-m7`, device/simulator XCFramework build/inspection and simulator ABI/ProfileJSON/Cancel/close-drain smoke PASS.
- Final-head artifact metadata is recorded in the auditor report and state. The artifact SHA-256 digests are ZIP archive digests; do not describe them as extracted library/package hashes.
- No local cargo/Xcode/Gradle run was claimed; toolchain unavailable on the execution node.

The independent audit reported P0=0, P1=0, P2=1. Prior findings `AUD-M7-015`, `AUD-M7-016`, and `AUD-M7-017` are closed on this exact head. `docs/PARITY_MATRIX.md` remains byte-identical to main's M0 matrix blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`; no KEEP was removed/weakened.

## Explicitly accepted but NOT FIXED: AUD-M7-018

`bindings/android/beixiaoguo-core/build.gradle.kts` declares `minSdk = 23`, while `bindings/android/build-aar.sh` selects API-24 Rust target linkers and the current emulator smoke runs Android 35. Auditor established no current API-23-only strong import or reproduced crash; this remains a P2 compatibility-validation gap.

- Owner: DEVELOPER.
- Target: M8, retained as a mandatory pre-release check for the AAR.
- Deadline: before public distribution/release of any AAR that continues to claim minSdk 23.
- Required verification/closure: either build native Core for API 23 and smoke-test load/ABI query/client create/ProfileJSON/Close/injected-host callback on API-23 emulators for both arm64-v8a and x86_64; or raise/document the minimum to API 24 and verify that package contract. Preserve R8, ABI, lifecycle and exact-head tests.
- Do not mark fixed merely because M7 was merged. M8's independent AUDITOR and REVIEWER must verify closure before public release of the affected AAR.

## M8 work package — do not skip any retained gate

Start only from the verified M8 branch `rotator/m8-full-audit-release-gates-20261208` at base/head SHA `5bf7a6325001b95307760f2cfc32022947fa1570`. Read live `ROTATOR_STATE.md`, `docs/ROTATOR_AUTOMATION_POLICY.md`, `AGENTS.md`, `docs/ROADMAP.md`, `docs/PARITY_MATRIX.md`, `docs/PARITY_ACCEPTANCE.md`, and relevant baselines/previous handoffs before deciding M8's actual allowed paths and batch scope.

M8 is the full controlled repository audit, not a cosmetic release step. Preserve all KEEPs and synthetic-only/provenance rules. Explicitly track at least:
- `PM-FIXTURE-029_GLOBAL_AUDIT`: audit the full fixture/test provenance set; keep it open until independently verified.
- `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED`: Go parity for allowlisted guest-cookie names/values; apply the original acceptance test and exact verifier/CI criteria.
- `AUD-M7-018_ANDROID_API23_MINIMUM_VS_API24_CORE_BUILD_TARGET`: criteria above; mandatory before public AAR distribution if minSdk 23 remains.
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: source/reuse rights, MIT-only dependencies, licensing, NOTICE/attribution and redistribution authority. This remains a pre-release gate; do not infer authorization from MIT alone.
- Cross-cutting security/concurrency/cancellation/resource/ABI/API and dependency/license audit; exact M8 candidate CI and `parity-cli verify-m8`; independent AUDITOR then independent REVIEWER.

M8 technical acceptance can at most produce `RELEASE_CANDIDATE`. Do not tag or publish before source-rights/licensing approval; do not mark DONE until the published Release, Tag SHA, AAR, XCFramework, C header, SDK documentation, SBOM and per-asset SHA-256 are all verified consistently. Keep the CI/synthetic/device/live-upstream evidence boundaries explicit. No background worker is running.


## Post-merge checks

- After merge, the live main ref and PR #7 mergeCommit SHA both independently resolved to `5bf7a6325001b95307760f2cfc32022947fa1570`; PR #7 is CLOSED/MERGED.
- The post-merge Rust Fast CI run `48021714163` on the exact merge SHA completed/success. Post-merge Mobile Bindings CI run `48021714192` was still in progress at the last status snapshot; the PR-head Mobile Bindings workflow on `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` had already completed/success with both platform jobs and artifacts. Recheck the merge-SHA workflow before any release decisions; this does not make it safe to claim a public Release.
- New M8 branch was created only after the M7 merge and reviewer checkpoint were persisted; live branch ref is identical to the exact main SHA above. No M8 PR is open yet.
