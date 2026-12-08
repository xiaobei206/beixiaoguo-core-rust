# M7 Developer checkpoint — remediation batch committed; exact-head Mobile Bindings CI pending

Checkpoint date: 2026-12-08  
Role: DEVELOPER  
Work item: M7-FFI-MOBILE-001  
Failure group: M7-FFI-MOBILE-001  
Next role: DEVELOPER (continue exact-head CI verification)

## Live candidate identity

- Main base SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Active branch: `rotator/m7-ffi-mobile-bindings-20261207`
- PR: #7, OPEN / DRAFT, base `main`, head `e66b0efdbd8c6b99d2bd61ee7e5f93fd9d615ba8`
- PR scope at checkpoint: 43 files, 37 added, 6 modified, 0 removed; +8,265 / -20
- Active Milestone branch count: one (M7). Retired M6 ref remains; cleanup is deferred and not a gate.
- Current PR acceptance blob: `686f950e39f1f8371260bb45953b71d818429a53`
- Current mobile workflow definition blob: `e4442d2771ba3f72948c8fa2cdb6bd91e007b099`
- No merge, approval, tag or release is authorized.

## Remediation implementation evidence

The combined remediation batch for AUD-M7-015/016/017 is present on the existing M7 branch.

- AUD-M7-015 (P1): Android AAR consumer rules now preserve all five JNI-resolved app callback methods: `exchange`, `sign`, `registrationEncode`, `cancelAll`, and `close`. The release consumer smoke app consumes the exact Release AAR, is minified with R8, reflects on the callback method names, calls through JNI, and asserts invocation counters for each callback. The manifest-owned app adapter and app-only keep rules do not keep the callback method names themselves; the library consumer rules must provide that retention.
- AUD-M7-016 (P2): Kotlin and Swift Close now create a monotonic end-to-end grace deadline before host cancellation, use the remaining duration while waiting for wrapper calls, and pass only the remaining milliseconds into native Close. Android and iOS simulator regressions consume part of the budget synchronously in Cancel and assert the native remainder is less than the original five seconds.
- AUD-M7-017 (P2): lifecycle transitions use a blocking per-client mutex for independent callers, with a thread-local re-entry guard rejecting synchronous recursive same-client callback entry. After lock acquisition, EnsureActiveDevice re-reads profile, activation identity and TTL so concurrent callers reuse a completed registration/heartbeat instead of emitting duplicate transitions. Synthetic regressions cover cold-start and due-heartbeat contention.
- A repeatable CI failure exposed a separate nondeterministic catalog request-clock defect: random `u32` request nonces sometimes exceeded the signed 32-bit query range. `bounded_request_nonce` now masks generated values to the protocol's representable range, with deterministic boundary tests. This was the cause of `catalog.request.clock` errors seen in the synthetic catalog-based concurrency regressions.
- Prior AUD-M7-013 and AUD-M7-014 remediation remains in the same branch and has not been reverted.
- No KEEP row was removed or weakened. No production Go code, Go-generated credentials or GPL source was copied into this SDK.

## Exact-head CI

Rust Fast CI for the current PR head:

- Run: `47998255428`
- Job: `147246816425`
- Head SHA: `e66b0efdbd8c6b99d2bd61ee7e5f93fd9d615ba8`
- Conclusion: SUCCESS
- Steps: panic/unsafe policy, format, Clippy, workspace build, workspace tests, dependency advisory / bans / licenses / sources all succeeded.
- Workspace tests: 264 passed, 0 failed (the per-crate summaries in the exact job log total 264).
- cargo-deny: advisories, bans, licenses and sources all `ok`.

Mobile Bindings CI for the same exact head:

- Run: `47998255398`
- Head SHA: `e66b0efdbd8c6b99d2bd61ee7e5f93fd9d615ba8`
- Run status at checkpoint: `in_progress`; conclusion: `pending`
- Android job: `147246931626`, status `in_progress`; completed steps include toolchain/SDK setup, header generator, header-symbol verification and M7 Rust tests + fixture verifier. Active step: `Build and inspect Android AAR`.
- iOS job: `147246931956`, status `in_progress`; completed steps include header generator, header-symbol verification and M7 Rust tests + fixture verifier. Active step: `Run iOS simulator ABI and client lifecycle smoke`.
- Android AAR packaging/ELF inspection, minified Release AAR emulator smoke, iOS 15 XCFramework inspection, iOS simulator lifecycle smoke and artifact metadata are not yet verified at this checkpoint. Do not infer success from earlier runs or the previous candidate SHA.

## Failure accounting and RCA

