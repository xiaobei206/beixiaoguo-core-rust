# M3-PROTOCOL-API-PARITY-001 — REVIEWER return to DEVELOPER

- Completed role: **REVIEWER**. This round independently verified the candidate, auditor report, GitHub PR metadata, exact-head CI and pinned Go baseline.
- Decision: **RETURN_TO_DEVELOPER**. The M3 candidate is not accepted and must not be merged. Keep PR #3 open and draft.
- Live main HEAD / PR base: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- rotator-state HEAD before this handoff: `472587110fcaf90c813f86f552999171605d46d6`.
- Candidate branch / code SHA / PR #3 head: `rotator/m3-catalog-api-parity-20261206` / `88ffdc1c01ba3c549cfce025c76ef9eea05a9f12`.
- Candidate compare: 82 commits ahead, 0 behind; PR metadata confirms open, draft, unmerged, mergeable. All 74 changed paths are within `crates/core-protocol/**`, `crates/parity-cli/**`, or `fixtures/m3/**`; no unauthorized path was observed.
- Exact-head CI independently confirmed: Rust Fast CI run `47725274052`, event `pull_request`, completed/success, `head_sha=88ffdc1c01ba3c549cfce025c76ef9eea05a9f12`; required job `146321991569` completed/success. Job log shows Format, Clippy, Build, Test and dependency/license checks succeeded; tests total 113 passed, 0 failed (17 core-model, 74 core-protocol unit, 10 series-batch, 4 series-detail, 1 parity-cli unit, 7 CLI integration).
- Independent audit report: `audits/M3-PROTOCOL-API-PARITY-001-2026-12-06-audit.md`, report commit `294df2b75ce90476435ac143e136450573494cda`; auditor handoff commit `294df2b75ce90476435ac143e136450573494cda` as recorded in the previous state. I independently confirm the material findings below.

## Reviewer-confirmed findings

### AUD-M3-001 — P1 — Danmaku malformed typed payloads are silently accepted
- Pinned Go Core source: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`, blob `danmaku.go@754db1369a845a2f4294e4e55a0e1b4624ef9db1`, around lines 404–424.
- Go unmarshals `data_list` into a typed slice whose element is a struct and whose `comment.common.content.text` field is a Go string. A scalar row or a present non-string text value yields an unmarshal type error. A null/missing comment pointer is skipped, which is distinct from a scalar row.
- Candidate `crates/core-protocol/src/danmaku.rs` around lines 439–480 uses `row.get("comment")`; for scalar rows this returns None and takes the same skip path as a null/missing comment. Its nested text chain uses `Value::as_str().unwrap_or_default()`, so a present number/bool/object is converted to empty text and skipped. This does not preserve Go's typed decode error.
- Required repair: distinguish a null/missing row comment from a non-object row; reject malformed present nested objects and non-string text with the established protocol error. Add scalar-row and non-string-text synthetic negative fixtures/tests, and make `verify-m3` exercise them. Preserve Go-compatible null/missing behavior.

### AUD-M3-002 — P1 — No append-only M3 evidence in the acceptance ledger
- Live main `docs/PARITY_ACCEPTANCE.md` still lists M3 as PENDING. The candidate does not include an M3 evidence entry.
- Required repair: add an append-only M3 record in the authorized shared-write path, using the final exact code SHA and its exact-head CI run, actual verify-m3/fixture commands, auditor result and explicit no-live-upstream/no-device limitation. Do not mark AUDITOR or REVIEWER PASS in advance. Prefer including this ledger change with the code repair so the PR CI is not docs-only; never fabricate workflow_dispatch evidence.

### AUD-M3-003 — P2 — Series-batch end-to-end request budget remains unenforced
- PM-CATALOG-017 is KEEP and the current candidate's request-budget tracker is a tested primitive without a production operation path consuming one non-resettable budget across preflight, all chunks and fallback attempts.
- Required disposition: either implement and test real operation-path enforcement within the authorized M3 scope, or explicitly record the outstanding KEEP as an M6 runtime-integration gate in the M3 acceptance evidence and keep the matrix row unchanged. No claim of end-to-end budget enforcement is allowed yet.

### AUD-M3-004 — P2 — PR description is stale
- PR #3 body still describes discovery/rank/detail/person/filter slices as pending and cites predecessor CI run `47706734324` for SHA `d2509bf72ee61cf8d07328aa70bf2b298f2324d8`.
- Required repair: update PR title/body to accurately describe the completed candidate scope and cite current exact-head run only after a fresh candidate SHA is known. Keep draft/unmerged pending the next independent audit/review.

## Reviewer disposition and next task

- P0: 0; P1: 2 open; P2: 2 open. M3 acceptance: **NOT APPROVED**. Merge/tag/release authorization: **NONE**.
- Global `AUD-M0-002` source-rights gate remains open as a mandatory pre-Release gate; it does not block this M3 technical repair.
- Failure counters are preserved from live state: `root_attempt_count=82`, `strategy_switch_count=4`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=50`. This reviewer pass made no engineering repair attempt and did not reset or increment counters.
- Next role: **DEVELOPER**, mode **PATCH**, same M3 work item and failure group. Repair AUD-M3-001; add the append-only M3 acceptance evidence; explicitly resolve/retain the PM-CATALOG-017 follow-up; refresh PR #3 metadata; run applicable tests and exact-head CI. Then commit candidate and return to independent AUDITOR. Do not self-audit or merge PR #3.
- This is durable state for the next invocation, not a claim that another session has already started.
