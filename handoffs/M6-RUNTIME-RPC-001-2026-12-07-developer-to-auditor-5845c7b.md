# M6-RUNTIME-RPC-001 — DEVELOPER to AUDITOR handoff

- Handoff type: **candidate evidence only; no finding is self-certified as closed**.
- Current live main HEAD: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`.
- Existing work branch: `rotator/m6-runtime-rpc-20261207`.
- Existing PR #6: OPEN / UNMERGED; base `main`; current PR HEAD `0cc9df540253065d040dc053cb650bd58c5bfc4b`.
- Code-bearing SHA: `5845c7b27df0550b33be0f89200ce65b5c556635`; current acceptance-ledger blob SHA: `9832df66437d96347425b1cbf48db1ce9cada9b0`.
- Previous audit candidate: code `71f50e9ce660a0d07f69a0ce71215c8864c5f70c`, ledger HEAD `3af2991693a6ccf01702133025272fad62596cf2`, decision `AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKERS` (P0=0, P1=2, P2=1).
- Branch inventory immediately before this handoff: exactly `main`, `rotator-state`, and the one active Milestone branch `rotator/m6-runtime-rpc-20261207`; PR #6 is the current active PR. No new branch or PR was created.

## Routing conflict resolved from live GitHub facts

The originally requested M4 PR #4 is already CLOSED/MERGED at reviewed head `3f3c41b9422679f897fb4e181ab6d907602f35e8`, merge SHA `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`. M5 PR #5 is also CLOSED/MERGED. Neither can be resumed as an open M4/M5 candidate; do not reopen or create a replacement branch. The persisted live work item is M6, so this handoff continues the existing M6 branch/PR and does not claim that M4 remains incomplete.

## Exact-SHA CI evidence

1. Code SHA `5845c7b27df0550b33be0f89200ce65b5c556635`: Rust Fast CI run [47852549594](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47852549594), job `146744769408`; run head SHA matches `5845c7b27df0550b33be0f89200ce65b5c556635`; completed/success.
2. Current PR HEAD `0cc9df540253065d040dc053cb650bd58c5bfc4b`: Rust Fast CI run [47852925478](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47852925478), job `146746098487`; run head SHA matches `0cc9df540253065d040dc053cb650bd58c5bfc4b`; completed/success.
3. Both exact-SHA jobs passed the release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks. The final PR-head log shows 216 tests passed / 0 failed; cargo-deny reports advisories, bans, licenses, and sources all `ok`.
4. Local `cargo`, `rustc`, and `rustfmt` are unavailable in this execution environment. No local Rust build/test success is claimed; CI is the build/test evidence.

## Remediation evidence for independent verification

### AUD-M6-001 — prior P1: PM-CATALOG-017 operation-wide SeriesBatch budget

- `CoreOperation::begin_catalog_series_batch` returns an operation-scoped `CatalogSeriesBatchOperation` with a private `CatalogSeriesBatchRequestBudget` and a single phase tracker for the operation.
- `execute` and `execute_signed` consume the phase budget before the transport/signing operation, so exhausted attempts should not reach the underlying exchange. Phases include device preflight, indexed batch chunks, host fallback, and legacy fallback.
- Regression test `m6_series_batch_budget_is_shared_by_preflight_chunks_and_fallbacks` uses a fake transport, permits four attempts, checks the consumed/remaining counts, and asserts the rejected fifth fallback does not increase the transport-call count.
- AUDITOR must independently inspect phase ordering, duplicate/repeated phases, failed exchanges, retries/fallback paths, and prove the same budget cannot be reset or bypassed. Keep `PM-CATALOG-017 = KEEP`.

### AUD-M6-002 — prior P1: loopback RPC request authorization

- `RpcServer::bind` creates a per-instance 32-byte capability using `getrandom`; a native-host handoff accessor supplies it to the trusted caller.
- Connection handling validates Host and request-origin policy before dispatch, permits only the minimal `GET /healthz` health action without capability, requires the capability for other actions (including media), and requires `application/json` for `POST /v1/rpc`.
- Regression coverage attempts unauthenticated RPC, foreign Origin, missing Origin with cross-site fetch metadata, forged Host, `text/plain` JSON, and unauthenticated media access; rejected prefetch mutations assert the queue remains unchanged.
- AUDITOR must independently review capability entropy/lifecycle/disclosure, native-host handoff, Host/Origin edge cases, every non-health route, and proof that rejected requests do not mutate state. Do not treat CORS or loopback binding by itself as authorization.

### AUD-M6-003 — prior P2: fixture provenance

- `fixtures/m6/PROVENANCE.md` now records per-file SHA-256, synthetic origin/contract notes, and the exact verifier/checksum commands for `runtime_limits.json` and `range_cases.json`.
- AUDITOR should recalculate the hashes from the exact checked-in UTF-8 bytes and verify both files are synthetic and free of live credentials/media/DRM material. This does **not** close global `PM-FIXTURE-029`.

## Audit scope and retained gates

Audit the complete PR #6 diff from base `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc` to the exact current PR HEAD `0cc9df540253065d040dc053cb650bd58c5bfc4b`, including all 13 changed paths, not only the remediation diff relative to the previous audited candidate. Re-check Rust safety/lints, request/resource bounds, cancellation/lifecycle, dependency/license/source boundaries, `parity-cli verify-m6`, fixtures, and the complete matrix/ledger evidence.

- Preserve `PM-CLIENT-001 = KEEP`, `PM-CLIENT-002 = KEEP`, `PM-CATALOG-017 = KEEP`.
- `PM-FIXTURE-029` remains `PENDING_FIXTURE_AUDIT`; `AUD-M0-002` remains mandatory before public Release.
- Synthetic/offline proof only: no live upstream, production socket/endpoint orchestration, real media, production DRM, measured RSS/performance, physical device, or playback claim.
- The optional subprocess CLI integration test mentioned in the previous handoff was not added; existing verifier dispatch/unit coverage must be independently checked. This is not a claimed failure or a reason to weaken any KEEP.
- Required next role: **AUDITOR**. Do not merge or hand to REVIEWER until independent re-audit confirms P0=0 and P1=0. If any blocking finding remains, return all known findings as one remediation batch to the same M6 branch and PR.

