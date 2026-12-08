# M7 DEVELOPER → AUDITOR Handoff — M7-FFI-MOBILE-001

- Handoff date: 2026-12-08 UTC
- Work item / failure group: `M7-FFI-MOBILE-001`
- Next role: **AUDITOR**
- Decision: **READY_FOR_FRESH_INDEPENDENT_AUDIT_ON_EXACT_FINAL_HEAD** (developer evidence only; not audit acceptance)
- Existing branch: `rotator/m7-ffi-mobile-bindings-20261207`
- Existing PR: #7, OPEN_DRAFT, unmerged
- Base/main SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Implementation/code SHA: `e0e65c13b6bd820502573b92d02e2d597b617820`
- Final documented PR-head SHA: `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`
- Current acceptance ledger blob SHA: `24b2405f3d81d9b7b776634af10cd169383f26b5`
- Current exact-head PR body reflects the final head and CI evidence. Updating PR description did not change the Git head.
- Current `docs/PARITY_MATRIX.md` is unchanged from main blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`.
- PR has 43 changed paths (37 added, 6 modified, 0 removed). The full diff and all changed paths are available directly on PR #7; re-fetch them rather than relying on this narrative.

## Exact final documented-head CI evidence

All evidence below was re-read against exact PR head `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`. The run, every job and all steps have completed successfully; neither workflow is still running.

| Workflow / job | Run ID | Job ID | Exact head SHA | Status |
|---|---:|---:|---|---|
| Rust Fast CI | `48017469454` | `147309937985` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | completed / success |
| Mobile Bindings CI — Android AAR | `48017469462` | `147309937952` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | completed / success |
| Mobile Bindings CI — iOS 15 XCFramework | `48017469462` | `147309937421` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | completed / success |

- Rust Fast job: release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory steps all succeeded. Log test summaries total **253 passed / 0 failed**. cargo-deny reports advisories, bans, licenses and sources `ok`.
- Android job: generated C header verification succeeded; M7 tests report **27 passed / 0 failed**; `parity-cli verify-m7` passed; AAR build and arm64-v8a/x86_64 inspection passed; KVM and emulator smoke passed. The test then installs the R8-minified Release consumer APK with its separate Debug instrumentation APK, consumes the exact AAR produced by this job and exercises both smoke tests. Log contains `OK (2 tests)` and `INSTRUMENTATION_CODE: -1`; each JNI callback-path assertion/counter passed.
- iOS job: generated C header verification, M7 tests (**27 passed / 0 failed**), `parity-cli verify-m7`, iOS 15 device/simulator XCFramework build/inspection and simulator ABI/client lifecycle smoke all passed. Simulator log explicitly reports PASS for ABI, ProfileJSON, Cancel and close/drain.
- These are CI and synthetic emulator/simulator results. The local execution node has no Rust toolchain; no local Cargo/Xcode/Gradle execution is claimed.

## Final documented-head artifact metadata

Both GitHub artifact records report workflow run `48017469462`, branch `rotator/m7-ffi-mobile-bindings-20261207`, and exact head SHA `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`. SHA-256 values below are archive ZIP digests, not digests of extracted library/directory contents.

- Android Release AAR: artifact `16148112893`, `beixiaoguo-core-android-aar`, **2,030,917 bytes**, `sha256:3d7e052ad6252b82033a95047da8e8c8e980fafce4cae3ea9bb797ec3bb21c1d`, expires `2026-12-22T08:19:31Z`.
- iOS 15 XCFramework: artifact `16148607889`, `beixiaoguo-core-ios15-xcframework`, **35,128,326 bytes**, `sha256:345bfeefa9525b3d69982e2aaf51457492150172def1e858639139b3324e801a`, expires `2026-12-22T08:20:43Z`.

Earlier code/workflow head `12d1f4f69835a3a10340a5daaba7d022575d0b11` also passed exact-head Rust run `48015950110` and Mobile run `48015949953`; its artifacts/evidence have already been appended to `docs/PARITY_ACCEPTANCE.md`. Current final-head artifacts above supersede those older artifacts for final review.

## Combined remediation batch — developer claims for independent verification

This M7 candidate addresses the prior independent report `audits/M7-FFI-MOBILE-001-2026-12-08-audit-fbf94af0.md` (blob `a3b71ec94a0c33ad2f1a9efe13f72f86478db331`). Its old reviewed head was `fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f`; decision was AUDIT_RETURN_TO_DEVELOPER, P0=0, P1=1, P2=2. That report is historical; do not treat the new candidate as accepted until this fresh review completes.

- **AUD-M7-015 (P1, R8/JNI host callback keep rules):** `bindings/android/beixiaoguo-core/consumer-rules.pro` now retains `BeixiaoguoHostCallbacks` and its exact five native-reflected method names `exchange`, `sign`, `registrationEncode`, `cancelAll`, `close`, plus consumer implementations and the Kotlin `Companion` member. A minified Release consumer project consumes the exact Release AAR from the same job; test assertions check callback method names, construction, execution and callback counters. Verify the merged R8 rules are truly packaged and applicable to downstream consumers; the smoke result alone is not a substitute for inspecting the rules and JNI descriptors.
- **AUD-M7-016 (P2, one Close deadline):** Kotlin and Swift wrappers compute monotonic close deadlines and pass only the remaining budget to native close. Android instrumentation and iOS simulator smoke use blocking bridge doubles, verify cancellation can enter while an operation is blocked, enforce close ordering, check the native bridge receives a reduced positive grace rather than a restarted full 5,000 ms and bound total elapsed time. Inspect interruption, already-closed/concurrent close and zero-budget behavior independently.
- **AUD-M7-017 (P2, unrelated lifecycle callers):** Core lifecycle admission now serializes ordinary callers using a mutex while retaining thread-local same-client callback re-entry rejection. Named regressions include `independent_cold_start_lifecycle_calls_are_serialized_not_rejected`, `independent_due_revalidation_calls_share_the_completed_transition`, and `same_client_reentry_during_profile_replacement_is_rejected_without_deadlock`. Independently inspect race coverage, registration/activation exactly-once behavior, lock order, callback re-entry, cancellation and close interactions.
- Prior independent findings `AUD-M7-013` and `AUD-M7-014` were marked closed by the previous Auditor based on the ordered lifecycle callback worker, context lifetime protection and same-client re-entry guard. Confirm these protections remain intact on the final head.

## Required independent audit checklist

1. Re-read live `main`, `rotator-state`, this whole state ledger, current policy, roadmap, `AGENTS.md`, `docs/PARITY_MATRIX.md`, `docs/PARITY_ACCEPTANCE.md`, current PR state/base/head, the full current PR diff, all 43 changed paths and each relevant SHA's workflow run/job/step conclusion/log.
2. Recheck all KEEPs, API inventories and existing-Go contract; verify no deleted tests, relaxed assertions, hidden mocked success, unapproved source use, license/provenance regression, credentials, real cookies, or DRM key material. Inspect ABI/FFI pointer/string ownership, panic boundary, JNI names and R8 rules, Swift closures/context lifetime, thread-safety, resource bounds, one-deadline cancellation and close semantics, and target/architecture packaging.
3. Independently verify the M7 fixture provenance and update-manifest/hash/length/platform/architecture/version/ABI checks, plus the Android minified Release consumer test and iOS 15 simulator smoke. Do not describe synthetic CI as physical-device/live-upstream/production signing/DRM proof.
4. Report each new or reopened P0/P1/P2 with an ID, severity, path/line, evidence, impact, reproducible path and fix standard. Do not modify production/test code, self-approve or merge. If P0/P1 remains, return one consolidated remediation batch to DEVELOPER on this same branch/PR. If P0/P1 is zero and applicable acceptance gates pass, write an independent audit report plus handoff/state on `rotator-state`; only then may the independent REVIEWER act.

## Preserved gates, counters and authority

- Counters are preserved: `root_attempt_count=196`, `strategy_switch_count=30`, `infra_failure_count=1`, `last_deep_replan_at_root_attempt_count=181`. The current fully green code-head and documentation-head workflows reset `same_root_failure_streak=0`; do not rewrite any cumulative counter.
- Retained KEEP rows include `PM-CLIENT-001`, `PM-CLIENT-002`, `PM-CATALOG-017`, `PM-DEVICE-004`, `PM-DEVICE-005`, `PM-PLAYBACK-023`, `PM-PLAYBACK-024`, `PM-PLAYBACK-030`, `PM-DANMAKU-022`, `PM-MOBILE-026`, `PM-MOBILE-027`, `PM-MOBILE-028`.
- Open gates remain `PM-FIXTURE-029_GLOBAL_AUDIT`, `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` and `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED`.
- The retained merged M6 branch ref is historical and `CLEANUP_DEFERRED` is not a gate. Do not delete/repoint it to move M7 forward.
- No merge, tag, Release or DONE is authorized by this handoff.
