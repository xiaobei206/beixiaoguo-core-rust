# M6 Auditor → Developer handoff — PR #6 head 516caca

Date: 2026-12-07  
Decision: `AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER`  
Audited code SHA: `3dfab0ef403f4f5431074613487085cad763b3a8`  
Audited PR head: `516caca19f0f56db717b34391c55dab14d47aaa9`  
PR: [#6](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/6)  
Branch: `rotator/m6-runtime-rpc-20261207`  
Base: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`

## Independent result

- P0: 0
- P1: 2 — `AUD-M6-008`, `AUD-M6-009`
- P2: 2 — `AUD-M6-007` remains partially fixed/open; `AUD-M6-010`
- Verified fixed: `AUD-M6-001`, `AUD-M6-004`, `AUD-M6-005`, `AUD-M6-006`
- Reviewer: not ready; do not merge.

## One complete remediation batch required

1. **AUD-M6-008 — fresh anonymous profile on identity recovery.** Registration currently clears only the server DeviceID/InstallID and EGDI. The provided fake host clones the rejected profile, preserving CDID, OpenUDID, ClientUDID, OAID and RequestID, and also does not establish fresh creation/registration/heartbeat metadata. Add an explicit secure fresh-profile factory/boundary; require regenerated local IDs, reset stale guest/heartbeat/registration state, set Go-compatible timestamps, and test the actual registration request body so the old local identity material cannot pass unnoticed.
2. **AUD-M6-009 — validate heartbeat response.** Heartbeat currently treats every 2xx as success. Apply v1.0.3 rejection classification, parse the response, require the same DeviceID/InstallID, refresh nonempty EGDI and allowlisted cookies, and advance the success timestamp only after valid response validation. Preserve best-effort heartbeat failure semantics and the pre-I/O attempt timestamp.
3. **AUD-M6-007 / AUD-M6-010 — lifecycle host concurrency proof.** Keep the explicit host persistence/scheduling boundary, but remove the fake host's mutex across Register/Heartbeat/Activate/recovery callbacks. Use snapshot + unlocked I/O + generation/CAS commit and add concurrent same-generation rejection/replacement/cancellation regression coverage.

All three items belong to the **same M6 work item, same branch and same PR**. Do not split commits into new work items, branches or PRs. Recheck all current KEEPs and the entire cumulative diff; do not weaken assertions or change the declared host-boundary limits to make the audit pass.

## CI and execution boundary

- Code SHA `3dfab0ef403f4f5431074613487085cad763b3a8`: Rust Fast CI run `47870755747`, job `146809238739`, completed/success.
- PR head `516caca19f0f56db717b34391c55dab14d47aaa9`: Rust Fast CI run `47871065709`, job `146810358152`, completed/success; job log totals 221 passed / 0 failed.
- Required panic/unsafe, Format, Clippy, Build, Test and dependency license/advisory steps passed; cargo-deny advisories/bans/licenses/sources passed.
- Local Rust toolchain is unavailable in this execution environment; do not claim local preflight.

After the single remediation batch, push/update the existing PR once, verify CI against the exact new PR head, update the acceptance ledger and a developer-to-auditor handoff, then return control to an independent AUDITOR. No merge/release authorization is granted. Keep historical counters unchanged: root attempts 131, strategy switches 12, infrastructure failures 1.

## Files reviewed

Full findings are in `audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-516caca.md`. The report is the authoritative technical finding list for this handoff.
