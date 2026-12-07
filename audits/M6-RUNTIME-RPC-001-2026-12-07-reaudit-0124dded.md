# M6 Runtime/RPC independent re-audit — PR #6 candidate 0124dded
Date: 2026-12-07
Decision: AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER
Audited base: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
Audited PR head: 0124dded0a14a9887c0c5af08ab34267295b037f
Code-bearing candidate: aafd75d97d59eb66dc9abe230b131a0e5c5fde6f
Active branch: rotator/m6-runtime-rpc-20261207
Active PR: #6, OPEN / UNMERGED

## Live inventory and exact-SHA evidence

- Live remote refs at review time: main @ ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc; rotator-state @ 10ec8309771f44cb7c16094b391d08983056a5a1; rotator/m6-runtime-rpc-20261207 @ 0124dded0a14a9887c0c5af08ab34267295b037f. There is one active Milestone branch and one open PR; branch deletion is not a gate.
- PR #6 base SHA is ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc and head SHA is 0124dded0a14a9887c0c5af08ab34267295b037f. The code-bearing commit aafd75d97d59eb66dc9abe230b131a0e5c5fde6f is included in that PR head.
- Code CI run 47862582688, job 146780311362, completed/success on exact code SHA aafd75d97d59eb66dc9abe230b131a0e5c5fde6f.
- Exact PR-head CI run 47862859723, job 146781297843, completed/success on exact PR head 0124dded0a14a9887c0c5af08ab34267295b037f. Live job steps show panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks succeeded. The test-job log contains passing test binaries totaling 217 passed and 0 failed.
- Local Cargo/Rust toolchain is unavailable as recorded in the handoff; no local Cargo command is claimed. CI cargo tests execute the verify_m6 function through the checked-in fixture test, but the standalone cargo run -p parity-cli -- verify-m6 process was not separately invoked. This is recorded transparently rather than claimed.
- The candidate changes 15 files: Cargo manifests/lockfile, runtime, parity CLI, RPC HTTP, acceptance/matrix/policy/prompt docs, and two synthetic fixtures plus provenance. The license/advisory CI step is green. Fixture provenance describes hand-authored synthetic inputs; this audit makes no live-upstream, real identity, real media, DRM, physical-device, playback, performance or RSS claim.

## Findings

### AUD-M6-001 — prior P1 — VERIFIED_FIXED

Location: crates/core-runtime/src/lib.rs:689-1000; integration tests around lines 1840 and 1965.

The former phase-directed budget wrapper has been replaced by a typed, one-shot CatalogSeriesBatchOperation. The validated plan drives preflight and ordered chunks; a private non-resettable RequestBudget is shared by registration, activation, primary chunk requests and applicable API-host/legacy fallback attempts. The path validates result membership/order and rejects duplicate results. The Fake-RoundTripper integration test exercises registration, activation, two chunks, api5-to-api3 backup and 404-to-legacy fallback under a six-exchange budget; the exhaustion test proves the next fallback exchange is not sent when the budget is exhausted. This addresses the old finding's missing production-path orchestration requirement. It is closed for this candidate only; the new lifecycle finding below remains open.

### AUD-M6-004 — prior P2 — VERIFIED_FIXED

Location: docs/ROTATOR_PROMPT.md:4-7.

The candidate startup checklist now names docs/PARITY_MATRIX.md and docs/PARITY_ACCEPTANCE.md, matching the actual repository paths. The old root-level references are no longer in the candidate prompt.

### AUD-M6-005 — prior P2 — VERIFIED_FIXED

Location: docs/ROTATOR_AUTOMATION_POLICY.md, failure-recording section.

The candidate policy removes the stale hard-coded “current 95” historical count. The live state counters remain root_attempt_count=131, strategy_switch_count=12 and infra_failure_count=1; this audit did not reset or fabricate historical counters.

### AUD-M6-006 — P1 — SeriesBatch bypasses shared device-rejection classification and bounded recovery

Locations:
- crates/core-runtime/src/lib.rs:909-1000, especially the primary/fallback response handling before parse_series_batch_response.
- crates/core-protocol/src/transport.rs:152-215, where execute returns a raw HttpResponse.
- crates/core-protocol/src/catalog.rs:2328-2368 and 3615-3665, response parsing and the custom SeriesBatch envelope visitor.
- crates/core-protocol/src/device.rs:593-606, is_v103_device_rejection helper.
- Go reference: client.go:857-864; device_recovery.go:26-55; catalog_series_batch.go:71 onward.

