# Independent M7 Audit — M7-FFI-MOBILE-001

- Audit date: 2026-12-08 (UTC)
- Decision: **AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER**
- Audited PR: #7 — feat(m7): add mobile FFI bindings and platform packaging
- PR state: OPEN_DRAFT
- Base SHA: 94bfada8ee78ce58521bb6b51f028b1546f7f006
- Implementation/code SHA: 19cfd8abc2a3b01d32d03ac7323a22fd8406770a
- Exact PR head reviewed: fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f
- Candidate branch: rotator/m7-ffi-mobile-bindings-20261207
- Diff: 41 changed paths (35 added, 6 modified, 0 deleted); docs/PARITY_MATRIX.md is unchanged.
- Prior audit: audits/M7-FFI-MOBILE-001-2026-12-08-audit-ff96244a.md, blob 98f91741f1d3f5269523fcea50d94da0cc8891e1, reviewed the older head ff96244aa0d524b72a76b80c8a6c3939b7b87c82.

## Decision summary

| Severity | Count | Disposition |
|---|---:|---|
| P0 | 0 | No critical finding identified in the exact candidate reviewed. |
| P1 | 1 | Blocking Android release integration defect; return to DEVELOPER. |
| P2 | 2 | Non-blocking close-deadline and concurrent lifecycle behavior gaps; include in the same remediation batch. |

The candidate is not accepted. The P1 finding prevents reliable use of the Android host callback API from applications that enable R8 minification, a standard release configuration. The exact-head CI passing does not cover that configuration.

## Live GitHub and exact-head CI evidence

Live refs were re-read during this audit:
- main: 94bfada8ee78ce58521bb6b51f028b1546f7f006
- rotator-state at audit start: 716939f90a820567a2c223ea60b36bf993a3ed32
- active M7 branch: fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f
- PR #7: OPEN_DRAFT; base main SHA and head SHA match the values above.
- The merged M6 branch ref remains historical; its deferred cleanup is not a gate and no extra active Milestone branch exists.

Both required workflows completed successfully on the exact PR head fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f:

| Workflow / job | Run / job ID | Result |
|---|---|---|
| Rust Fast CI | 47990588091 / 147221619509 | completed/success; panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all succeeded; workspace tests 250 passed / 0 failed |
| Mobile Bindings — Android | 47990588277 / 147221620735 | completed/success; generated-header verification, M7 tests and verify-m7, Release AAR build/inspection, KVM, emulator and Release-AAR instrumentation smoke succeeded |
| Mobile Bindings — iOS 15 | 47990588277 / 147221620267 | completed/success; generated-header verification, M7 tests and verify-m7, iOS 15 device/simulator XCFramework build/inspection and simulator ABI/client lifecycle smoke succeeded |

GitHub artifact metadata for run 47990588277 independently reports the same exact head SHA:
- Android AAR archive: artifact 16137590353, 2,026,022 bytes, archive digest sha256:e00de32362cef3bc211767dcdd4411e4b6979a7c964b2b2d98f29b4da675247e, expires 2026-12-22.
- iOS 15 XCFramework archive: artifact 16137281152, 35,085,388 bytes, archive digest sha256:003777cb1dd75391ec6896abc49f2674fa5a3acc532839b3d38706490949370b, expires 2026-12-22.

These are workflow archive digests, not claims about the digest of an extracted AAR or XCFramework. The local Rust toolchain is unavailable in this execution environment; no local Cargo result is claimed.

## Scope, KEEP and provenance review

The complete current PR diff and all 41 changed paths were reviewed against the authorized M7 scope. No deleted paths were found. The candidate does not modify docs/PARITY_MATRIX.md. The PM-MOBILE-026, PM-MOBILE-027 and PM-MOBILE-028 rows remain KEEP and the Android/iOS façades expose the listed constructor, lifecycle, catalog, detail, danmaku and playback methods. The method inventory in docs/GO_API_INVENTORY.md §5 remains the signature source of truth.

The M7 verifier checks the hand-authored-synthetic-only provenance policy and SHA-256 values for the ABI contract and version manifest, ABI limits, public method inventory, supported target tuples, example.invalid manifest URLs and both positive and negative asset-metadata cases. The candidate does not add production credentials, device identities, live cookies, private Go code/tests or DRM key material. Rust Fast and Mobile Bindings dependency/license checks passed. This review does not convert the existing source-rights restriction into permission to copy Go implementation or tests.

