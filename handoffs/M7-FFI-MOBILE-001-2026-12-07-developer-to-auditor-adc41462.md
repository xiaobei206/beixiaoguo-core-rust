# M7-FFI-MOBILE-001 — Developer to independent Auditor

Date: 2026-12-07  
Role completed: DEVELOPER  
Next role: AUDITOR  
Work item / failure group: M7-FFI-MOBILE-001  
Repository: `xiaobei206/beixiaoguo-core-rust`

## Candidate identity and live PR facts

- Main/base SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`.
- Active branch: `rotator/m7-ffi-mobile-bindings-20261207`.
- Implementation code checkpoint: `621f15a2a265608051c93d7787c28d6a2a59c1ea`.
- Final PR head / workflow-concurrency correction commit: `adc414620eb0ec9779c0786ef75e8fe32aef6e84`.
- The final commit changes the existing Mobile Bindings workflow concurrency behavior (`cancel-in-progress: false -> true`) so a superseded same-PR workflow cannot block new exact-head platform validation. This is not a branch move or force-push. Full PR #7 diff must be independently fetched and assessed.
- PR #7: [feat(m7): add mobile FFI bindings and platform packaging](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/7), state OPEN, draft=true, base main, current head `adc414620eb0ec9779c0786ef75e8fe32aef6e84`, 35 changed files, +5,068 / -21.
- Remote branch inventory has the two permanent branches plus historical M6 ref and exactly one active M7 development branch. M6 is merged/retired; retained ref is `CLEANUP_DEFERRED` and is not a gate.

## Exact-head CI evidence

All evidence below was re-fetched from GitHub after the workflow completed. Every listed run/job is bound to final PR head `adc414620eb0ec9779c0786ef75e8fe32aef6e84`.

1. [Rust Fast CI run #47945779644](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47945779644) — completed/success; job `147070756170`.
   - `Verify release panic and unsafe policy`: success.
   - Format, Clippy, Build, Test: success.
   - Dependency license/advisory check: success; cargo-deny reported advisories=ok, bans=ok, licenses=ok, sources=ok.
2. [Mobile Bindings CI run #47945779698](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47945779698) — completed/success; exact `head_sha` equals the current PR head.
   - iOS job `147070930744`, “iOS 15 XCFramework (device + simulator)”: completed/success. Header-symbol validation, `cargo test --locked -p core-ffi`, `cargo run --locked -p parity-cli -- verify-m7`, device and simulator XCFramework build/inspection, Swift source typecheck and artifact upload succeeded. Verifier printed: “M7 verification passed: ABI contract, fixture provenance hashes, mobile API inventory and synthetic update-manifest validation.”
   - Android job `147070931099`, “Android AAR (arm64-v8a + x86_64)”: completed/success. Header-symbol validation, `core-ffi` tests, `verify-m7`, Rust cross-build and Gradle AAR assembly/inspection succeeded. Build log confirmed `BUILD SUCCESSFUL` and `Android AAR verified`; checked archive entries include `classes.jar`, both `libcore_ffi.so` ABI libraries and both `libbxg_jni.so` ABI libraries.
   - Uploaded exact-head workflow artifacts: `beixiaoguo-core-ios15-xcframework`, ID `16116922321`, 34,627,719 bytes, expires 2026-12-21T23:38:54Z; `beixiaoguo-core-android-aar`, ID `16116372387`, 1,952,787 bytes, expires 2026-12-21T23:39:57Z. Both were unexpired when checked and identify the same exact head SHA.
3. Superseded mobile runs #47943318602 (head `c71e4d2c87c0deee9790f72d9f840748bdef9891`) and #47944351828 (head `621f15a2a265608051c93d7787c28d6a2a59c1ea`) ended cancelled after the concurrency correction. They are not current-head platform evidence and are not substituted for the successful run above.

No local Rust/Android SDK/Xcode command was executed or claimed in this Rotator environment. CI ran on GitHub-hosted runners. These results do not establish live-upstream parity, physical-device acceptance, real-world signing/registration callbacks, real media playback, or production DRM behavior. No audit/review has yet occurred; merge/release remain unauthorized.

## Independent audit scope — do not trust this handoff in lieu of rechecking

Please independently re-fetch the current main and rotator-state HEADs, the complete PR #7 diff and changed-file patches, the current PR head/base, all exact-head run/job/step conclusions and logs, uploaded artifacts and relevant acceptance/matrix/baseline records. Audit the full candidate, not just the workflow delta.

Required KEEP/contract coverage includes:
- `PM-MOBILE-026`, `PM-MOBILE-027`, `PM-MOBILE-028`: full Go mobile API §5 signature/argument/return JSON inventory parity between Swift and Kotlin.
- `PM-CLIENT-001`, `PM-CLIENT-002`: construction/no-I/O/resource defaults, close/cancel/transport lifecycle.
- `PM-CATALOG-017`: SeriesBatch de-duplication/order/chunk/fallback and a single non-resettable total request budget.
- `PM-DEVICE-004`, `PM-DEVICE-005`: profile validity, registration/activation/heartbeat/recovery, refusal/error mapping, persist-before-replace/failed-replacement preserves the old valid profile, and reset semantics.
- `PM-PLAYBACK-023`, `PM-PLAYBACK-024`, `PM-PLAYBACK-030`: reuse of existing V103 resolver/routes and budget; stream/key association and no KeyMaterial in ordinary JSON, logs, diagnostics or platform return objects.
- `PM-DANMAKU-022`: bounded arguments, time-window/start/cursor semantics and output JSON.
- `PM-FIXTURE-029`: global Go test/fixture source-rights inventory remains PENDING and needs its global audit; verify the M7 fixture provenance is genuinely synthetic, hashes match, verifier checks the files/non-vacuously, and source material is not copied without rights.

Inspect unsafe/FFI/JNI/SWIFT surfaces closely: pointer/length/alignment/UTF-8/NUL validation; invalid/closed/poisoned handles; panic containment on every ABI entry; thread/reentrancy/cancellation semantics; allocator ownership and only `bxg_free_string` for Rust-owned returned strings; callback context transfer and exactly-once close when create fails/client closes; no use-after-free under concurrent calls/close; bounded input/output and callback payloads; fail-closed handling on absent/failed host adapters; anonymous profile persistence and lifecycle rules; update-manifest schema/platform/ABI/length/SHA-256 validation; cbindgen/header symbol consistency; iOS 15 target and both Android ABI packaging.

Specific build-log observations requiring independent classification rather than assumed defects:
- Android emitted a C warning in `bindings/android/beixiaoguo-core/src/main/cpp/jni_bridge.c` around line 153: incompatible pointer types passing `void **` to `AttachCurrentThread`'s `JNIEnv **` parameter under the selected Android JNI headers. Determine whether this is harmless API signature portability or a correctness/ABI issue.
- iOS Swift typecheck emitted a warning in `bindings/ios/Sources/BeixiaoguoCore/Client.swift` around line 288: result of `unwrapEnvelope` is unused. Inspect the actual call and failure/close/lifecycle semantics.
- Consider these warnings, all ownership and failure-path tests, all dependency/source/license claims, and all 35 file changes. Do not assume CI success means every KEEP is satisfied.

The governing references read on main:
- `docs/ROTATOR_AUTOMATION_POLICY.md`: blob `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`
- `AGENTS.md`: blob `6c92e2aff221f6f142d807a58de44d1833a7491f`
- `docs/ROADMAP.md`: blob `f253016efb6e9f028188d860b87def78e515cfff`
- `docs/PARITY_MATRIX.md`: blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`
- `docs/PARITY_ACCEPTANCE.md`: main blob `4c3d2010d8d6b95764999b5d32b0f8bd0b1960ea`; PR-branch blob `c8058b4da6fa63b71ec99590b94117b17d74fc2a`
- `docs/GO_API_INVENTORY.md`: main blob `58e26b15fdb83646de5e5ec8e93308cdef5e3dfc`