The state at the beginning of this remediation batch recorded `root_attempt_count=166`, `strategy_switch_count=24`, `infra_failure_count=1`, `last_deep_replan_at_root_attempt_count=161`, `same_root_failure_streak=0`.

Since that checkpoint, 16 exact candidate Rust CI attempts failed before the current exact-head Rust Fast success. These were engineering failures, not Runner/GitHub/network/service failures; mobile runs cancelled by later fast-forward pushes are not counted as infrastructure failures.

- `f5aa5c4136fe17f9336b05594ff24386de50c6f9`, `e1b522e253833b1f5add01c53551f196a1b5c9a4`, `27268ebf24ed63563fe19731b3b68a17cb29141f`, `fd537c4913dd25d8b1d05fa25bf8e6bb69e59fd0`, `e92c3c682df72f3e24fee07bc5171cf6c3754ac4`: rustfmt failures from hand-edited source. Root cause: local toolchain unavailable and format validation was not being used as the source of truth. Strategy switched to exact rustfmt diffs from CI logs.
- `0b0f4ad198e6a548255fb05b4cf09b2aca06ddd4`: Clippy found stale nonblocking-lock call sites in series lifecycle and ResetProfile.
- `89e59674a7c6d463946b85fc69c4436dcbf386e2`: Clippy found test helper type complexity and explicit expect usage; replaced by an alias and fallible join helper.
- `1d270ab0940cbe2360edb542c75609b28f57114a`, `ba44c955e0e38c59cfd67ed612fdf4aa95ed4c16`: additional exact rustfmt differences in helper signatures/assertions.
- `c6fc4e72a0f8745d28010f4cba691431ad928246`, `730ff873413d703de362af263767c2a9afc0d2f8`: formatting and test-only import-scope mistakes detected by Clippy.
- `b785f981f1ba3adb6451a6a4dcae62f392fd1090`: test fixture compilation failure from an incorrectly scoped helper.
- `6cf89c470d120de721567b66564de38d5901864f`: concurrency test did not correctly prime a stale device heartbeat and exposed a request-clock validation failure.
- `4864e323ecf85d427922323b2bb2a2bf8a2e7bd6`: heartbeat assertion expected an absolute count rather than a delta from setup baseline.
- `de76f7663d5edf9736eaf9f36b5aeed0b1604025`: the exact failing callback result exposed nondeterministic `catalog.request.clock`; RCA identified an unsigned random nonce outside the signed protocol range.
- `3343eba0bfddee343f6edc44e43f7474420efc55`: the nonce-bound fix needed one CI-reported rustfmt adjustment; current head includes that adjustment.

The required post-third-failure RCA/replanning was performed. The implementation strategy changed from repeated hand-edited fixes to CI-log-driven rustfmt/Clippy diagnosis, deterministic concurrency fixtures, baseline-aware assertions, and a protocol-boundary fix with direct unit coverage. Counters remain monotonic: root attempts +16, strategy switches +2, infrastructure failures +0.

Updated counters at this checkpoint:
- `root_attempt_count=182`
- `strategy_switch_count=26`
- `infra_failure_count=1`
- `last_deep_replan_at_root_attempt_count=181`
- `same_root_failure_streak=0`

## Retained gates and next action

- Auditor report: `audits/M7-FFI-MOBILE-001-2026-12-08-audit-fbf94af0.md`, blob `a3b71ec94a0c33ad2f1a9efe13f72f86478db331`, P0=0 / P1=1 / P2=2. Findings remain pending independent re-audit; Developer does not self-close them.
- Original auditor-to-developer handoff: `handoffs/M7-FFI-MOBILE-001-2026-12-08-auditor-to-developer-fbf94af0.md`, blob `1045f9b5813d1b2c16397faed40a766114bcdb14`.
- Retained follow-up: `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED`.
- Retained gates: `PM-FIXTURE-029_GLOBAL_AUDIT` and `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`.
- Local Rust toolchain remains `UNAVAILABLE_CI_ONLY`.
- Retired M6 branch cleanup remains `CLEANUP_DEFERRED`; it is not a blocker.
- Background worker: `NONE`.

Next: continue checking Mobile Bindings run `47998255398` on exact head `e66b0efdbd8c6b99d2bd61ee7e5f93fd9d615ba8`. Collect the final Android/iOS job logs and uploaded artifact metadata. If a platform check fails, collect all failing jobs/steps and fix one batch on the same M7 branch/PR. If every check passes, add a new acceptance-evidence section to the candidate's `docs/PARITY_ACCEPTANCE.md`, rerun all required CI on that docs-bearing exact PR head, then hand the new exact head to an independent AUDITOR. No self-review, merge, release, branch duplication or deletion.
