# Independent M7 Audit — M7-FFI-MOBILE-001

- Audit date: 2026-12-08 (UTC)
- Decision: **AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER**
- Audited PR: #7 — `feat(m7): add mobile FFI bindings and platform packaging`
- Base: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Implementation/code SHA: `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`
- Exact PR head audited: `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`
- PR state at audit: OPEN_DRAFT; 41 changed paths; `docs/PARITY_MATRIX.md` unchanged.
- Independent audit scope: full PR diff and M7 acceptance evidence, ABI/FFI ownership, JNI/Swift bridges, host callbacks, lifecycle/cancellation, resource limits, error semantics, fixture provenance, dependency/license checks and exact-head CI.

## Decision summary

| Severity | Count | Decision |
|---|---:|---|
| P0 | 0 | No critical finding identified in the reviewed candidate. |
| P1 | 1 | Blocking lifecycle-liveness defect; return to DEVELOPER. |
| P2 | 1 | Re-entrant callback deadlock hazard; include in the same remediation batch. |

This candidate is materially improved over the stale prior audit target. AUD-M7-009 is resolved; the original C-ABI call-admission/drain gap in AUD-M7-010 is substantially resolved; AUD-M7-011 and AUD-M7-012 are resolved by the current tests and exact packaging smoke. However, the current Close path still calls arbitrary host lifecycle callbacks synchronously outside its effective grace bound. That is a P1 and prevents acceptance.

## Exact-head CI and artifact evidence independently refreshed

Both required pull-request workflows completed successfully on the exact audited PR head `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`:

- **Rust Fast CI** run [47977673575](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47977673575), job `147179006900`: completed/success. Workflow steps for policy, formatting, Clippy, workspace build, tests and `cargo-deny check advisories bans licenses sources` succeeded. The run log records 247 tests passed and 0 failed; the M7 verifier reports ABI contract, fixture provenance hashes, mobile inventory, supported targets and asset SHA-256/length/version/ABI comparisons passed.
- **Mobile Bindings CI** run [47977673561](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47977673561): completed/success.
  - Android job `147179121182`: Release AAR build, instrumentation against that exact Release AAR, one emulator test started/finished, and artifact upload succeeded.
  - iOS job `147179120653`: iOS 15 device/simulator XCFramework build, simulator ABI/ProfileJSON/Cancel/close-drain smoke, and artifact upload succeeded.
- Exact-head artifacts:
  - Android AAR: artifact `16131697389`, 1,978,727 bytes, SHA-256 `9c347e7f5214f2c6a1b47a5f380027a360b71df10fea4fd1c5cfcb8e879463b2`.
  - iOS 15 XCFramework: artifact `16132270078`, 34,810,942 bytes, SHA-256 `734dec98df3abcbc6b9e1a5936d3023ba2050cfb1a96f1dfe90d831f1bf0b2af`.

The artifacts and jobs above are bound to `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`, not merely to the earlier implementation SHA. No CI failure or infrastructure failure is recorded for these runs.

## Prior finding re-evaluation

- **AUD-M7-009 — RESOLVED.** `crates/core-ffi/src/lib.rs` restricts update targets to Android `arm64-v8a`, Android `x86_64`, and iOS `arm64-device`; manifest validation checks bounded HTTPS asset URLs, digest shape, size, duplicate targets and ABI compatibility; `verify_update_asset` compares host-observed digest, byte length, Core version and ABI to the manifest/current ABI. Positive and negative tests and the M7 verifier cover these checks.
- **AUD-M7-010 — ORIGINAL FINDING RESOLVED; RELATED LIVENESS GAP REMAINS.** The client call gate now admits ordinary calls, prevents new admission during close, and drains already-admitted C-ABI calls before clearing profile state. The raw-ABI tests exercise both `ProfileJSON` and `ResetProfile`. Finding AUD-M7-013 below is distinct: foreign lifecycle callbacks themselves are still invoked inline and can block the close caller without bound.
- **AUD-M7-011 — RESOLVED.** `guarded_abi_panic_returns_owned_error_envelope` exercises the actual panic guard, checks the error envelope and frees the returned allocation.
- **AUD-M7-012 — RESOLVED.** `bindings/android/release-aar-smoke` consumes the Release AAR built earlier in the same CI job; its instrumentation test ran on the emulator.

## Findings

### AUD-M7-013 — P1 — Close grace deadline does not bound synchronous host lifecycle callbacks

**Affected code**

- `crates/core-ffi/src/lib.rs:625-638`: Close computes its deadline, stops admission, then synchronously invokes `host.cancel_all()` before Core runtime cancellation and before checking the remaining grace.
- `crates/core-ffi/src/host.rs:221-229`: `CallbackHost::cancel_all` acquires a callback lease and directly invokes the foreign `cancel_all` function on the calling thread.
- `crates/core-runtime/src/lib.rs:1744-1749`: `CoreRuntime::close` calls `self.transport.close()` synchronously before its grace-bounded drain.
- `crates/core-ffi/src/host.rs:231-237` and `188-218`: host close synchronously invokes the foreign close callback when the callback lease count is zero, either from `host.close()` or from the final callback lease drop. `CallbackRoundTripper::close` calls `host.close()` inline (`host.rs:519-525`).

**Evidence and impact**

