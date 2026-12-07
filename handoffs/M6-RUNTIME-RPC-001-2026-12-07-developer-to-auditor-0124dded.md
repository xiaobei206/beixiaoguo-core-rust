# M6 Developer → Independent Auditor handoff — exact PR HEAD 0124dded — 2026-12-07

- Work item/failure group: `M6-RUNTIME-RPC-001`; continue the same item.
- Next role: independent `AUDITOR`.
- Live main/base: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`.
- Branch: `rotator/m6-runtime-rpc-20261207`; PR #6 is OPEN / UNMERGED at `0124dded0a14a9887c0c5af08ab34267295b037f`.
- Code-bearing SHA: `aafd75d97d59eb66dc9abe230b131a0e5c5fde6f`.
- Prior audit report: `audits/M6-RUNTIME-RPC-001-2026-12-07-audit-2f40479.md`, blob `a096cb9303e42d26269625da9bde3be5d62e96af`. It returned P0=0, P1=1 (`AUD-M6-001`), P2=2 (`AUD-M6-004`, `AUD-M6-005`) on old head `2f40479561a27621cea7568b399baef38bd0b79d`; it is not approval of this candidate.
- Code CI: [Rust Fast CI #47862582688](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47862582688), job `146780311362`, completed/success on exact `head_sha=aafd75d97d59eb66dc9abe230b131a0e5c5fde6f`.
- Final PR-head CI: [Rust Fast CI #47862859723](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47862859723), job `146781297843`, completed/success on exact `head_sha=0124dded0a14a9887c0c5af08ab34267295b037f`. Panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all succeeded; test binaries report 217 passed / 0 failed; M0-seed reporting was skipped as expected.
- Acceptance ledger blob: `3f4c82c1935556a647607020421bcbe436937b6f`; this is append-only and leaves independent AUDITOR/REVIEWER pending.

## Candidate remediation
- `AUD-M6-001`: replaced the phase-directed request-budget wrapper with a typed, one-shot `CatalogSeriesBatchOperation`. It owns the operation lease and one non-resettable budget, builds/parses registration and activation, executes ordered chunks, API-host backup and legacy fallback, and validates the config cap, result membership/order, duplicate IDs, signing route/URL/headers and redirect denial.
- Synthetic Fake-RoundTripper tests: `m6_series_batch_executes_real_preflight_chunks_and_both_fallbacks` and `m6_series_batch_budget_exhaustion_stops_before_legacy_transport`. They cover synthetic registration, activation, chunk order, api5→api3 fallback, 404→legacy fallback, aggregated budget, and proof no extra exchange reaches transport after exhaustion. No live-service interoperability is claimed.
- `AUD-M6-004`: candidate prompt uses `docs/PARITY_MATRIX.md` and `docs/PARITY_ACCEPTANCE.md`.
- `AUD-M6-005`: candidate policy no longer hard-codes “current 95”; historical counters were retained.
- `parity-cli verify-m6` wording was corrected to distinguish its plan-level budget primitive from the runtime integration tests. The standalone CLI process command was not separately invoked locally.
- RCA for failed run #47862283278: the saturation test sent HTTP bytes to a connection rejected before parsing; unread client bytes could cause TCP RST and mask the 503. The test now leaves that rejected socket empty and keeps the 503 assertion. Code CI and exact PR-head CI are green.

## Paths and audit instructions
PR #6 changed paths: `Cargo.lock`, `Cargo.toml`, `crates/core-runtime/Cargo.toml`, `crates/core-runtime/src/lib.rs`, `crates/parity-cli/Cargo.toml`, `crates/parity-cli/src/main.rs`, `crates/rpc-http/Cargo.toml`, `crates/rpc-http/src/lib.rs`, `docs/PARITY_ACCEPTANCE.md`, `docs/PARITY_MATRIX.md`, `docs/ROTATOR_AUTOMATION_POLICY.md`, `docs/ROTATOR_PROMPT.md`, `fixtures/m6/PROVENANCE.md`, `fixtures/m6/range_cases.json`, `fixtures/m6/runtime_limits.json`. No second branch/PR was created.

Independently re-fetch main/base, full PR diff, exact CI and current paths. Review parity with Go `GetSeriesBatch`/PM-CATALOG-017, budget aggregation, preflight, chunk order, fallback predicates/hosts/routes, signing, cancellation, lifecycle/resource/error behavior, fixtures/provenance, scope and license checks, and the prompt/policy corrections. File independent P0/P1/P2 findings with evidence, impact, reproduction and fix criteria. Do not edit production code, approve, merge, tag or release; return to DEVELOPER for any P0/P1. Only a fresh audit pass permits REVIEWER.

KEEP: PM-CLIENT-001, PM-CLIENT-002, PM-CATALOG-017. PM-FIXTURE-029 remains pending global audit; AUD-M0-002 is mandatory before public Release. Evidence is synthetic/offline only: no live upstream calls, real identity/media, DRM, physical-device playback, performance or RSS result is claimed. Local cargo/rustc/rustfmt are unavailable; no local Cargo command is claimed.

Counters before this turn: root attempts 126, strategy switches 9, infrastructure failures 1, same-root streak 0, last deep replan at 100. Five failed exact-SHA CI runs were engineering failures, not infrastructure: #47861053242, #47861255506 (Format), #47861514084 (compile/import/lifetime), #47861714914 (Clippy), and #47862283278 (TCP RST test). Current state records 131 root attempts, 12 strategy switches (typed executor, exact formatter diff after repeated format failure, no unread request bytes on rejection), infra failures 1, same-root streak 0 and last deep replan at 131. No background worker was started; branch cleanup is not required while PR #6 remains open.