Evidence and reproduction:
The Go client classifies successful-HTTP v1.0.3 BaseResp statuses 263175/263176 in readAndCloseResponse before parsing the response. GetSeriesBatch wraps the whole operation in withDeviceRecoveryOperationBudgetLimit, which permits one profile replacement/retry under the operation budget. In Rust, HttpClient::execute returns the response body without this classification, and the SeriesBatch executor sends a 2xx body directly to parse_series_batch_response. That parser validates top-level code and reads data; the custom envelope visitor ignores unknown fields including BaseResp and defaults missing data to an empty map. Therefore a synthetic HTTP 200 envelope such as {"code":0,"BaseResp":{"StatusCode":263175}} is not recognized as a device rejection and can flow through as an empty successful batch (or otherwise as a generic parser result), rather than triggering the reference's typed rejection/recovery path. The existing Rust classifier is not wired into this executor path, and the current SeriesBatch integration tests cover normal and fallback responses but not either device-rejection status.

Impact:
The returned batch can silently omit all requested IDs after an identity rejection, with no single bounded profile replacement and retry. This violates the retained device lifecycle and PM-CATALOG-017 integration contract even though the ordinary/fallback synthetic path and CI are green.

Required fix:
Classify the upstream device-rejection envelope before ordinary SeriesBatch parsing and before treating an empty data map as a valid result. Preserve top-level nonzero-code precedence. Propagate a typed rejection into an operation-level, at-most-once recovery path that reuses the same total request budget; if profile persistence remains host-owned, define and use an explicit host-mediated atomic replacement/retry contract rather than silently downgrading the rejection to an empty result. Add synthetic integration tests for both 263175 and 263176, success after one replacement, terminal behavior after a repeated rejection, and proof that registration/retry/fallback attempts do not reset the shared budget.

### AUD-M6-007 — P2 — SeriesBatch preflight drops anonymous guest state and does not preserve the existing heartbeat/activation lifecycle

Locations:
- crates/core-runtime/src/lib.rs:849-887.
- crates/core-protocol/src/device.rs:26-54 (RegistrationResult and DeviceProtocol contract).
- crates/core-protocol/src/catalog.rs: approximately line 1045 onward, where catalog requests include Cookie and store-region headers only when the corresponding profile fields are populated.
- Go reference: device.go:398-412 (registration cookie capture), 470-510 (active-device state), 521 onward (best-effort heartbeat refresh).

Evidence:
Rust preflight copies only device_id, install_id and klink_egdi from RegistrationResult; the result type has no ttreq/store_region/store_region_src fields, and ensure_active_device does not apply Set-Cookie values from the raw HttpResponse headers. The catalog request builder does use those profile fields when present. The new preflight also never calls the available build_heartbeat_request contract and always sends activation for every non-empty batch. The Go path captures the allowlisted anonymous cookies, performs heartbeat refresh when due, and skips activation when the same device ID is already activated.

Impact:
A fresh registration cannot carry response-provided anonymous cookies into the returned profile and subsequent catalog headers; stale guest-state refresh is skipped; and repeated batch operations consume an unnecessary activation exchange, potentially changing request-budget outcomes. This is a code-level parity gap; no live service behavior is claimed by this audit.

Required fix:
Preserve and validate only the allowlisted anonymous Set-Cookie values in the returned profile; implement the existing due/attempt heartbeat semantics under the same bounded operation budget or make an explicit, testable host-boundary contract; and avoid repeatedly activating an already-active identity (with concurrency-safe invalidation when profile identity changes). Add synthetic tests for fresh-registration Set-Cookie propagation and repeated batches with the same identity.

## Disposition

- P0: 0.
- P1: 1 open — AUD-M6-006.
- P2: 1 open — AUD-M6-007.
- AUD-M6-001, AUD-M6-004 and AUD-M6-005 are verified fixed on this exact candidate; no prior finding is being closed solely from developer claims.
- Return to DEVELOPER for one remediation batch on the existing rotator/m6-runtime-rpc-20261207 branch and PR #6. Keep the current main/base and PR identity; do not create a replacement branch or PR. The next candidate code SHA must get fresh exact-SHA CI and then a fresh independent audit.
- PM-CLIENT-001, PM-CLIENT-002 and PM-CATALOG-017 remain KEEP gates; PM-FIXTURE-029 global fixture audit and AUD-M0-002 source-rights/License gate remain open. Merge, tag and Release are not authorized.
- Historical counters were left unchanged: root_attempt_count=131, strategy_switch_count=12, infra_failure_count=1. No background worker or loop was started.