Retained gates remain open:
- PM-FIXTURE-029_GLOBAL_AUDIT
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED

No Release, tag, merge or DONE status is authorized.

## Previous findings re-evaluated

- **AUD-M7-013 — CLOSED on this candidate.** The host cancel/close callbacks are now delivered through an ordered lifecycle worker rather than being invoked synchronously on the C-ABI Close caller. The close notification is queued after admitted callbacks and earlier lifecycle notifications. The C-ABI Close path applies the remaining portion of one deadline to call drain, runtime drain and host notification completion. The regressions at crates/core-ffi/src/lib.rs:1516-1555 and :1580-1621 block cancel and close callbacks, assert bounded close_timeout, retain context while the callback remains blocked, then assert exactly-once release after callback completion. The worker/lifecycle implementation is in crates/core-ffi/src/host.rs:119-193 and :258-335.
- **AUD-M7-014 — CLOSED on this candidate.** The lifecycle transition admission uses try_lock and returns concurrency_limit rather than waiting on the same-client callback re-entry path (crates/core-ffi/src/lib.rs:256-265). The regression at crates/core-ffi/src/lib.rs:1657-1704 re-enters the same client through the production registration encoder during ReplaceDeviceProfile and verifies a bounded concurrency_limit result without deadlock.

The closures above are independent findings from this exact-source review; they do not remove the new P2 observation below about unrelated concurrent callers.

## Findings

### AUD-M7-015 — P1 — Android consumer rules do not preserve JNI-invoked host callback methods

**Affected paths and lines**
- bindings/android/beixiaoguo-core/consumer-rules.pro:1-2
- bindings/android/beixiaoguo-core/build.gradle.kts:19
- bindings/android/beixiaoguo-core/src/main/java/com/beixiaoguo/core/BeixiaoguoClient.kt:25-31
- bindings/android/beixiaoguo-core/src/main/cpp/jni_bridge.c:351-366
- .github/workflows/mobile-bindings-ci.yml:92-94, :181-184

**Evidence**
1. The Android library exports the BeixiaoguoHostCallbacks interface with five methods: exchange, sign, registrationEncode, cancelAll and close.
2. JNI obtains each of those methods by hard-coded name using GetMethodID on the concrete adapter class. If any lookup fails, create_host_context returns NULL and newClient with hostCallbacks cannot create its native callback host.
3. The published consumer-rules.pro currently keeps only NativeBridge and BeixiaoguoClient. It contains no keep rule for BeixiaoguoHostCallbacks or the methods implemented by app-owned callback adapters. The library correctly wires this file as consumerProguardFiles, but the exported rules do not cover the JNI upcalls.
4. R8 cannot infer calls from native code that use dynamic method-name lookup. Android's official guidance explicitly identifies JNI upcalls as requiring keep rules because R8 may remove or rename such methods: https://developer.android.com/topic/performance/app-optimization/keep-rules-overview and https://developer.android.com/topic/performance/app-optimization/library-optimization.
5. The current smoke command invokes :release-aar-smoke:connectedDebugAndroidTest. It consumes the Release AAR, but the consuming smoke application is a debug test application; it does not exercise an R8-minified release consumer. Therefore the current green run does not falsify this defect.

**Impact**
An Android application with minification enabled can have the callback interface contract or implementation methods renamed/removed even though the AAR builds and the unminified emulator smoke passes. JNI then cannot resolve the callback method names and client creation with host callbacks fails. The host callbacks are required for HTTP exchange, signing and registration-envelope encoding, so this blocks normal network-backed Android Core use in such release applications.

**Reproduction**
1. Create a consuming Android application with minification enabled for its release variant and depend on the produced AAR.
2. Pass a concrete BeixiaoguoHostCallbacks implementation to BeixiaoguoClient.newClient.
3. Build and install the minified release variant.
4. Observe that the JNI GetMethodID lookups for one or more callback methods fail, causing native host-context creation and client construction to fail.

**Required fix**
- Add narrowly scoped consumer R8/ProGuard rules preserving the BeixiaoguoHostCallbacks interface and the exact JVM names/descriptors of all five methods.
- Ensure the public override methods on consumer-provided implementations remain callable under R8 and their names match the interface contract used by JNI. Do not rely on a consumer app manually adding private rules.
- Add an R8-minified release-consuming sample/test application that uses a real implementation of the callback interface and exercises exchange, sign, registrationEncode, cancelAll and close through the packaged Release AAR.
- Keep the existing unminified Release-AAR instrumentation smoke; it is complementary, not a substitute.

