# M6-RUNTIME-RPC-001 — Independent AUDITOR report

- Role: **AUDITOR**; this review made no changes to product code, tests, fixtures, manifests, or the candidate branch.
- Work item / failure group: **M6-RUNTIME-RPC-001**.
- Live main HEAD: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`.
- Active branch: `rotator/m6-runtime-rpc-20261207`.
- PR #6: open, ready-for-review (not Draft), unmerged; base `main`; current final PR HEAD **`3af2991693a6ccf01702133025272fad62596cf2`**.
- Code-bearing candidate SHA: **`71f50e9ce660a0d07f69a0ce71215c8864c5f70c`**.
- M6 scope: RU-002, RU-003, PM-CLIENT-001, PM-CLIENT-002, PM-CATALOG-017; explicit integration boundary to M5 RU-001.

## Live refs and scope

The current `rotator-state` HEAD at audit start was `57e163b21baa444e21dbaaef3eeff35db96a9522`. Live inventory has the two permanent refs `main`, `rotator-state`, plus exactly one active Milestone ref, `rotator/m6-runtime-rpc-20261207`. PR #6 is the only active M6 PR. M4 PR #4 and M5 PR #5 are already independently accepted and merged; M4 PR #4 is CLOSED/MERGED at reviewed head `3f3c41b9422679f897fb4e181ab6d907602f35e8`, merge SHA `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`. M4 must not be reopened or replaced.

PR #6 changes 13 paths: Cargo workspace/lock files; new `core-runtime` and `rpc-http` crates; their Rust implementation; `parity-cli` verifier; M6 synthetic fixtures/provenance; and the append-only parity matrix/acceptance ledger. No workflow, third-party dependency, or license change appears in the candidate. The workspace remains MIT-only and the exact CI dependency policy checks pass.

## Exact candidate CI

- Code SHA `71f50e9ce660a0d07f69a0ce71215c8864c5f70c`: Rust Fast CI run **47843882363**, job **146714381793**, completed/success; run `head_sha` equals the code SHA.
- Final PR HEAD `3af2991693a6ccf01702133025272fad62596cf2`: Rust Fast CI run **47845011043**, job **146718365276**, completed/success; run `head_sha` equals the current PR HEAD.
- Both exact runs completed release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory steps successfully. The final PR-head job log shows **215 passed / 0 failed** across the workspace/unit/integration test binaries. Cargo-deny reports advisories, bans, licenses and sources all `ok`.
- The current PR HEAD is a docs-only correction to the acceptance table after the code-bearing candidate. Its exact SHA has its own successful CI above; the code SHA and current PR HEAD are recorded separately.
- No local `cargo`, `rustc`, or `rustfmt` preflight is claimed.

## Positive evidence observed

- `core-runtime`: inert construction; bounded operation leases; cancellation on close; bounded TTL/LRU cache; bounded/deduplicated/priority prefetch queue and cancellation; `CoreOperation` shares cancellation and transport request budget across ordinary and signed exchanges; host-managed transport close contract is explicit.
- `rpc-http`: listener is restricted to loopback; admission uses runtime leases; HTTP headers/body and timeouts have bounds; Range parsing rejects malformed/multiple ranges; valid partial content reports 206 and Content-Range; unsatisfiable requests return 416; streaming uses a caller-owned seekable reader and bounded chunks; tests exercise concurrent range readers, disconnect cleanup, saturation and shutdown cancellation.
- `parity-cli verify-m6` is dispatched and has a verifier unit test against the checked-in M6 fixtures.
- PM-CLIENT-001 and PM-CLIENT-002 are retained as KEEP; the implementation makes no constructor-time network/worker claim and exercises shared operation lifecycle with an injected fake transport/signature backend.

Positive CI/test evidence does not resolve the following integration/security findings.

## Findings

### AUD-M6-001 — P1 — PM-CATALOG-017 end-to-end operation budget is not implemented

**Evidence**
- `crates/core-runtime/src/lib.rs:671-677` exposes `catalog_series_batch_budget(plan)`, which creates a new `CatalogSeriesBatchRequestBudget` from a plan each time it is called.
- `crates/core-runtime/src/lib.rs:686-728` shows `CoreOperation` instead owns the separate transport `RequestBudget`; the Catalog SeriesBatch tracker is not connected to that operation.
- `crates/core-runtime/src/lib.rs:1092-1105` only tests manually consuming ten units from a tracker and rejecting the eleventh. It does not drive preflight, chunks or fallback through one aggregate Fake Transport.
- The candidate's M6 acceptance row explicitly says actual multi-endpoint host fallback orchestration is not claimed.

**Impact**
The previously accepted M3 follow-up `AUD-M3-003` required M6 to connect one non-resettable request budget across device preflight, every batch chunk, and every host/legacy fallback attempt, with an aggregate Fake-Transport integration test. The current implementation re-exposes a tracker factory and proves only its local counter. It does not enforce the KEEP across a real batch operation; obtaining a new tracker can reset the budget. This is an outstanding M6 acceptance requirement, not an optional extension.

**Required remediation**
Implement the operation-level SeriesBatch execution/wiring so one tracker is created once and the same non-cloneable/non-resettable instance is consumed before each preflight, chunk and fallback exchange. Add a Fake-RoundTripper integration test spanning all phases that proves the aggregate limit cannot be reset or exceeded and that no additional exchange occurs after exhaustion. Keep PM-CATALOG-017 marked KEEP; do not move the requirement out of scope or treat the factory/unit test as closure.

### AUD-M6-002 — P1 — loopback RPC has no request-origin/capability protection

**Evidence**
- `crates/rpc-http/src/lib.rs:314-433` parses headers into a map and rejects Transfer-Encoding, but does not authenticate the caller or validate Host, Origin, or request Content-Type.
- `crates/rpc-http/src/lib.rs:434-493` dispatches `POST /v1/rpc` to JSON parsing and then to mutating methods including `prefetch.enqueue`/`prefetch.complete`; the body is parsed as JSON regardless of Content-Type.
- The tests cover loopback-only binding, stats, range semantics and connection lifecycle, but do not cover hostile Origin/Host or a browser-style simple cross-origin POST.

**Impact**
Loopback binding alone does not establish that the caller is the trusted native host. Where a browser permits a page to reach a loopback service, a cross-origin/simple POST can still cause request side effects even if the browser prevents the page from reading the response. A JSON body labelled `text/plain` is currently still parsed and can invoke the prefetch queue mutation. This creates a local CSRF / browser-to-loopback resource-interference risk. This finding is scoped as a risk where browser local-network policy permits the request; it does not assume every browser/version permits it.

**Required remediation**
Add a per-instance unguessable capability (or an equivalently strong, explicitly reviewed trusted-origin mechanism) required for every non-health RPC/media action. Validate the expected Host and Origin policy and reject missing/foreign Origin when the request context requires an Origin; require the correct JSON Content-Type for RPC; do not rely on CORS response headers as request authorization. Add tests for absent/foreign Origin, forged Host, unauthenticated requests, and `text/plain` JSON bodies; assert rejected calls do not enqueue or otherwise mutate runtime state. Keep the health endpoint minimal and document the native host bootstrap/capability handoff without logging or persisting the secret.

### AUD-M6-003 — P2 — M6 fixture provenance lacks per-file traceability

**Evidence**
`fixtures/m6/PROVENANCE.md` only gives a blanket statement that the two fixtures are synthetic. Unlike the M4 provenance record, it does not provide each fixture's exact UTF-8 SHA-256, generation/origin notes, and the command that validates it.

**Required remediation**
Record exact SHA-256 values for `runtime_limits.json` and `range_cases.json`, describe how each synthetic file was generated and which contract it represents, and list the exact verification command. Keep the global PM-FIXTURE-029 audit pending; this small M6 provenance addition is not a substitute for the global audit.

## Decision

- P0: **0**
- P1: **2** — AUD-M6-001, AUD-M6-002
- P2: **1** — AUD-M6-003
- Decision: **AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKERS**.
- M6 is **not accepted**. PR #6 must remain open/unmerged; do not hand off to REVIEWER and do not merge.
- Keep the existing M6 work item, branch and PR. The Developer should address all findings in one remediation batch on `rotator/m6-runtime-rpc-20261207`, perform one complete preflight and atomic candidate commit, then obtain CI on the new exact PR HEAD and return the updated candidate for independent AUDITOR re-audit.
- Preserve PM-CLIENT-001, PM-CLIENT-002 and PM-CATALOG-017 as KEEP. Global PM-FIXTURE-029 remains pending. AUD-M0-002 remains a mandatory pre-public-Release source-rights gate.
- Synthetic/offline evidence only: no live upstream, production network adapter, real media, production DRM, measured RSS/performance, physical device or playback verification is claimed.