Retained gates/follow-up:
- `AUD-M6-007` is an accepted M8 follow-up, not fixed/closed by M7.
- `PM-FIXTURE-029` global fixture audit remains pending.
- `AUD-M0-002` source-rights, MIT-only redistribution, third-party provenance, dependency license/NOTICE and re-licensing gate is mandatory before public Release. M7 CI pass alone does not clear it.
- No Release, tag or merge is authorized.

Report findings as P0/P1/P2 with stable IDs, exact path/line, code or log evidence, impact, reproduction and concrete fix/acceptance criteria. Any P0/P1 finding must be returned as one remediation batch to the DEVELOPER on this same branch/PR. Do not modify production code/tests or self-approve. If no P0/P1 and all gates pass, hand over to independent REVIEWER; only REVIEWER may decide merge.

## Developer exit state

- Exact-head Rust Fast and Mobile Bindings CI: PASS.
- Candidate artifacts uploaded and associated with final head SHA.
- `candidate_audit_sha` and `candidate_reviewed_sha` remain null pending independent roles.
- Historical counters retained exactly: `root_attempt_count=143`, `strategy_switch_count=15`, `infra_failure_count=1`, `same_root_failure_streak=1`. The current successful CI does not increment failure counters.
- Role transition: DEVELOPER complete → AUDITOR. No branches deleted or force-updated; M6 historical ref does not block work.
- No background process or future session was started.
