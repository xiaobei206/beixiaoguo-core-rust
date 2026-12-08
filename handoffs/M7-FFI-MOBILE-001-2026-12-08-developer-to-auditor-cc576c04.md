# M7 Developer → Independent Auditor Handoff — `cc576c045a9f420fc5bf1b2e16a1f30a821a1a11`

**Status:** READY_FOR_INDEPENDENT_AUDIT  
**Timestamp (UTC):** 2026-12-08T02:41:16.446Z  
**Next role:** independent AUDITOR  
**Work item:** `M7-FFI-MOBILE-001` — Rust core FFI and mobile bindings  
**Repository:** `xiaobei206/beixiaoguo-core-rust`

This is developer evidence and task routing only. It is **not** an audit result, an acceptance decision, a finding closure, merge authorization, or release authorization. The Auditor must independently re-fetch live refs, diff, source, CI jobs/logs and artifacts rather than treating this report as proof.

## Exact refs

- Latest `main` / PR base: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Candidate branch: `rotator/m7-ffi-mobile-bindings-20261207`
- Candidate branch HEAD and PR #7 head: `cc576c045a9f420fc5bf1b2e16a1f30a821a1a11`
- PR #7 base SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- PR state: `open`; draft: `true`
- PR diff: 38 changed paths, +6478/-20. Re-fetch and review the complete exact-head diff.
- `docs/PARITY_MATRIX.md` is not changed in the candidate.

Current candidate commit `cc576c045a9f420fc5bf1b2e16a1f30a821a1a11` has parent `f231c8c7e59344914ea5078b756b92e4ac651c1a`, whose parent is `b71807ac23fb43ec53dbe1875745b1476d0d8570`. The intermediate `f231c8c` commit contained a malformed shell-script line generated in the initial patch and was immediately corrected in its child `cc576c0`. No success evidence from that superseded tree is claimed. The Auditor must review the complete current tree and relevant commit history, not only the last commit summary.

## Complete changed-path inventory (38)

1. `.github/workflows/mobile-bindings-ci.yml`
2. `Cargo.lock`
3. `Cargo.toml`
4. `bindings/Package.swift`
5. `bindings/README.md`
6. `bindings/android/beixiaoguo-core/build.gradle.kts`
7. `bindings/android/beixiaoguo-core/consumer-rules.pro`
8. `bindings/android/beixiaoguo-core/src/androidTest/java/com/beixiaoguo/core/BeixiaoguoClientSmokeTest.kt`
9. `bindings/android/beixiaoguo-core/src/main/AndroidManifest.xml`
10. `bindings/android/beixiaoguo-core/src/main/cpp/CMakeLists.txt`
11. `bindings/android/beixiaoguo-core/src/main/cpp/jni_bridge.c`
12. `bindings/android/beixiaoguo-core/src/main/java/com/beixiaoguo/core/BeixiaoguoClient.kt`
13. `bindings/android/beixiaoguo-core/src/main/java/com/beixiaoguo/core/NativeBridge.kt`
14. `bindings/android/build-aar.sh`
15. `bindings/android/build.gradle.kts`
16. `bindings/android/gradle.properties`
17. `bindings/android/settings.gradle.kts`
18. `bindings/cbindgen.toml`
19. `bindings/include/beixiaoguo_core.h`
20. `bindings/include/module.modulemap`
21. `bindings/ios/README.md`
22. `bindings/ios/SimulatorSmokeApp.swift`
23. `bindings/ios/Sources/BeixiaoguoCore/Client.swift`
24. `bindings/ios/build-xcframework.sh`
25. `bindings/ios/simulator-smoke.sh`
26. `bindings/scripts/verify-headers.sh`
27. `crates/core-ffi/Cargo.toml`
28. `crates/core-ffi/src/client_ops.rs`
29. `crates/core-ffi/src/ffi.rs`
30. `crates/core-ffi/src/host.rs`
31. `crates/core-ffi/src/lib.rs`
32. `crates/core-ffi/src/verify.rs`
33. `crates/parity-cli/Cargo.toml`
34. `crates/parity-cli/src/main.rs`
35. `docs/PARITY_ACCEPTANCE.md`
36. `fixtures/m7/abi_contract.json`
37. `fixtures/m7/fixture_provenance.json`
38. `fixtures/m7/version_manifest.json`

## Exact-head CI evidence

### Rust Fast CI

