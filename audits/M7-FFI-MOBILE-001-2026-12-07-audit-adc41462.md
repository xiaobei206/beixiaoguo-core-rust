# M7-FFI-MOBILE-001 — Independent audit

Date: 2026-12-07  
Role: AUDITOR  
Decision: **REMEDIATION_REQUIRED — return one consolidated batch to DEVELOPER**  
Audited candidate: adc414620eb0ec9779c0786ef75e8fe32aef6e84

## Candidate identity and exact-head CI

- Repository: xiaobei206/beixiaoguo-core-rust
- Main/base SHA: 94bfada8ee78ce58521bb6b51f028b1546f7f006
- Active branch: rotator/m7-ffi-mobile-bindings-20261207
- PR #7: OPEN DRAFT, base main, head adc414620eb0ec9779c0786ef75e8fe32aef6e84; 35 changed files (+5,068 / -21).
- All 35 changed paths are within the authorized M7 paths and shared allowlist. No path-scope violation was found.
- The retained M6 branch ref is historical/merged; deferred deletion is not a gate.

Exact-head evidence re-fetched from GitHub:
- Rust Fast CI run 47945779644, job 147070756170: completed/success. Panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory steps passed. cargo-deny advisories, bans, licenses and sources all reported ok.
- Mobile Bindings CI run 47945779698: completed/success on the same SHA.
  - iOS job 147070930744: completed/success; generated-header check, core-ffi tests, parity-cli verify-m7, iOS 15 device+simulator XCFramework build/inspection, Swift typecheck and artifact upload succeeded. Artifact 16116922321 (34,627,719 bytes).
  - Android job 147070931099: completed/success; generated-header check, core-ffi tests, verify-m7, arm64-v8a+x86_64 native build, AAR assembly/archive inspection and artifact upload succeeded. Artifact 16116372387 (1,952,787 bytes).
- The verifier reports ABI contract, fixture provenance hashes, mobile API inventory and synthetic update-manifest validation passed. Superseded cancelled runs on older SHAs were not counted.

The CI validates compilation, tests, packaging and archive contents. It does not establish that the produced mobile packages load and execute through JNI/C ABI on Android or link and execute through the built XCFramework in an iOS simulator. It also does not establish physical-device use, live-upstream parity, production signing/registration or real playback.

## Audit summary

- P0: 0
- P1: 4
- P2: 4
- No production code or tests were changed by the Auditor.
- Merge, Reviewer handoff and Release are not authorized while P1 findings remain.

The candidate has meaningful coverage: the 30 inventory §5 mobile operations appear on both Kotlin and Swift façades; typed catalog/device/danmaku routes use Rust protocol code; SeriesBatch begins a Runtime operation and uses a bounded plan; playback DTO serialization excludes key material and relevant tests assert per-stream separation/redaction; FFI entry points use pointer/length validation and panic containment; M7 fixtures are declared hand-authored synthetic with per-file SHA-256 provenance. Those strengths do not resolve the findings below.

## P1 findings — blocking

### AUD-M7-001 — Wrapper locks prevent Cancel/Close from entering during a blocked operation

Severity: P1  
Paths:
- bindings/android/beixiaoguo-core/src/main/java/com/beixiaoguo/core/BeixiaoguoClient.kt:69-74,125-135
- bindings/ios/Sources/BeixiaoguoCore/Client.swift:204-224,280-289

Evidence: Kotlin call() holds synchronized(lock) across the entire synchronous nativeCall. cancel() routes through the same call("Cancel"), and close() enters the same synchronized block before nativeClose. Swift call() likewise holds one NSLock throughout bxg_client_call_json; cancel() uses call("Cancel") and close() acquires that same lock.

Impact: When an operation is blocked in a host callback/network request, the same SDK instance cannot invoke Cancel or Close until the operation returns. Cancel therefore cannot signal the operation it is meant to stop, and Close cannot initiate shutdown while it remains blocked. This violates PM-CLIENT-002 and PM-MOBILE-026 lifecycle semantics.

Reproduction: Use a deterministic host exchange callback that blocks on a latch/semaphore. Start searchCatalog on thread A; call cancel() on thread B on the same client. Observe that B blocks on the wrapper lock and the Rust Cancel dispatch / host cancel_all callback is not reached. Repeat with close().

Required fix:
1. Separate handle-state synchronization from the lifetime of an ordinary blocking native call. Do not hold the lock that gates Cancel/Close while waiting for network I/O.
2. Allow Cancel to reach Rust and host cancellation while regular operations are in flight.
3. Make Close atomically reject new calls, signal cancellation, drain in-flight operations, then release the handle/context.
4. Add deterministic Kotlin and Swift blocked-operation + concurrent Cancel/Close tests, asserting cancellation and resource release.

### AUD-M7-002 — Host callback context may be released while a callback is still using it

