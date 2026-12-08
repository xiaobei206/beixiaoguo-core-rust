# Independent M7 Audit — M7-FFI-MOBILE-001

- Decision: **AUDIT_PASS_TO_REVIEWER_WITH_P2_FOLLOW_UP**
- Exact reviewed PR head: `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`
- Implementation/code SHA: `e0e65c13b6bd820502573b92d02e2d597b617820`
- Base/main SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Branch / PR: `rotator/m7-ffi-mobile-bindings-20261207` / #7 (OPEN, DRAFT)
- Audit role: independent AUDITOR; no production code, tests, workflow, acceptance matrix, branch ref, PR state, or release metadata changed by this audit.
- Findings: **P0 = 0, P1 = 0, P2 = 1**.

## 1. Live facts and candidate boundary

At audit time, live `main` was `94bfada8ee78ce58521bb6b51f028b1546f7f006`; PR #7 was OPEN/DRAFT, base `main`, head `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`, and 43 changed paths (+8409 / -21; 37 added, 6 modified, none deleted). The only active milestone branch is `rotator/m7-ffi-mobile-bindings-20261207`. The retained `rotator/m6-runtime-rpc-20261207` ref belongs to merged PR #6 and is retired; branch cleanup is deferred and is not a gate. `docs/PARITY_MATRIX.md` is unchanged. All candidate paths are within the M7 scope and allowed workspace/Cargo/acceptance-ledger adjustments.

I re-read the live M7 policy, roadmap, agent rules, parity matrix and acceptance criteria; full PR diff and changed-path list; current state and developer-to-auditor handoff; key Rust FFI, callback lifecycle, typed operations and verifier paths; C ABI/header, JNI bridge and R8 consumer rules; Kotlin and Swift façades; both packaging scripts; CI workflow and job logs; fixtures/provenance; and the exact CI-bound platform artifacts. Local Cargo/Xcode/Gradle commands were not run on this node because the local toolchain is recorded as unavailable; all claimed build/test results below are from exact-head CI.

## 2. Previous audit findings

### AUD-M7-015 — P1 — CLOSED

The exact AAR contains consumer rules preserving `BeixiaoguoHostCallbacks` and the five JNI-upcalled methods (`exchange`, `sign`, `registrationEncode`, `cancelAll`, `close`), including app-owned implementations. The workflow builds a minified Release consumer that consumes the Release AAR produced by the same job, inspects merged keep rules/mapping, and installs a separate Debug instrumentation APK against that minified target. The exact-head log reports `OK (2 tests)` and `INSTRUMENTATION_CODE: -1`; the callback-path test verifies all five callback paths and callback counters. This closes the previous R8 gap rather than relying solely on the unminified AAR smoke.

### AUD-M7-016 — P2 — CLOSED

Kotlin and Swift calculate one monotonic Close deadline at operation entry and pass only the remaining budget to native close after wrapper-admitted calls drain. Their blocked-bridge regressions assert the remaining native budget and total duration; Rust lifecycle tests also verify that blocked host cancel/close callbacks do not extend the Core deadline or release callback context prematurely. The exact platform smoke jobs passed. The public docs accurately describe bounded Close and retained context when a callback outlives the grace budget.

### AUD-M7-017 — P2 — CLOSED

Independent cold-start lifecycle callers now serialize and reuse a completed transition; due-revalidation callers likewise share one transition. Exact-head Rust tests `independent_cold_start_lifecycle_calls_are_serialized_not_rejected` and `independent_due_revalidation_calls_share_the_completed_transition` passed. The same-client callback re-entry regression remains and still expects bounded `concurrency_limit`, avoiding deadlock. README behavior is consistent with that distinction.

## 3. Technical review summary