**Acceptance**
The minified release consumer must build, install and run on the Android emulator; newClient(hostCallbacks) must succeed and each callback must be reached using the exact JNI method names. Inspect the final merged consumer rules or mapping/report evidence to verify those names are preserved. Re-run Android packaging and exact-head Mobile Bindings CI.

### AUD-M7-016 — P2 — Android and Swift wrapper Close restart the grace budget

**Affected paths and lines**
- bindings/android/beixiaoguo-core/src/main/java/com/beixiaoguo/core/BeixiaoguoClient.kt:209-235
- bindings/ios/Sources/BeixiaoguoCore/Client.swift:365-394
- bindings/README.md:36-39

**Evidence**
The documented contract says Close uses one shared grace deadline for admitted C-ABI calls, runtime operations and host lifecycle notifications. The Swift wrapper waits until a deadline derived from graceMillis for active calls, then calls bridge.close with the original full graceMillis. The Kotlin wrapper similarly waits up to five seconds for active calls and then invokes native close with another 5,000 ms. The Core-level close_client correctly computes a single internal deadline, but the platform wrapper starts a second full budget after its own drain wait.

**Impact**
A caller that supplies a five-second grace expectation can wait approximately ten seconds across wrapper drain and native drain/host lifecycle completion. This contradicts the documented one-budget behavior and makes shutdown latency/platform parity less predictable.

**Required fix**
Use one monotonic deadline for the entire platform Close operation. After wrapper-level active calls drain (or the deadline expires), pass only the remaining time to the native close call. Preserve cancellation-first ordering and return a stable timeout result if no budget remains.

**Acceptance**
Add deterministic Kotlin and Swift bridge tests that block an admitted operation, invoke close with a short grace, and assert total elapsed time is bounded by one grace interval plus a small scheduling tolerance. Also verify the native bridge receives only the remaining budget, not the original full value.

### AUD-M7-017 — P2 — Nonblocking lifecycle admission also rejects unrelated concurrent operations

**Affected paths and lines**
- crates/core-ffi/src/lib.rs:256-265
- crates/core-ffi/src/client_ops.rs:241-265
- crates/core-ffi/src/client_ops.rs:1096-1110
- bindings/README.md:46-51

**Evidence**
try_lifecycle_lock uses Mutex::try_lock and maps every WouldBlock result to concurrency_limit. ensure_active_profile acquires this lock when a profile needs registration/activation or a refresh (client_ops.rs:241-265), and replace_profile_candidate also acquires it (client_ops.rs:1096-1110). The lock is not restricted to the callback thread or recursive entry. Therefore two independent caller threads that concurrently reach a cold-start/unregistered profile or due revalidation can race: one starts the transition while the other immediately receives concurrency_limit, even though the second call is not a callback re-entry. The README documents same-client callback re-entry rejection, not rejection of ordinary concurrent requests that happen to overlap the same transition.

**Impact**
A mobile app that launches independent catalog/detail/playback requests concurrently on a new client can see nondeterministic request failures during first registration, activation or revalidation. Callers may incorrectly treat a transient local lifecycle lock collision as a failed network request and need to retry.

**Required fix**
Distinguish recursive same-client callback re-entry from ordinary concurrent lifecycle demand. Preserve the bounded rejection for recursive callback re-entry, while serializing or single-flighting independent transitions so waiting callers reuse the completed profile activation/revalidation result. If the intended API contract is instead to reject all concurrent lifecycle-dependent calls, document that broader contract and add explicit compatibility evidence; the current README wording and façade behavior are insufficiently explicit.

**Acceptance**
Add a deterministic regression with two independent threads invoking lifecycle-dependent operations against one cold-start profile. The ordinary caller must not fail solely because another independent caller is registering/activating. Retain the existing registration-callback same-client re-entry test and verify that nested re-entry still returns concurrency_limit without deadlock. Add equivalent wrapper-level documentation/tests where appropriate.

## Overall disposition

P0=0, P1=1, P2=2. Return to DEVELOPER for one combined remediation batch on the existing M7 branch and PR #7. Do not create another branch or PR. After the batch, the new exact PR head must pass the required Rust Fast and Mobile Bindings workflows, including the minified Android release-consumer test and exact-head artifacts, before a fresh independent AUDITOR re-review. No self-approval, merge, tag, Release or DONE status is authorized.
