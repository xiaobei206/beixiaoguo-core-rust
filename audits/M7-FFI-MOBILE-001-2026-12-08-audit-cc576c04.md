# M7-FFI-MOBILE-001 — Independent audit of exact candidate

Date: 2026-12-08 UTC  
Role: AUDITOR  
Decision: **REMEDIATION_REQUIRED — return one consolidated batch to DEVELOPER**  
Audited candidate: cc576c045a9f420fc5bf1b2e16a1f30a821a1a11

## 1. Exact candidate and CI evidence

- Repository: xiaobei206/beixiaoguo-core-rust
- Main/base SHA: 94bfada8ee78ce58521bb6b51f028b1546f7f006
- Active branch: rotator/m7-ffi-mobile-bindings-20261207
- PR #7: OPEN DRAFT, base main, head cc576c045a9f420fc5bf1b2e16a1f30a821a1a11.
- Exact PR diff inventory: 38 changed paths, +6,478 / -20. The changed paths are within the M7 allowlist: crates/core-ffi/**, bindings/**, crates/parity-cli/**, fixtures/m7/**, the authorized .github/workflows/mobile-bindings-ci.yml, Cargo.toml, Cargo.lock, and docs/PARITY_ACCEPTANCE.md. No docs/PARITY_MATRIX.md change or extra source/crate/workflow path was found.
- PR review submissions and inline review threads were re-fetched; there is no prior independent review on this candidate.

Exact-head Rust Fast CI:
- Run 47971337629, job 147158098999, completed/success, exact head_sha=cc576c045a9f420fc5bf1b2e16a1f30a821a1a11.
- Required panic/unsafe policy, Format, Clippy, Build, Test and dependency/license/advisory steps succeeded. Workspace test binaries reported 242 passed / 0 failed. cargo-deny advisories, bans, licenses and sources were all OK.

Exact-head Mobile Bindings CI:
- Run 47971337684, completed/success, exact head_sha=cc576c045a9f420fc5bf1b2e16a1f30a821a1a11.
- Android job 147158052899, completed/success. C-header validation and parity-cli verify-m7 passed; arm64-v8a/x86_64 JNI DT_NEEDED checks passed; emulator instrumentation passed. Artifact 16128022858, beixiaoguo-core-android-aar, 1,970,547 bytes, SHA-256 01ca6d979cede6b1fe0f3f943c7ee43b8163c57b3335eed4075a2b781560563d, not expired.
- iOS job 147158052349, completed/success. Header validation and verify-m7 passed; iOS device + simulator XCFramework built and the simulator ABI/client lifecycle smoke passed. Artifact 16128334209, beixiaoguo-core-ios15-xcframework, 34,736,100 bytes, SHA-256 f1d7f3157f894819cff15255fff58b7228ade5c640a84e4e27e6507b2b74b84e, not expired.
- Both artifacts report the exact candidate head in their workflow-run metadata. The CI logs did not reproduce the old JNI pointer-type or Swift unused-result compiler warnings; current Android/iOS build steps succeeded.
- Local Rust, NDK/Gradle and Xcode checks were not run here. CI is the source of the above build/test claims; no local result is claimed.

## 2. Prior audit remediation disposition

The four earlier P1s were materially remediated: Kotlin/Swift wrapper locks no longer serialize ordinary calls against Cancel; host callback admission/in-flight leases defer context release until callbacks drain; ResolvePlayback now holds a Runtime operation lease and registers its playback cancellation token; and Android/iOS runtime smoke jobs now exist. The current callback tests cover a blocked callback and deferred exactly-once host close.

The four earlier P2s were also materially addressed in this candidate: no corresponding JNI compiler warning or Swift unused-result warning appeared in the current exact-head logs; the header verifier now normalizes and compares the complete generated header and checks callback layout; and the URL parser rejects the previously accepted malformed forms such as https://, empty hosts, user-info, invalid ports and malformed percent escapes. Two residual acceptance gaps are recorded below, including the distinction between a Debug Android instrumentation variant and the exact uploaded Release AAR.

## 3. Findings

### AUD-M7-009 — RU-005 does not actually verify a payload hash or a supported platform/architecture pairing

Severity: **P1 — M7 acceptance blocker**  
Paths:
- crates/core-ffi/src/lib.rs:620-669 (validate_update_manifest)
- crates/core-ffi/src/lib.rs:648-669 (per-asset field validation)
- crates/core-ffi/src/lib.rs:1076-1131 (manifest unit tests)
- crates/core-ffi/src/verify.rs:110-132 (fixture verifier)
- Requirement: AGENTS.md:31 and docs/PARITY_MATRIX.md:65 (RU-005)

Evidence:
- Asset SHA validation only checks that the supplied sha256 field contains 64 lower-case hexadecimal characters. There is no input for the actual downloaded asset length/digest and no comparison between the declared SHA-256 and an observed SHA-256.
- The manifest validator accepts platform == android | ios, then accepts any non-empty architecture string of up to 64 bytes. It does not validate platform/architecture pairs. For example, ios/x86_64 or android/arm64-device satisfies the current per-field check if unique.
- The unit test using "xyz" proves only malformed-digest syntax is rejected; it does not test a well-formed digest that mismatches the bytes/digest of the selected asset. verify-m7 checks the pinned synthetic fixture's target set, but does not close the same gap for arbitrary manifests passed at runtime.
- The governing baseline says Core checks version, ABI, manifest, length, SHA-256 and platform; RU-005 specifically requires hash-mismatch and target-platform/ABI-mismatch/failure-safety cases. Dynamic library replacement and crash rollback remain the host's responsibility, but that does not remove the declared hash/target validation requirement.

Impact:
A manifest carrying a syntactically valid but incorrect digest can pass validation without any available Core operation to reject an asset whose computed digest differs. Unsupported platform/architecture combinations also pass the manifest validator. The advertised update-validation contract and its M7 acceptance evidence are therefore incomplete.

Reproduction:
1. Submit a manifest with a syntactically valid 64-character SHA-256 unrelated to the asset bytes; the current API has no actual asset digest/stream result to compare and therefore cannot reject the mismatch.
2. Submit a unique target such as {"platform":"ios","architecture":"x86_64", ...} or {"platform":"android","architecture":"arm64-device", ...}; both labels satisfy the current validator's independent string checks.
3. Run the existing tests/verifier: they cover digest syntax and the checked-in synthetic target set, not these runtime cases.

Required fix:
1. Add an explicit, bounded asset-verification contract that receives the host-computed SHA-256 and actual byte length (or uses a bounded/streaming hash path), compares them to the manifest's digest and size, and validates the actual target platform/architecture and current ABI/version before declaring the asset acceptable. Keep downloading, replacement and crash rollback host-owned.
2. Enforce the supported platform/architecture tuple set rather than accepting arbitrary non-empty architecture labels.
3. Add passing valid-asset and negative tests for digest mismatch, size mismatch, wrong platform/architecture pairing, unsupported target, incompatible ABI range and failure-safe rejection. Exercise them through the verifier/API, not only via a pinned fixture.
4. Update the contract/docs and re-run the exact candidate's Rust and mobile gates.

### AUD-M7-010 — Raw C ABI Close can return while a previously admitted non-Runtime call is still able to mutate/recreate client state

Severity: **P1 — PM-CLIENT-002 lifecycle blocker**  
Paths:
- crates/core-ffi/src/lib.rs:188-198 (Client::dispatch closed check)
- crates/core-ffi/src/lib.rs:422-456 (call_client/registry lookup)
- crates/core-ffi/src/lib.rs:458-485 (close_client)
- crates/core-ffi/src/client_ops.rs:77-96 (profile_snapshot)

Evidence:
- call_client obtains an Arc<Client> from the registry and then invokes dispatch; it does not acquire a client-wide call lease.
- dispatch checks closed once before routing an operation. Runtime leases only account for operations that have reached a Runtime operation; operations such as ProfileJSON are not registered in that Runtime operation count.
- close_client removes the handle, sets closed, cancels and drains Runtime operations, then sets profile=None and returns. profile_snapshot intentionally recreates a new anonymous profile when it observes None (used for ResetProfile), and has no closed-state check.
- The C ABI safety contract says Close consumes the handle, and the mobile API baseline states that Close waits/cleans resources and drops in-memory profile state. The Kotlin/Swift wrappers implement their own call counters, but this does not make the exported C ABI lifecycle safe for direct/concurrent C callers.

Impact:
A raw C caller may have an already-looked-up Arc<Client> whose dispatch has passed the initial closed == false check. Close can then drain Runtime operations, clear the profile and return; the earlier dispatch can resume in profile_snapshot, create a new anonymous profile, and finish after Close. This violates the promise that Close drains active calls and drops the in-memory profile. Similar unleased state mutations are not covered by Runtime's operation count.

Reproduction:
1. Use a test-only synchronization barrier to pause ProfileJSON after the initial dispatch closed check but before profile_snapshot obtains the profile mutex.
2. Call bxg_client_close on another thread and wait for its success response.
3. Resume the call. The already-admitted call can repopulate profile via profile_snapshot and return success after Close.
4. Assert this is impossible after remediation: no new client-call lease is admitted once Close begins, Close does not return until all pre-admitted calls are finished, and profile remains absent.

Required fix:
1. Introduce client-level call admission/drain synchronization shared by every non-Close bxg_client_call_json path, including operations that do not enter Runtime. Atomically reject new calls when closing begins.
2. Close should stop admission, signal cancellation, wait for all client-call leases plus Runtime operations/callback leases to drain, then clear profile and release host context. Do not hold state locks while invoking callbacks.
3. Add deterministic raw-C-ABI concurrent call/close tests for ProfileJSON and a profile/lifecycle-mutating operation. Preserve wrapper-level blocked-call Cancel/Close tests and Runtime bounds.

### AUD-M7-011 — Runtime panic containment exists but the required ABI panic-boundary regression test is absent

Severity: **P2 — M7 verification gap**  
Paths:
- crates/core-ffi/src/ffi.rs:45-55 (guarded catch-unwind boundary)
- crates/core-ffi/src/ffi.rs:185-249 (current FFI tests)
- Requirement: docs/ROADMAP.md:19

Evidence:
- guarded uses catch_unwind and returns a panic envelope, and release profile/policy checks passed.
- The two tests in ffi.rs check create/call/close/allocator behavior and invalid UTF-8 input. Neither deliberately panics inside an ABI guarded operation and verifies the panic envelope and allocator contract.
- A policy/configuration step that requires unwind is not equivalent to exercising the exported panic boundary.

Impact:
The M7 exit criterion explicitly includes panic-boundary tests. Current CI proves the policy/configuration and ordinary calls, but has no direct regression test proving a panic cannot unwind through a C ABI entry.

Required fix:
Add an isolated unit test that deliberately panics inside the guarded path (using a test-only closure/helper rather than weakening production code), verifies a non-null valid error envelope is returned, and frees it using bxg_free_string. Keep panic = "unwind" and the no-unwind-across-ABI rule; run the exact Rust Fast CI.

### AUD-M7-012 — Android emulator smoke does not execute the exact Release AAR artifact uploaded by CI

Severity: **P2 — packaging-evidence gap**  
Paths:
- .github/workflows/mobile-bindings-ci.yml:72-73 (Release AAR build)
- .github/workflows/mobile-bindings-ci.yml:92-99,181-190 (emulator smoke)
- .github/workflows/mobile-bindings-ci.yml:194-199 (uploaded Release AAR)
- bindings/android/beixiaoguo-core/build.gradle.kts:27-35,47-51

Evidence:
- CI builds and inspects beixiaoguo-core-release.aar and uploads that Release artifact.
- The emulator test step runs gradle ... :beixiaoguo-core:connectedDebugAndroidTest. The smoke tests load the JNI library through the module's Debug instrumentation variant; they do not install an app that consumes the exact beixiaoguo-core-release.aar produced and uploaded by the workflow.
- Thus the current workflow separately proves Release AAR archive/ELF structure and Debug-variant runtime behavior, but does not join those two claims to the exact Release package.

Impact:
A release-only packaging, variant or linkage regression could pass the current Debug runtime smoke plus Release archive inspection. The residual is narrower than the previous missing-smoke finding, but the exact uploaded Release artifact is not runtime-verified.

Required fix:
Run the smoke through a minimal Android sample app that consumes the exact built Release AAR (or an equivalent release-variant instrumentation target), installs it in the emulator, loads the JNI/Rust libraries and performs ABI version, client create, ProfileJSON and close. Bind the result to the same workflow/head and retain the existing AAR digest/artifact checks.

## 4. Scope, KEEPs and evidence boundaries

- All 30 mobile façade operation names remain represented by the Rust public inventory and both Kotlin/Swift wrappers. No docs/PARITY_MATRIX.md change was made.
- The candidate retains typed protocol composition, SeriesBatch aggregate budget handling, ResolvePlayback Runtime/cancellation integration, playback-key redaction, bounded pointer/length/UTF-8 handling, exactly-one Rust-string allocator contract, callback context drain, synthetic fixture provenance, full-header comparison/layout checks, strict HTTPS URL syntax checks and the platform build/smoke jobs.
- CI evidence is synthetic/offline and establishes build/package/smoke operations only. It does not establish live-upstream parity, real production signing/registration, physical-device use, real playback or production host-adapter behavior.
- PM-FIXTURE-029 remains the global source/test/fixture audit gate; the M7 subset checks do not close the global row.
- AUD-M0-002 remains a mandatory pre-public-Release source-rights/NOTICE/license gate.
- AUD-M6-007 remains an M8 follow-up and is not marked fixed by this audit.
- Retired M6 branch cleanup remains CLEANUP_DEFERRED; it is not a gate.

## 5. Decision and handoff

- P0: **0**
- P1: **2** — AUD-M7-009, AUD-M7-010
- P2: **2** — AUD-M7-011, AUD-M7-012
- Merge, Reviewer handoff and Release are **not authorized** while P1 findings remain.
- Next role: **DEVELOPER**. Resolve all four findings as one remediation batch on the existing M7 branch and PR #7. Do not create a slice work item, extra commit/branch/PR per finding, self-approve, merge, tag or Release.
- Preserve counters exactly: root_attempt_count=155, strategy_switch_count=20, infra_failure_count=1, same_root_failure_streak=1. These findings are code/acceptance gaps, not infrastructure failures; do not increment counters for this audit.
- No production code or tests were modified by the Auditor. No background process was started.
