# M7-FFI-MOBILE-001 — Auditor to Developer remediation handoff

Date: 2026-12-07  
From: independent AUDITOR  
To: DEVELOPER  
Decision: REMEDIATION_REQUIRED  
Work item / failure group: M7-FFI-MOBILE-001

## Live candidate

- Main/base SHA: 94bfada8ee78ce58521bb6b51f028b1546f7f006
- Branch: rotator/m7-ffi-mobile-bindings-20261207
- PR #7: OPEN DRAFT, base main
- Audited exact head: adc414620eb0ec9779c0786ef75e8fe32aef6e84
- PR diff: 35 files, +5,068 / -21; all changed paths are within M7 authorization.
- Exact-head Rust Fast CI run 47945779644 succeeded.
- Exact-head Mobile Bindings CI run 47945779698 succeeded: iOS job 147070930744 and Android job 147070931099. The exact-head iOS XCFramework artifact 16116922321 and Android AAR artifact 16116372387 were uploaded.
- Those CI results do not satisfy the separate M7 runtime smoke evidence gate.

Read the full report at audits/M7-FFI-MOBILE-001-2026-12-07-audit-adc41462.md. It contains exact paths/lines, evidence, impact, reproductions and fix/acceptance criteria.

## One consolidated remediation batch

| ID | Severity | Required work |
|---|---|---|
| AUD-M7-001 | P1 | Remove wrapper lock coupling that prevents Kotlin/Swift Cancel and Close from entering while an ordinary call is blocked. |
| AUD-M7-002 | P1 | Add callback admission/in-flight drain and guarantee platform context is not released until callbacks return; correct CoreRuntime close ordering. |
| AUD-M7-003 | P1 | Register ResolvePlayback in the shared Runtime operation/cancellation and per-client request/concurrency budget. |
| AUD-M7-004 | P1 | Add Android emulator runtime smoke using the built AAR/JNI and iOS simulator runtime smoke linking the built XCFramework. |
| AUD-M7-005 | P2 | Fix JNI AttachCurrentThread pointer-type warning. |
| AUD-M7-006 | P2 | Explicitly consume the unused Swift Close result while preserving thrown errors. |
| AUD-M7-007 | P2 | Verify the complete generated ABI header/layout against the checked-in header, not only selected grep tokens. |
| AUD-M7-008 | P2 | Strictly parse and validate HTTPS URLs in update manifests; reject malformed host/authority. |

Do not split these findings into separate work items, commits, branches or PRs. Implement and test the entire batch on the existing M7 branch/PR. Preserve:
- PM-MOBILE-026/027/028
- PM-CLIENT-001/002
- PM-CATALOG-017
- PM-DEVICE-004/005
- PM-PLAYBACK-023/024/030
- PM-DANMAKU-022

Do not weaken/remove assertions, tests, resource bounds or profile lifecycle guarantees. Cancel must remain callable while requests are running. Close must reject new work, signal cancellation, drain active operations and callback leases, then release platform contexts.

## Validation required on the new exact SHA

Run available full Rust gates:
- cargo fmt --all -- --check
- cargo clippy --workspace --all-targets -- -D warnings
- cargo build --workspace --all-targets --locked
- cargo test --workspace --all-targets --locked
- cargo run --locked -p parity-cli -- verify-m7
- dependency/advisory/license checks
- generated C header validation

Then run exact-head:
1. Rust Fast CI with all jobs/steps/logs inspected.
2. Android AAR build plus emulator smoke that loads the packaged AAR/JNI and calls ABI version, create, ProfileJSON and close through the package.
3. iOS 15 device/simulator XCFramework build plus iOS simulator smoke that links and invokes the exact XCFramework binary for ABI version, create, ProfileJSON and close.
4. Exact-head artifact upload and verification for both platforms.

Do not claim a physical-device or live-upstream test unless actually performed. After exact-head gates pass, request independent AUDITOR re-review; do not self-approve or merge.

## Governance preserved

- Keep the existing M7 branch and PR #7. No branch deletion or force update is needed.
- Preserve root_attempt_count=143, strategy_switch_count=15, infra_failure_count=1, same_root_failure_streak=1. Do not reset or fabricate counters.
- No CI or infrastructure failure is added by this audit.
- AUD-M6-007 remains the accepted M8 follow-up, not an M7 fix.
- PM-FIXTURE-029_GLOBAL_AUDIT remains open.
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE remains mandatory before public Release.
- Merge and Release remain unauthorized.

Next role: DEVELOPER. After the single remediation batch and exact-head CI are complete, request independent Auditor re-review of the new SHA.
