# M6-RUNTIME-RPC-001 — AUDITOR to DEVELOPER remediation handoff

- Work item / failure group: `M6-RUNTIME-RPC-001` (continue; do not create a new work item).
- Milestone: M6.
- Existing branch: `rotator/m6-runtime-rpc-20261207`.
- Existing PR: #6, base `main`, current audited HEAD `3af2991693a6ccf01702133025272fad62596cf2`.
- Code SHA: `71f50e9ce660a0d07f69a0ce71215c8864c5f70c`.
- Base main SHA: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`.
- AUDITOR report: `audits/M6-RUNTIME-RPC-001-2026-12-07-audit-3af2991.md`.
- Decision: `AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKERS`, P0=0, P1=2, P2=1.

## One remediation batch — same branch and PR

1. Close **AUD-M6-001 (P1)**: implement the actual SeriesBatch execution boundary and wire a single operation-owned `CatalogSeriesBatchRequestBudget` across device preflight, every chunk, and every host/legacy fallback. Do not call the tracker factory for each phase. Add an aggregate Fake-RoundTripper test proving the same non-resettable budget is consumed by all phases and that an over-budget phase makes no network exchange. This is a previously accepted M3->M6 requirement (`AUD-M3-003`); **PM-CATALOG-017 remains KEEP**.
2. Close **AUD-M6-002 (P1)**: add request authorization for loopback RPC. Prefer a per-instance unguessable capability required by all non-health actions; enforce Host/Origin policy and JSON Content-Type, and prove unauthenticated/foreign-origin/plain-text simple POST requests cannot mutate prefetch state. Add deterministic security regression tests. Do not treat loopback-only bind or CORS response headers as sufficient authentication.
3. Close **AUD-M6-003 (P2)** in the same batch: upgrade `fixtures/m6/PROVENANCE.md` with per-file SHA-256, exact synthetic generation/origin notes, and the precise verifier command for both checked-in fixtures. This does not close global PM-FIXTURE-029.
4. Add a subprocess CLI integration test for `verify-m6` if it fits cleanly in the existing parity-cli test suite; verifier unit coverage and dispatch already exist, so this is supplemental rather than a KEEP downgrade/acceptance condition.

## Required execution sequence

- Re-fetch live main, rotator-state, current PR #6 HEAD and branch HEAD before writing.
- Modify only the current M6 allowed crates/fixtures and shared Cargo/acceptance allowlist. Do not create any branch, replacement PR, per-slice commit or extra work item.
- Complete source/KEEP analysis and all code/tests/provenance/ledger edits first. Run one complete preflight when tooling exists; this environment's prior turn did not have local cargo/rustc/rustfmt, so do not claim local commands unless actually run.
- Make one atomic multi-file candidate commit on the existing M6 branch after the complete batch, then verify the new exact HEAD and full Rust Fast CI on that SHA. Repair ordinary engineering failures automatically and re-run CI on the repaired exact SHA.
- Keep the P1 findings open until code/test evidence proves closure. Then return the exact final PR HEAD, CI run/job, tests and all evidence to a separate AUDITOR. No self-audit, no Reviewer handoff before audit PASS, no merge in this role.
- Preserve historical counters; do not reset them. Do not claim background work or a resident daemon.

## Unchanged gates

- PM-CLIENT-001 = KEEP.
- PM-CLIENT-002 = KEEP.
- PM-CATALOG-017 = KEEP; aggregate SeriesBatch budget is mandatory.
- PM-FIXTURE-029 = pending global fixture audit.
- AUD-M0-002 = mandatory pre-public-Release source-rights gate.
- No production network/media/DRM/device/playback claim is authorized by synthetic CI.
