# M6 Developer → independent AUDITOR handoff — PR #6 lifecycle remediation

Date: 2026-12-07  
Role completed: DEVELOPER  
Next role: AUDITOR  
Work item / failure group: `M6-RUNTIME-RPC-001`  
Repository: `xiaobei206/beixiaoguo-core-rust`  
Base SHA: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`  
Branch: `rotator/m6-runtime-rpc-20261207`  
PR: [#6](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/6) — OPEN / UNMERGED  
Code-bearing SHA: `5ac534a72ef20ae40f955cb0417bfd3f440d8eb8`  
Acceptance-ledger commit / final PR head: `07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be`  
Acceptance ledger blob SHA: `c0228e9229b8af1f120ff401dc85b51652eeb1cb`

## Developer batch delivered

### AUD-M6-008 — fresh anonymous recovery profile (P1 candidate response)
- `crates/core-runtime/src/lib.rs` builds the recovery candidate before calling the host using 72 bytes from `getrandom`.
- Generates distinct UUIDv4 CDID, ClientUDID, OAID and RequestID plus an 8-byte lowercase-hex OpenUDID. Clears DeviceID, InstallID, EGDI, `ttreq`, `store-region`, `store-region-src`, heartbeat timestamps and RegisteredAt; sets Go-compatible UTC CreatedAt.
- Recovery callback rejects any candidate other than the exact generated candidate. Successful registration stores RegisteredAt from the supplied operation timestamp.
- A recording wrapper around the production `V103RegistrationEnvelopeEncoder` captures the profile actually submitted. Regression coverage checks the five new identifiers, cleared state, encoded registration body prefix/length and RequestID query value.

### AUD-M6-009 — heartbeat response validation (P1 candidate response)
- Heartbeat classifies v1.0.3 rejection statuses 263175/263176 before accepting a 2xx response.
- Parses the response through `DeviceProtocol::parse_registration_response`, requires the exact current DeviceID/InstallID pair, updates non-empty EGDI, and merges only allowlisted guest cookies.
- The host callback returns success only after validation; the test host persists the attempt timestamp before callback I/O and advances the successful heartbeat timestamp only for a validated response.
- Added negative cases for both rejection codes, malformed JSON, mismatched identity pair and incomplete identity response. Valid response coverage checks identity-bound EGDI, allowlisted cookies and success timestamp.

### AUD-M6-007 / AUD-M6-010 — host lifecycle contract and test-adapter concurrency (P2 candidate responses)
- The lifecycle contract explicitly requires durable host-owned ProfileStore persistence, heartbeat scheduling/attempt/success timestamps, allowlisted cookie storage and identity-scoped activation reuse.
- The `SeriesBatchTestLifecycle` fake releases its mutex around Register/Heartbeat/Activate/recovery callbacks, then uses generation snapshots and compare-and-commit semantics. A Condvar coalesces same-generation recovery; failures wake waiters and do not publish an unregistered candidate.
- Added callback re-entry/concurrent recovery coverage and failed-registration/no-commit/retry coverage. This is test-adapter evidence, not a production durable ProfileStore implementation.

## Exact CI evidence

| Purpose | SHA | Run / job | Result |
|---|---|---|---|
| Code candidate | `5ac534a72ef20ae40f955cb0417bfd3f440d8eb8` | Rust Fast CI [#47881968944](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47881968944) / job `146848818914` | `head_sha` exact; completed/success; 225 passed / 0 failed |
| Final docs-bearing PR head | `07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be` | Rust Fast CI [#47882683160](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47882683160) / job `146851328630` | `head_sha` exact; completed/success; 225 passed / 0 failed |

Both exact runs completed all required steps successfully: release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks. `cargo-deny` reported advisories, bans, licenses and sources all `ok`. The M0-seed report step was skipped as expected because this is not an M0 seed. Per-binary test summaries sum to 225 passed and zero failed.

Local `cargo`, `rustc` and `rustfmt` remain unavailable in this execution environment; no local Rust command is claimed. CI is the verification evidence.

## RCA and strategy re-plan

Four exact candidate CI attempts after the prior audit failed; all were engineering failures, not infrastructure failures:

1. `049a59bbb1c776c7a83052d4a73b6f0661a24fc7`, run `47880951606`, failed Format. The CI formatter diff was applied.
2. `1e6911c99e4afd67370ebedc9adf232dc74da38d`, run `47881291316`, failed Clippy because two deterministic test entropy closures returned `std::io::Error` where `CoreError` was required, plus an unused generation assignment.
3. `45495cee7df644f7acad2cf7ae8cfa7681f8cf50`, run `47881442261`, repeated that same Clippy root because the previous candidate had not yet included the type-contract fix. The code then mapped conversion failure to the correct `CoreError` type and removed the redundant assignment.
4. `6a1f3f7a321fd577de4004e4b6fb5c5a1e2d9f71`, run `47881531217`, passed Format/Clippy/Build but four M6 tests exposed a fake-transport routing mismatch: the fixture injected heartbeat responses at the activation URL although the protocol sends heartbeat POSTs to `/service/2/device_register/`. The fixture was made protocol-faithful by injecting the one-shot heartbeat response on the actual registration/heartbeat route and restoring activation's independent response.

After more than three failed candidates, the validation approach was re-planned around complete CI step/log RCA and protocol-faithful endpoint routing rather than treating the fake as a separate activation/heartbeat transport. The revised code candidate and final docs-bearing PR head both passed exact-SHA CI.

## Scope, retained KEEPs and gates

- Current PR cumulative diff: 15 files; 5,230 additions / 55 deletions. The final PR-head SHA and base were re-fetched after the acceptance update.
- This remediation batch's code edits are in `crates/core-runtime/src/lib.rs`; its direct dependency update is `crates/core-runtime/Cargo.toml` plus `Cargo.lock`; the only new documentation edit in this batch is the append-only `docs/PARITY_ACCEPTANCE.md` record.
- Preserve `PM-CLIENT-001`, `PM-CLIENT-002` and `PM-CATALOG-017` without downgrade.
- `PM-FIXTURE-029` global fixture audit remains pending; `AUD-M0-002` remains a mandatory pre-public-release source-rights gate.
- Durable ProfileStore persistence, scheduler, stored cookies and activation state remain host integration duties. MediaSource and production transport/socket-pool adapters remain host boundaries. Synthetic Fake-RoundTripper tests are not live-upstream or physical-device evidence.
- No merge, tag or release was performed or authorized. PR #6 remains OPEN/UNMERGED. Branch cleanup is not required; no refs were deleted or force-updated.

## Independent audit request

Re-fetch live `main`, `rotator-state`, the current branch and complete PR #6 diff. Audit the exact code SHA and final PR-head SHA above, both exact CI records, all KEEPs, pinned Go identity-recovery and heartbeat contract, actual registration request encoding, heartbeat rejection/identity/error precedence, lifecycle callback lock/generation behavior, cancellation and resource bounds, dependency/source/license provenance, all 15 cumulative paths, and retained host boundaries. Determine P0/P1/P2 independently with paths/lines/evidence/impact/reproduction/fix criteria. Do not accept this developer handoff as closure of any finding; do not edit production code/tests, approve or merge.

Next role: `AUDITOR`.