- Run [#47971337629](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47971337629); job `147158098999`, “Format, Clippy, Build, Test and License”.
- Run/job: completed / success; run `head_sha=cc576c045a9f420fc5bf1b2e16a1f30a821a1a11`.
- Release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory steps all succeeded.
- Workspace test binaries: **242 passed / 0 failed**.
- cargo-deny advisories, bans, licenses, and sources all `ok`.

### Mobile Bindings CI

- Run [#47971337684](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47971337684); run completed / success; `head_sha=cc576c045a9f420fc5bf1b2e16a1f30a821a1a11`.
- Android job `147158052899`: completed / success. Generated C header, M7 Rust tests and `parity-cli verify-m7`, AAR build/archive inspection, ELF dependency inspection for both ABIs, KVM access, Android emulator packaged-JNI instrumentation smoke and artifact upload all succeeded.
- Exact Android package logs contain:
  - `Android arm64-v8a JNI dynamic dependencies verified.`
  - `Android x86_64 JNI dynamic dependencies verified.`
  - `Android AAR verified: bindings/android/beixiaoguo-core/build/outputs/aar/beixiaoguo-core-release.aar`
- iOS job `147158052349`: completed / success. Generated C header, M7 Rust tests/verifier, iOS 15 device+simulator XCFramework build/inspection, simulator ABI/client lifecycle smoke and artifact upload all succeeded.
- All three exact-head checks completed / success: Rust Fast, Android AAR, iOS 15 XCFramework.

### Downloadable artifact metadata (both from Mobile Bindings run 47971337684)

| Artifact ID | Name | Size (bytes) | SHA-256 digest | Expiry (UTC) |
|---|---|---:|---|---|
| `16128022858` | `beixiaoguo-core-android-aar` | 1,970,547 | `sha256:01ca6d979cede6b1fe0f3f943c7ee43b8163c57b3335eed4075a2b781560563d` | 2026-12-22 02:37:29 |
| `16128334209` | `beixiaoguo-core-ios15-xcframework` | 34,736,100 | `sha256:f1d7f3157f894819cff15255fff58b7228ade5c640a84e4e27e6507b2b74b84e` | 2026-12-22 02:38:22 |

Both artifact objects were re-fetched. Each has `expired=false`, correct artifact ID/name/size/digest and `workflow_run.head_sha=cc576c045a9f420fc5bf1b2e16a1f30a821a1a11`. Do not substitute artifacts or checks from any earlier candidate. Rust Fast has no artifact requirement.

## Prior failure / RCA evidence

Superseded candidate `b71807ac23fb43ec53dbe1875745b1476d0d8570` failed its Android packaged-JNI instrumentation test because `libbxg_jni.so` had an absolute build-tree path in `DT_NEEDED` for `libcore_ffi.so`; the Android emulator did boot and tests ran, so this was an engineering packaging/linking failure, not infrastructure.

Current source sets CMake target property `IMPORTED_NO_SONAME TRUE` for the imported Rust cdylib. `bindings/android/build-aar.sh` now inspects the actual AAR-extracted `libbxg_jni.so` for `arm64-v8a` and `x86_64` using NDK `llvm-readelf`, requires the bare `libcore_ffi.so` dependency name, and rejects an absolute `DT_NEEDED` path. Exact-head logs show both dependency checks and the emulator test step succeeded.

Failure history is retained, not reset: `root_attempt_count=155`, `strategy_switch_count=20`, `infra_failure_count=1`. After the third distinct M7 candidate CI failure, the validation plan was revised to assert dynamic dependency names from the actual packaged ELF before emulator runtime smoke. No remaining failure is being classified as infrastructure.

## Required independent audit

Re-read live `main`, `rotator-state`, all relevant current work item/baseline/handoff and KEEP records, the complete PR diff and each file, exact-SHA jobs/steps/logs, package artifacts, fixture provenance, dependency/license/source-rights data and acceptance rules. In particular review:

- C ABI/struct layout, ownership/free pairing, pointer and length safety, error mapping, panic containment, concurrency, cancellation, resources, unsafe invariants and ABI versioning.
- JNI UTF-16/UTF-8 bounds, callback semantics, thread attachment and detachment, JNI references, close/cancel lifecycle, error handling and concurrent callbacks.
- Kotlin and Swift public API contracts, object ownership/lifecycle, cancellation, host-network/signing/registration adapters, errors and prevention of fabricated success.
- Header generation/validation, manifest and symbols, Android ABI packaging and `DT_NEEDED`/SONAME, iOS deployment target and device/simulator slices.
- Every KEEP, scope/path constraint, fixture provenance, source/license/NOTICE rights, cargo-deny and the complete code review evidence.
- All evidence boundaries: Android CI was emulator-based and iOS smoke was simulator-based; these do not prove live-upstream parity, physical-device compatibility, production credentials/signing, DRM, real playback or measured performance/RSS.

Report each P0/P1/P2 with a unique ID, severity, file/line, specific evidence, impact, reproduction and an objective fix standard. Do not modify production code/tests, self-approve, merge, tag or release. Any P0/P1 returns to DEVELOPER as one remediation batch on this same M7 branch. Only an independent audit pass may transfer to the independent REVIEWER for its own fresh exact-head check and merge decision.

## Gates that remain open

- `AUD-M6-007` remains an M8 follow-up; it is not fixed/closed by M7.
- `PM-FIXTURE-029` global fixture audit remains open.
- `AUD-M0-002` source-rights/NOTICE/license gate is mandatory before public Release.
- Independent Auditor and Reviewer decisions remain pending.
- PR #7 stays draft and open. This handoff authorizes no merge, tag or Release.