Severity: P1  
Paths:
- crates/core-ffi/src/host.rs:96-142,169-181,445-452
- crates/core-runtime/src/lib.rs:1745-1750 (existing runtime close ordering)
- bindings/android/beixiaoguo-core/src/main/cpp/jni_bridge.c:284-295,317-342
- bindings/ios/Sources/BeixiaoguoCore/Client.swift:38-40,100-108
- bindings/README.md:27-34

Evidence: CallbackHost.call checks the closed flag once, then invokes the host callback with the raw context pointer. There is no in-flight callback lease/count or drain. CallbackHost.close marks closed and immediately invokes the external close callback. CoreRuntime.close first calls runtime.close(Duration::ZERO), then transport.close(), and only afterwards waits with runtime.close(grace). The transport close path calls CallbackHost.close. Android host_close reaches host_void_call(..., release_context=1), which deletes the global ref and frees HostContext. An exchange/sign callback may still be executing and later use host->vm/context after Java returns. Swift resolves the context with Unmanaged.takeUnretainedValue while the close callback releases the retained value. The README promises the host context is released only after the client drains, which the current ordering does not guarantee.

Impact: Concurrent close can race a callback using a context that is being freed/released. This is a native lifetime/use-after-free class defect.

Reproduction: Block a host exchange/sign callback after entry, then invoke C ABI close on another thread. Observe whether the platform close callback releases/frees the context before the blocked callback exits. Repeat for Android JNI and Swift callback contexts with stress/sanitizer instrumentation.

Required fix:
1. Implement atomic callback admission/closing state and an in-flight callback lease/count. Reject new entries once closing begins.
2. Signal cancel_all first; wait for every entered callback to return before invoking platform close or freeing JNI/Swift context.
3. Do not hold internal state locks while invoking user callbacks; preserve reentrancy.
4. Reconcile CoreRuntime.close transport shutdown ordering with callback drain: transport shutdown may unblock I/O, but must not release callback context while a callback still uses it.
5. Add deterministic concurrent callback/close tests and native lifetime stress tests. Verify exactly-once close.

### AUD-M7-003 — ResolvePlayback bypasses the shared Runtime lease, cancellation and concurrency cap

Severity: P1  
Paths:
- crates/core-ffi/src/client_ops.rs:913-999, especially 959-971 and 978-999
- crates/core-ffi/src/lib.rs:143-149,151-162
- Contrast: crates/core-ffi/src/client_ops.rs:1207-1224 (SeriesBatch registers an operation)

Evidence: resolve_playback creates a separate CallbackRoundTripper, configures its own concurrency of four, creates PlaybackRequestBudget::new(24) per call, and creates a fresh PlaybackCancellationToken::new(). It passes that local token to PlaybackResolver but does not register it with the client's Runtime operation registry and does not call self.runtime.begin_operation(). Client Cancel cancels host callbacks (which may be absent at the C ABI boundary) and Runtime-registered operations; it has no reference to this local playback token. Swift provides a no-op default cancelAll closure. Simultaneous raw C ABI ResolvePlayback calls can each create an independent transport/budget outside the per-client Runtime operation cap. Runtime close also has no operation lease for this playback work to drain.

Impact: Playback escapes the per-client concurrency/resource and operation-lifetime controls. Cancel/Close cannot reliably cancel or drain it; this compounds the callback-context lifetime risk in AUD-M7-002.

Reproduction: Invoke ResolvePlayback concurrently through the raw C ABI above the configured Runtime operation limit, using a blocking synthetic host adapter. Observe each call proceeding with independent local budgets. Then invoke Cancel/Close and show that the resolver token is not registered/signalled and no Runtime lease tracks the work.

Required fix:
1. Register ResolvePlayback as a Runtime/CoreOperation lease and use the shared operation-scoped cancellation context/token.
2. Apply one per-client concurrency cap and a non-resettable request budget across the entire playback/fallback operation.
3. Ensure Cancel cancels playback and Close rejects new work, cancels playback, and waits for operation/callback drain.
4. Add concurrent budget, Cancel and Close integration tests with a blocking fake transport/host callback.

### AUD-M7-004 — Required Android/iOS runtime smoke evidence is missing

Severity: P1 acceptance blocker  
Paths:
- .github/workflows/mobile-bindings-ci.yml:65-78,87-102
- bindings/android/build-aar.sh:29-37
- bindings/ios/build-xcframework.sh:19-30
- Requirement: current M7 authorization/exit text in docs/ROTATOR_STATE.md and the M7 acceptance row in docs/ROADMAP.md require platform build and smoke evidence.

Evidence: Android CI assembles the AAR and inspects its entries using jar tf; it does not install/load the package in an emulator or invoke the native ABI. iOS CI builds/lints the XCFramework and runs swiftc typecheck using the header include path; it does not link and execute a simulator test using the produced XCFramework. cargo test executes Rust tests on the runner, not through JNI or the iOS ABI.

Impact: The current CI proves cross-compilation/package structure and Swift source typechecking, but not that the delivered Kotlin/JNI and Swift/C ABI integrations load, call, return and close on target runtimes. The explicit M7 exit gate remains unmet.