The advertised close grace is not a bound on wall-clock time spent in Close. A host-provided `cancel_all` callback can block before Core's runtime cancellation and before `wait_for_drain(remaining)` is reached. Even after the deadline has expired, Close cannot return until this callback returns. The same issue exists for the host `close` callback: the runtime's synchronous transport-close stage invokes it before the second grace-bounded wait. `grace_ms` is clamped, but the callback invocation itself is not deadline-aware or cancellable.

A conforming callback implementation may perform blocking platform work; the documented host contract requires thread-safety but does not require lifecycle notifications to be nonblocking. A blocked callback can therefore pin a C caller/JNI worker/Swift caller indefinitely, including when Close was given a very small grace period. It also delays Core's own cancellation when `cancel_all` blocks.

**Reproduction**

1. Create a client with a structurally valid `BxgHostCallbacks` table.
2. Implement `cancel_all` to signal entry and wait on a latch/channel.
3. Invoke `bxg_client_close(handle, 1)` from another thread without releasing the latch.
4. Observe that Close remains blocked inside the foreign callback rather than returning within its grace bound. Repeat with an idle client whose `close` callback blocks; `CallbackRoundTripper::close` also blocks inline.

**Required correction / acceptance criteria**

- Make Core cancellation independent of arbitrary foreign callback latency: signal/cancel Core-owned operation and prefetch tokens before dispatching host notification work.
- Ensure neither `cancel_all` nor `close` can hold the Close caller past the single shared grace deadline. Use a safely-owned asynchronous notification/teardown mechanism or an equivalently enforceable design; merely documenting that callbacks “should be quick” is insufficient unless the ABI contract and runtime enforcement make the bounded guarantee true.
- Preserve callback-context lifetime until every callback that was admitted or dispatched has actually returned; preserve exactly-once close notification and prevent use-after-free/double release.
- Add deterministic blocked-callback regressions for both `cancel_all` and `close`: Close must return within the bounded grace (with the documented timeout result when teardown has not drained), Core cancellation must not wait behind the blocked host notification, the context must remain alive while callback code is running, and close notification must ultimately occur exactly once after it is safe.

### AUD-M7-014 — P2 — Re-entrant host calls can deadlock device lifecycle operations

**Affected code**

- `crates/core-ffi/src/client_ops.rs:259-263`: `ensure_active_profile` acquires `lifecycle_lock` before performing registration/activation/heartbeat work.
- `client_ops.rs:266-322`: while that guard remains in scope, the path invokes `unsigned_request` for registration, activation and heartbeat; these operations enter the foreign host `exchange` callback (and the registration encoder callback).
- `bindings/README.md:27-34`: the callback contract requires thread safety and describes context ownership, but does not prohibit same-client re-entry.

**Evidence and impact**

If an adapter callback re-enters the same client and calls `EnsureActiveDevice` (or another path requiring the same lifecycle mutex), the nested call waits on `lifecycle_lock` while the outer call waits for that callback to return. This is a self-deadlock. It is a narrower edge case than AUD-M7-013 and is rated P2, but it should be addressed or explicitly rejected rather than silently hanging.

**Required correction / acceptance criteria**

Prefer not holding `lifecycle_lock` across foreign callback execution; use a two-phase lifecycle transition/single-flight state that releases the mutex around callbacks. Alternatively, if re-entry is intentionally unsupported, make that a precise public ABI contract and detect/reject same-client re-entry with a bounded, documented error rather than deadlocking. Add a deterministic callback re-entry test.

## Scope, KEEP and provenance review

- Re-fetched the full PR diff (296,184 characters) and current branch/PR metadata. The candidate has 41 changed paths; the changes are confined to the M7 FFI/mobile bindings, packaging, verification, synthetic M7 fixtures and acceptance evidence. No new Milestone branch or stacked PR is warranted. `docs/PARITY_MATRIX.md` is unchanged.
- The Android/iOS facades and stable public mobile operation inventory were compared with the current GO API inventory and Rust dispatch registry. The current tests assert the public operation list and the documented camel-case argument keys.
- Playback output is serialized through the existing playback types. `PlaybackStreamCandidate.key_material` and `PlaybackStream.key_material` are serde-skipped; key material Debug/Display output is redacted. The FFI serializes the playback result through serde, so the reviewed response path does not expose the private key-material field.
- The header verifier, callback bounds, UTF-8 handling, panic containment, allocator ownership, JNI string conversion/global-reference lifecycle and Swift retained callback context lifecycle were inspected. No P0 issue was identified in those reviewed areas.
- Cargo dependency/advisory/license/source checks passed on the exact candidate. This does **not** close the separate global fixture audit or public-release source-rights gate.

## Retained gates and limits

- `PM-FIXTURE-029_GLOBAL_AUDIT` remains open.
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` remains open; do not authorize public Release until rights/NOTICE/license evidence is complete.
- `AUD-M6-007` remains an M8 follow-up and is not silently marked fixed.
- CI does not prove live upstream parity, production update-channel trust/publisher authentication, real-device behavior, DRM playback behavior, or real-world RSS/performance.

## Handoff

Return this exact candidate to DEVELOPER for one batched remediation on the existing branch `rotator/m7-ffi-mobile-bindings-20261207` and existing PR #7. Do not create another branch/PR, alter KEEP rows, merge, tag or release. After remediation, refresh exact-head Rust Fast and Mobile Bindings CI/artifacts and hand the new exact SHA back to an independent AUDITOR. Counters and previous checkpoints must remain monotonic and intact.
