# M6 Auditor → Developer remediation handoff

- Work item / failure group: `M6-RUNTIME-RPC-001` (continue the existing item).
- Decision: `AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER`.
- Current base/main SHA: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`.
- Current branch: `rotator/m6-runtime-rpc-20261207`.
- Current PR: #6, open/unmerged.
- Audited code SHA: `5845c7b27df0550b33be0f89200ce65b5c556635`.
- Exact audited PR HEAD: `2f40479561a27621cea7568b399baef38bd0b79d`.
- Exact-head CI: Rust Fast CI run `47855729892`, job `146756043614`, completed/success on PR head `2f40479561a27621cea7568b399baef38bd0b79d`; required unsafe/panic, Format, Clippy, Build, Test and dependency license/advisory checks succeeded; 216 tests passed, 0 failed.
- Full findings report: `audits/M6-RUNTIME-RPC-001-2026-12-07-audit-2f40479.md`.

## One remediation batch on the same branch and PR

1. **AUD-M6-001 (P1, blocks acceptance):** Complete the actual SeriesBatch execution path, not only an opt-in phase tracker. Wire the validated plan through device preflight, ordered batch requests, response handling and applicable host/API-backup/legacy fallback attempts, all under one private non-resettable budget. A caller must not bypass the owner for any request in that SeriesBatch operation. Ensure phase ordering and fallback prerequisites. Add a Fake-RoundTripper integration test that invokes the real request/build/parse/fallback path, proves total-budget enforcement and order, and proves no exchange occurs after exhaustion.
2. **AUD-M6-004 (P2):** Correct `docs/ROTATOR_PROMPT.md` so its startup checklist reads `docs/PARITY_MATRIX.md` and `docs/PARITY_ACCEPTANCE.md`, matching the real repository paths.
3. **AUD-M6-005 (P2):** Remove the stale “current 95” from `docs/ROTATOR_AUTOMATION_POLICY.md`; do not change/reset the live counters.

## Required sequence

- Re-fetch `main`, `rotator-state`, current PR #6 head/base, full diff, and allowed paths before changing files.
- Keep all remediation on the existing M6 branch/PR. Do not create a new branch, internal-slice PR or replacement work item.
- Complete the whole batch before a single atomic candidate commit. Run the full available local preflight honestly; if local Rust tooling is unavailable, do not claim local commands and rely on exact-head CI.
- Confirm the new exact PR head and all required CI jobs/steps, update the acceptance ledger without marking AUDITOR/REVIEWER PASS, then return the current exact head for a separate independent AUDITOR re-audit.
- Preserve counters: `root_attempt_count=126`, `strategy_switch_count=9`, `infra_failure_count=1`, `same_root_failure_streak=0`. Do not self-audit, self-approve, merge, tag or release.
- Preserve PM-CLIENT-001 / PM-CLIENT-002 / PM-CATALOG-017 as KEEP; PM-FIXTURE-029 global audit and AUD-M0-002 pre-public-Release rights gate remain open.

