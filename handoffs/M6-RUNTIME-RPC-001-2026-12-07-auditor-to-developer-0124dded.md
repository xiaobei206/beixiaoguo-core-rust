# M6 Auditor → Developer remediation handoff — exact PR HEAD 0124dded
Date: 2026-12-07
Work item/failure group: M6-RUNTIME-RPC-001
Next role: DEVELOPER
Disposition: one remediation batch required; same branch and PR only.

## Live baseline
- main/base SHA: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc.
- Active branch: rotator/m6-runtime-rpc-20261207.
- PR #6 is OPEN / UNMERGED; exact current audited PR head: 0124dded0a14a9887c0c5af08ab34267295b037f.
- Code-bearing SHA: aafd75d97d59eb66dc9abe230b131a0e5c5fde6f.
- Code CI: run 47862582688 / job 146780311362, success on exact code SHA.
- Exact PR-head CI: run 47862859723 / job 146781297843, success on exact PR-head SHA; panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory all passed, 217 tests passed and 0 failed.
- Audit report: audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-0124dded.md.
- Prior audit findings AUD-M6-001, AUD-M6-004 and AUD-M6-005 are verified fixed. Do not reopen them without new contradictory evidence.

## Required single remediation batch

1. Fix blocking P1 AUD-M6-006. Before parsing a successful HTTP response or accepting an empty batch, detect v1.0.3 device rejection statuses 263175 and 263176 with the correct envelope precedence. Propagate a typed rejection to an at-most-once recovery path for the entire logical batch. Reuse the exact same private request budget across preflight, registration/replacement, primary requests, API-host backup and legacy fallback; do not reset the budget on retry. Since ProfileStore persistence remains a host boundary, expose a concrete atomic host-mediated profile replacement/retry contract if CoreRuntime cannot own that persistence. Never convert an identity rejection into an empty successful response.
2. Fix P2 AUD-M6-007 in the same batch to avoid another audit round: retain validated allowlisted ttreq, store-region and store-region-src cookies from registration/heartbeat responses in the returned profile; implement the established heartbeat due/attempt semantics under a bounded budget or document a testable host contract; avoid reactivating the same identity on every batch, while invalidating activation state after identity replacement.
3. Add deterministic synthetic integration tests for both device-rejection codes, exactly one profile replacement, retry success and repeated-rejection terminal behavior; assert aggregate budget does not reset. Add fresh-registration Set-Cookie propagation checks and a repeated-batch activation/budget check. Keep the existing normal fallback and budget-exhaustion tests.
4. Preserve PM-CLIENT-001, PM-CLIENT-002, PM-CATALOG-017, PM-FIXTURE-029 and the AUD-M0-002 pre-release source-rights gate. Do not reduce KEEP coverage, add live credentials/media, weaken assertions, or claim production interoperability.
5. Update the append-only acceptance ledger and handoff after the complete batch, commit one candidate batch to the existing branch/PR, and verify exact new-head CI. Then request a new independent AUDITOR pass.

## Guardrails
The present candidate CI is green but does not cover the identified device-rejection lifecycle path; this is an engineering/parity failure, not an infrastructure failure. Historical counters are currently 131 root attempts, 12 strategy switches and 1 infrastructure failure; do not reset or invent values. Local Cargo/Rust tools are unavailable in the current execution environment, so do not claim local Cargo commands. No merge, tag, Release or background loop is authorized by this handoff.