Required fix:
1. Add Android emulator smoke that loads the produced AAR/JNI and invokes ABI version, client create, ProfileJSON and close through the packaged library using a local/synthetic no-network flow.
2. Add iOS simulator smoke that links the exact produced XCFramework and invokes ABI version, create, ProfileJSON and close.
3. Bind both tests and artifacts to the exact PR head in Mobile Bindings CI. Do not claim physical-device/live-upstream use unless actually performed.

## P2 findings

### AUD-M7-005 — Android JNI AttachCurrentThread pointer-type warning

Severity: P2  
Path: bindings/android/beixiaoguo-core/src/main/cpp/jni_bridge.c:152-154

Exact Android job 147070931099 emitted this warning for arm64-v8a and x86_64: passing void ** to AttachCurrentThread's JNIEnv ** parameter at line 153. The build succeeded, but the selected NDK header declares a different type from GetEnv.

Required fix: Use the correct type for the selected JNI headers rather than a mismatched cast. Rebuild both ABIs and confirm the warning is gone.

### AUD-M7-006 — Swift Close leaves an unused-result warning

Severity: P2  
Path: bindings/ios/Sources/BeixiaoguoCore/Client.swift:282-289

Exact iOS job 147070930744 emitted a warning at line 288: result of unwrapEnvelope is unused. The thrown error still propagates, so no failure is demonstrated; make the intentional discard explicit.

Required fix: Assign the returned String to _ (or otherwise explicitly consume it) while preserving error propagation. Rerun Swift typecheck.

### AUD-M7-007 — Header verifier checks selected symbols, not the complete generated ABI header

Severity: P2  
Path: bindings/scripts/verify-headers.sh:9-28

Evidence: The script generates a temporary cbindgen header and greps selected function names, callback type/name and selected declarations. It does not compare the complete generated header to bindings/include/beixiaoguo_core.h or assert the complete callback struct field order/types/layout. A declaration not covered by the selected grep expressions could drift and still pass.

Required fix: Make header consistency deterministic (e.g. normalize only approved generated metadata and diff the full generated header against the checked-in header). Add ABI layout/symbol checks for callback ABI version, struct size/field ordering and exported declarations. Demonstrate that a deliberately changed declaration fails verification.

### AUD-M7-008 — Update manifest accepts malformed HTTPS URL strings

Severity: P2  
Path: crates/core-ffi/src/lib.rs:573-596

Evidence: URL validation is only asset.url.starts_with("https://"), plus checks for @ and control characters. A URL value of "https://" satisfies this check; the validator does not parse a URL or require a valid host/path. The current validator can therefore accept an unusable HTTPS asset URL.

Required fix: Parse URLs using a standards-compliant URL parser; require scheme https, a non-empty valid host and the intended URI form; reject credentials and malformed authority. Add negative cases such as "https://", "https:///asset" and invalid authority to unit tests/verifier fixtures. Preserve platform, architecture, digest and size checks.

## KEEP and provenance disposition

- PM-MOBILE-026/027/028: all 30 inventory §5 operation names are present in both platform façades and map to typed dispatch; no missing listed operation found. Lifecycle/cancellation remains unaccepted due AUD-M7-001/002/003.
- PM-CLIENT-001/002: constructor/validation and basic close paths exist; concurrent Cancel/Close guarantees remain blocked.
- PM-CATALOG-017: SeriesBatch starts a Runtime operation and uses a bounded plan; preserve order/de-duplication/fallback/budget tests.
- PM-DEVICE-004/005: registration/activation/heartbeat/replacement flows use profile validation and generation compare/commit; preserve failed-replacement semantics.
- PM-PLAYBACK-023/024/030: resolver and DTO serialization paths are used; ordinary JSON excludes key material and tests cover per-stream association/redaction. Playback operation lifecycle is AUD-M7-003.
- PM-DANMAKU-022: typed option resolution/parser path is present; keep cursor/time-window semantics.
- M7 fixture files are self-described hand-authored synthetic, use .invalid URLs/placeholders and include per-file SHA-256 provenance. This is not closure of PM-FIXTURE-029's global audit.
- Dependency/license CI passed. AUD-M0-002 remains a separate mandatory source-rights/NOTICE/redistribution gate before public Release.
- AUD-M6-007 remains an accepted M8 follow-up; this audit does not mark it fixed.

## Required role transition

Return all four P1s and all four P2s as one remediation batch on the existing M7 branch and PR #7. Do not create a slice work item, branch or second PR. DEVELOPER must update the same branch, run full Rust validation and exact-head Rust Fast plus both platform jobs including the missing smoke tests, inspect all steps/logs/artifacts, then request a new independent audit of the new exact SHA.

P0=0, P1=4, P2=4. No merge or Release is authorized. Next role: DEVELOPER. Counters remain unchanged: root_attempt_count=143, strategy_switch_count=15, infra_failure_count=1, same_root_failure_streak=1. This code audit adds no CI or infrastructure failure count. No background process was started.
