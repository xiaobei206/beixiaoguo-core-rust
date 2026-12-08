# M7 Independent Auditor → Reviewer Handoff

- Work item: `M7-FFI-MOBILE-001`
- Next role: **REVIEWER**
- Decision: **AUDIT_PASS_TO_REVIEWER_WITH_P2_FOLLOW_UP**
- Exact reviewed PR head: `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`
- Implementation/code SHA: `e0e65c13b6bd820502573b92d02e2d597b617820`
- Base/main SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Branch / PR: `rotator/m7-ffi-mobile-bindings-20261207` / #7, OPEN/DRAFT
- Audit finding counts: P0=0, P1=0, P2=1
- Audit report: `audits/M7-FFI-MOBILE-001-2026-12-08-audit-ae2677bf.md`

## Review independently before deciding

Re-read live `main`, `rotator-state`, PR #7's complete diff and exact head, `docs/PARITY_ACCEPTANCE.md`, all KEEP/parity rows, the report above and the current state. Verify the following exact-head evidence directly rather than relying on this handoff:

| Evidence | Run / job | Exact head | Result |
|---|---|---|---|
| Rust Fast CI | Run `48017469454`, job `147309937985` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | Success; 253 passed / 0 failed; format, clippy, build, test and cargo-deny checks passed. |
| Android AAR | Run `48017469462`, job `147309937952` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | Success; 27 core-FFI tests; Android AAR/ELF inspection and minified Release consumer instrumentation `OK (2 tests)`. |
| iOS 15 XCFramework | Run `48017469462`, job `147309937421` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | Success; 27 core-FFI tests; device/simulator XCFramework and simulator lifecycle smoke `PASS`. |

The downloaded workflow ZIP digests were verified against live metadata:
- Android artifact `16148112893`, 2,030,917 bytes, `sha256:3d7e052ad6252b82033a95047da8e8c8e980fafce4cae3ea9bb797ec3bb21c1d`; expiry `2026-12-22T08:19:31Z`.
- iOS artifact `16148607889`, 35,128,326 bytes, `sha256:345bfeefa9525b3d69982e2aaf51457492150172def1e858639139b3324e801a`; expiry `2026-12-22T08:20:43Z`.

## Previous-finding disposition

Independent audit rechecked and closed:
- `AUD-M7-015` (P1): AAR consumer rules now preserve all five JNI methods, and a real R8-minified Release consumer exercises every callback.
- `AUD-M7-016` (P2): Kotlin/Swift wrappers use one monotonic Close budget; blocked-call regressions verify remaining native budget.
- `AUD-M7-017` (P2): unrelated cold-start/revalidation callers serialize and reuse lifecycle transitions, while recursive same-client callback re-entry remains rejected.

## Explicit P2 to decide

`AUD-M7-018` — Android minSdk 23 is declared, but the Rust Core is built with API-24 target linkers and no API-23 emulator load/smoke currently exists. The build script explicitly uses `aarch64-linux-android24-clang` and `x86_64-linux-android24-clang`; the downloaded ELF notes identify NDK r27c / 27.2.12479018, not a separate API-level field. CI smoke uses Android 35. The auditor did **not** demonstrate a present API-23 crash, so this is recorded P2 rather than a blocker.

Required owner: DEVELOPER. Required deadline: before any public distribution/release of an AAR that continues to claim minSdk 23. Verification condition: either build Core for API 23 and run a bounded API-23 smoke for both arm64-v8a and x86_64, including an injected-host callback path, or raise/document the package minimum to API 24 and validate that contract. Reviewer must explicitly accept this as a follow-up with owner, milestone/deadline and validation condition, or send one consolidated batch back to DEVELOPER.

## Authority and retained gates

- The AUDITOR did not modify production code/tests, merge, approve a Release, or mark DONE.
- Do not let this technical M7 result close `PM-FIXTURE-029_GLOBAL_AUDIT`, `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, or `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED`.
- No merge, tag, Release or DONE is authorized by this handoff.
- Preserve counters: `root_attempt_count=196`, `strategy_switch_count=30`, `infra_failure_count=1`, `last_deep_replan_at_root_attempt_count=181`, `same_root_failure_streak=0`.

Next task: REVIEWER independently verifies the current state/ref/PR/CI and decides M7 technical acceptance, explicitly dispositioning `AUD-M7-018`.
