# M7 Independent Auditor → Developer Handoff

- Work item: M7-FFI-MOBILE-001
- Next role: DEVELOPER
- Decision: AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER
- Existing branch: rotator/m7-ffi-mobile-bindings-20261207
- Existing PR: #7, OPEN_DRAFT
- Base SHA: 94bfada8ee78ce58521bb6b51f028b1546f7f006
- Audited exact PR head: fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f
- Implementation/code SHA: 19cfd8abc2a3b01d32d03ac7323a22fd8406770a
- Audit report: audits/M7-FFI-MOBILE-001-2026-12-08-audit-fbf94af0.md

## Required combined remediation batch

Do all work on the existing M7 branch and PR #7. Do not create a new branch, internal slice, second PR or audit branch. Preserve all KEEP rows, existing tests, failure history and the current unchanged docs/PARITY_MATRIX.md.

### Blocking P1 — AUD-M7-015: R8 consumer rules for JNI host callbacks

1. Extend the Android library consumer keep rules so the BeixiaoguoHostCallbacks interface and its exact five JNI-invoked methods remain present under R8: exchange, sign, registrationEncode, cancelAll and close.
2. Ensure app-owned concrete implementations retain the exact virtual method names/descriptors JNI expects. Do not require each consuming app to write private undocumented keep rules.
3. Add a minification-enabled release consumer app/test. It must consume the Release AAR, instantiate an app-owned callback adapter, call newClient(hostCallbacks), and exercise every callback through JNI.
4. Keep the existing unminified Release-AAR smoke test. Inspect the merged consumer keep rules and the minified output/mapping so that callback method names are proven stable.

### P2 — AUD-M7-016: use one Close grace deadline

1. In Kotlin and Swift wrappers, establish one monotonic deadline at the beginning of Close.
2. After waiting for wrapper-admitted calls, pass only the remaining budget to native close; do not restart the original grace value.
3. Add deterministic blocked-call wrapper tests for Kotlin and Swift, asserting total time and remaining native budget.

### P2 — AUD-M7-017: do not reject unrelated concurrent lifecycle callers

1. Preserve the existing same-client callback re-entry rejection and its registration-encoder regression.
2. Distinguish recursive callback re-entry from independent callers contending on cold-start registration/activation or due revalidation.
3. Serialize or single-flight ordinary lifecycle transitions so independent operations can reuse the completed result instead of receiving an incidental concurrency_limit.
4. Add a deterministic two-thread cold-start regression and a revalidation/concurrency case. Document any deliberately broader rejection contract only if it is compatible with the established mobile façade semantics.

## Exact-head verification required after the combined batch

Run or obtain CI evidence for:
- cargo fmt --all -- --check
- cargo clippy --workspace --all-targets -- -D warnings
- cargo build --workspace --all-targets --locked
- cargo test --workspace --all-targets --locked
- cargo run --locked -p parity-cli -- verify-m7
- the dependency/license/advisory checks and generated-header checks
- Android arm64-v8a and x86_64 AAR build, ELF/dependency inspection, existing exact Release-AAR emulator smoke, and the new minified Release consumer smoke
- iOS 15 device/simulator XCFramework build and simulator ABI/client lifecycle smoke

Local Rust tooling was recorded as unavailable on this execution node; do not claim local Cargo execution. Update the acceptance ledger with the exact implementation SHA, final PR-head SHA, all current run/job/head SHA evidence and exact artifact IDs/sizes/digests/expiry. Verify both workflows have completed successfully on the exact final PR head before returning to independent AUDITOR.

## Previously audited lifecycle findings

The independent review on this exact head considers AUD-M7-013 (blocked host lifecycle callback / Close deadline) and AUD-M7-014 (same-client lifecycle callback re-entry) closed based on the asynchronous ordered callback worker, bounded shared Core deadline, retained context lifetime and deterministic regression tests. Preserve these protections while implementing the new batch.

## State and authority

- Current exact-head CI before remediation is green: Rust Fast run 47990588091 / job 147221619509; Mobile Bindings run 47990588277 / Android job 147221620735 and iOS job 147221620267.
- Current artifact metadata is bound to the audited head, but must be refreshed for the new head.
- Retain root_attempt_count 166, strategy_switch_count 24, infra_failure_count 1, last_deep_replan_at_root_attempt_count 161 and same_root_failure_streak 0. This audit finding is not a CI failure and does not increment candidate failure counters.
- Keep PM-FIXTURE-029_GLOBAL_AUDIT, AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE and AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED open.
- No self-audit, self-approval, merge, tag, Release or DONE status. Return the exact completed candidate to a fresh independent AUDITOR.