- **FFI and memory boundary:** the unsafe allowance is isolated to `core-ffi/src/ffi.rs`; input pointers, lengths, UTF-8, output ownership and size bounds are checked; panic containment returns an owned error envelope; the allocation/free contract is exercised by tests. Callback table ABI version/size and required functions are checked. The callback context remains owned until the exactly-once close callback completes, including after Close timeout.
- **Cancellation, concurrency and resource use:** client-call admission is stopped before close drain; active operations and prefetch are cancelled; one deadline is shared through call drain, runtime close and host lifecycle drain. Ordered callback notifications and context-lifetime tests pass. Request/response, callback, header, timeout, manifest and asset size bounds are explicit. The host adapter is documented as trusted app-owned low-level transport/signing/registration code, not as a producer of synthetic final operation success.
- **Android JNI/R8:** UTF-16 is converted using bounded strict UTF-8 handling; embedded NUL/unpaired surrogates are rejected; native callback names/descriptors are retained; callback exceptions are converted to callback failures. The artifact contains both `arm64-v8a` and `x86_64` `libcore_ffi.so` / `libbxg_jni.so` pairs. Inspection of both JNI libraries shows a package-name `DT_NEEDED` for `libcore_ffi.so`, not an absolute build-tree path.
- **iOS:** the XCFramework metadata contains iOS device arm64 plus simulator arm64/x86_64; the shipped header/modulemap and static archives are present. Device/simulator builds and the iOS 15 simulator ABI/ProfileJSON/Cancel/close-drain smoke passed.
- **Update manifest:** validation covers schema, canonical version syntax, current ABI/range, supported platform/architecture pairs, HTTPS authority/components, unique targets, lowercase SHA-256 syntax and bounded nonzero sizes. Asset verification compares host-observed digest/length/target/version/ABI against the manifest. Documentation correctly says the host must hash/count the exact downloaded bytes and authenticate the manifest through a trusted channel; Core does not claim to download or hash bytes itself.
- **Fixtures, provenance and licensing:** checked-in M7 fixtures are hand-authored synthetic data with `.invalid` URLs/placeholders and recorded SHA-256 provenance. The exact `verify-m7` command passed. No parity matrix/KEEP was removed or weakened and no Go implementation/test fixture source is copied in the changed candidate. Rust Fast reports cargo-deny advisories, bans, licenses and sources all `ok`.
- **Remaining evidence boundaries:** CI proves automated builds and synthetic emulator/simulator paths only. It does not prove physical-device operation, live-upstream parity, production signing/credentials, DRM behavior, trusted publisher authentication or production performance/RSS. The global fixture audit and source-rights/public-release gate remain open, as does the designated M8 follow-up `AUD-M6-007`.

## 4. Exact-head CI evidence

| Workflow / job | Run and job | Exact head | Result |
|---|---|---|---|
| Rust Fast CI | Run [48017469454](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48017469454), job `147309937985` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | Completed/success. Release panic/unsafe policy, Format, Clippy, workspace Build/Test, and dependency license/advisory steps succeeded; workspace tests total 253 passed / 0 failed. |
| Mobile Bindings — Android | Run [48017469462](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48017469462), job `147309937952` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | Completed/success. Header verification, M7 tests, `verify-m7`, AAR build/ELF inspection and emulator smoke passed. The minified Release consumer instrumentation executed two tests successfully. |
| Mobile Bindings — iOS 15 | Run [48017469462](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48017469462), job `147309937421` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | Completed/success. Header verification, M7 tests, `verify-m7`, device/simulator XCFramework build/inspection and simulator lifecycle smoke passed. |

### Downloaded artifact verification

Both workflow artifact archive downloads were inspected. Their downloaded ZIP SHA-256 values independently matched the GitHub artifact metadata:

- Android artifact `16148112893`, `2,030,917` bytes, `sha256:3d7e052ad6252b82033a95047da8e8c8e980fafce4cae3ea9bb797ec3bb21c1d`, expires `2026-12-22T08:19:31Z`. The archive contains `beixiaoguo-core-release.aar`; its manifest payload includes classes, consumer rules, arm64-v8a and x86_64 core/JNI shared libraries. The JNI dynamic dependencies are package-name based.
- iOS artifact `16148607889`, `35,128,326` bytes, `sha256:345bfeefa9525b3d69982e2aaf51457492150172def1e858639139b3324e801a`, expires `2026-12-22T08:20:43Z`. The archive contains `Info.plist`, public C headers/modulemaps, the iOS-arm64 static archive and the universal arm64/x86_64 simulator static archive.

These are workflow ZIP digests, not extracted AAR/XCFramework file digests. Both artifact metadata records bind to Mobile Bindings run `48017469462`, branch `rotator/m7-ffi-mobile-bindings-20261207`, and exact head `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`.

## 5. Finding

### AUD-M7-018 — P2 — Android API 23 minimum is declared but the native Core is built for API 24 and API 23 load is unverified

**Affected paths**
- `bindings/android/beixiaoguo-core/build.gradle.kts:11` — `minSdk = 23`.
- `bindings/android/build-aar.sh:13,18-19` — both Rust target linkers are explicitly `aarch64-linux-android24-clang` / `x86_64-linux-android24-clang`.
- `.github/workflows/mobile-bindings-ci.yml` — emulator system image is Android 35; no API 23 load/smoke job is configured.

**Evidence and impact**
The checked-in build script configures the Rust target linkers as `aarch64-linux-android24-clang` and `x86_64-linux-android24-clang`, while the consumer manifest declares minimum SDK 23 and the only Android emulator smoke runs on API 35. Inspection of the downloaded AAR confirms both `libcore_ffi.so` objects are present; their `.note.android.ident` records identify NDK r27c / revision 27.2.12479018, but do not independently encode the Android API floor. The API-24 build floor is therefore evidenced by the checked-in linker targets, not claimed as an ELF-note field. Android NDK documentation describes the NDK platform API level as the minimum supported API level for an app ([NDK Platform APIs](https://android.googlesource.com/platform/ndk/+/584251e58dda9ea20c45d1310b5a30496f6c78f0/docs/PlatformApis.md)). A binary linked against API 24 can acquire strong imports unavailable on API 23 as implementation/dependency details change. I did not establish a current API-24-only strong import or a reproduced API-23 crash; this is therefore a **P2 compatibility-validation gap**, not a claimed present crash or P1 blocker.

**Reproduction**
Install/load the exact AAR on an API 23 emulator for both supported ABIs, then run ABI query, client create/ProfileJSON/Close and an injected-host callback path. The current workflow cannot answer that question because its emulator is API 35.

**Required disposition / acceptance**
Owner: **DEVELOPER**. Deadline: **before any public distribution/release of an AAR that continues to claim minSdk 23** (the source-rights and release gates remain independently mandatory). Either (a) align the Rust target linkers to API 23 and add a bounded API 23 emulator load/smoke path for arm64-v8a and x86_64, or (b) raise/document the Android minimum as API 24 and validate the resulting package contract. Preserve existing R8, ABI, lifecycle and exact-head tests. The independent REVIEWER must explicitly accept this P2 with owner, deadline and verification condition if it is deferred; do not silently treat it as closed.

## 6. Decision and retained gates

There are no P0/P1 findings remaining on exact head `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`; the required exact-head CI and packaging gates passed and the candidate diff is scope-compliant. The M7 **technical candidate is ready for independent REVIEWER**, conditional on an explicit disposition of `AUD-M7-018`. This audit does not authorize merge, tag, Release or DONE.

Retain as open:
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED`

No branch cleanup is required to unlock the next role; the merged M6 ref remains retired and cleanup deferred. Counters remain unchanged: `root_attempt_count=196`, `strategy_switch_count=30`, `infra_failure_count=1`, `last_deep_replan_at_root_attempt_count=181`, `same_root_failure_streak=0`.
