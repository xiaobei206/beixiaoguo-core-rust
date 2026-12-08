# M7 Auditor → Developer Handoff

- Work item: `M7-FFI-MOBILE-001`
- Existing branch: `rotator/m7-ffi-mobile-bindings-20261207`
- Existing PR: [#7](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/7) (OPEN_DRAFT)
- Audited candidate head: `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`
- Implementation/code SHA: `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`
- Base SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Independent audit report: [`audits/M7-FFI-MOBILE-001-2026-12-08-audit-ff96244a.md`](../audits/M7-FFI-MOBILE-001-2026-12-08-audit-ff96244a.md) (blob `98f91741f1d3f5269523fcea50d94da0cc8891e1`)
- Decision: `AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER`
- Findings: P0=0, P1=1, P2=1.

## Required single remediation batch

1. **AUD-M7-013 (P1):** remove the unbounded synchronous host `cancel_all` and `close` callbacks from the C-ABI Close critical path. Core-owned cancellation must proceed even if a foreign lifecycle callback blocks. Close must honor one shared grace deadline for the whole teardown, while safely retaining callback context until every dispatched/admitted callback has completed and invoking close exactly once. Add deterministic latch-blocked tests for both lifecycle callbacks, including bounded Close return, timeout behavior, context lifetime and exactly-once release.
2. **AUD-M7-014 (P2):** prevent `ensure_active_profile` from holding `lifecycle_lock` while invoking host exchange/registration callbacks, preferably by a two-phase/single-flight state transition. If same-client re-entry is intentionally forbidden, document it as an ABI contract and detect/reject it with a bounded error. Add a deterministic same-client re-entry test.

## Execution constraints

- Work only on the existing M7 branch and PR #7. No new branch, internal slice branch, or second PR.
- Keep all current KEEPs and the M7 allowed-path boundary. Do not modify `docs/PARITY_MATRIX.md`, weaken assertions, remove tests, or turn callback mocks into claimed live capabilities.
- Batch both findings together, inspect the full diff, then run the required formatter, Clippy, locked workspace build/test, M7 verifier and dependency/license checks. Push the complete remediation batch atomically and verify every required workflow on the exact new PR head. Refresh artifact metadata and hand back that exact SHA to an independent AUDITOR.
- Preserve counters: `root_attempt_count=158`, `strategy_switch_count=22`, `infra_failure_count=1`; append checkpoints rather than resetting or rewriting history.
- Do not self-audit, self-approve, merge, tag or release. The independent REVIEWER remains a separate role after the next successful audit.
- Keep `PM-FIXTURE-029_GLOBAL_AUDIT`, `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, and `AUD-M6-007` open as recorded; this handoff does not close them.
