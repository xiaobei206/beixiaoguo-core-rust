# M3-PROTOCOL-API-PARITY-001 — Independent AUDITOR report

- Role: **AUDITOR**; this round performed read-only review. No production source, tests, fixtures, PR metadata, or main-branch files were modified.
- Milestone / work item / failure group: M3 / `M3-PROTOCOL-API-PARITY-001` / `M3-PROTOCOL-API-PARITY-001`.
- Live main HEAD / PR base: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- rotator-state HEAD at audit start: `257483b0633aa041fda1d74a738cc216e486d2a6`.
- Candidate branch: `rotator/m3-catalog-api-parity-20261206`.
- Exact candidate code SHA / PR #3 head: `88ffdc1c01ba3c549cfce025c76ef9eea05a9f12`.
- PR #3: open, draft, unmerged; base is main at exact `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`; head exactly matches the candidate.
- Compare main to candidate: 82 commits ahead / 0 behind; 74 changed paths. Every changed path is within the state-authorized `crates/core-protocol/**`, `crates/parity-cli/**`, or `fixtures/m3/**` scope. No Cargo manifest/lockfile, workflow, root LICENSE, unrelated crate, or shared-write path changed.
- Candidate Cargo manifest retains MIT-only licensing and existing pinned dependencies. No dependency or license change was introduced by this candidate.
- Go Core business baseline: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`. This audit did not read lvguo-core source.

## Exact-head CI evidence

Rust Fast CI run [47725274052](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47725274052):
- Event: `pull_request`; status/conclusion: `completed / success`.
- Run `head_sha`: `88ffdc1c01ba3c549cfce025c76ef9eea05a9f12`, exactly equal to the PR head and candidate code SHA.
- Required job `146321991569`: completed/success.
- Verified steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory checks and post-run steps all completed/success. The M0-only “Report M0 seed state” step was skipped as designed.
- Downloaded job log shows 17 core-model tests, 74 core-protocol unit tests, 10 series-batch integration tests, 4 series-detail integration tests, 1 parity-cli unit test and 7 CLI integration tests: **113 passed, 0 failed**. Both default and explicit-directory `verify-m3` CLI integration tests passed.
- This is exact candidate CI evidence only. It does not establish live-upstream or physical-device acceptance, independent Reviewer approval, or merged-main CI.

## M3 coverage inspected

The candidate contains typed DTOs and V103 request/response adapters for search/suggestions/cues/HotSearch, discovery, categories, classic and short-drama ranking, New Releases, series detail/batch, album/seasons, recommendations, person/works and short filters. It adds the Danmaku protocol adapter and `verify-m3` fixture verification. Synthetic M3 fixtures and parser/request tests are included. The PR changed-path set is fully within the current M3 allowlist.

The review checked the pinned Go method declarations and DTO tags against the Rust adapters and models, the M3 verifier entry points, the relevant batch and Danmaku code paths, the candidate tests, current matrix rows and current acceptance ledger.

## Findings

### AUD-M3-001 — P1 — Danmaku parser accepts malformed rows as a successful empty/partial page

**Evidence**
- Rust candidate: `crates/core-protocol/src/danmaku.rs`, lines 439–462. For each row, `row.get("comment")` returning `None` is treated as `continue`; a non-object row therefore disappears silently. The text field uses `.as_str().unwrap_or_default()` and then skips empty text, so a present non-string `comment.common.content.text` also disappears silently.
- Pinned Go source: `danmaku.go`, lines 404–424, unmarshals `data_list` into a typed slice of structs. A non-null scalar row (for example a JSON string) causes `json.Unmarshal` to return an error. The nested `Text string` field at lines 408–410 likewise makes a present non-string text value a decode error.
- Reproduction against the Rust branch logic: a 2xx envelope with `data.data_list: ["not-an-object"]` reaches the row loop; `Value::get("comment")` returns `None`, the row is skipped, and parsing returns an empty page. A row with `comment.common.content.text: 123` is similarly reduced to an empty text and skipped. The pinned Go parser rejects these typed-shape violations.
- Impact: malformed service payloads can be silently represented as valid empty/partial pages instead of the stable protocol error expected by the Go KEEP contract. This hides wire-schema regressions and makes error classification observably different.

**Required remediation**
- Preserve Go-compatible null-row handling, but reject non-null non-object rows and malformed present nested objects/typed string fields with a protocol error rather than silently dropping them.
- Add synthetic regression fixtures/tests for a scalar row and a non-string text field; ensure `verify-m3` exercises the relevant negative cases.
- Re-run applicable CI on the repaired exact candidate SHA.

**Status: OPEN; blocks M3 audit approval.**

### AUD-M3-002 — P1 — M3 parity acceptance ledger remains PENDING

**Evidence**
- Current main `docs/PARITY_ACCEPTANCE.md`, line 27, still records the M3 protocol APIs row as `PENDING` for code SHA, CI, AUDITOR and REVIEWER.
- The candidate changes 74 scoped paths but does not update `docs/PARITY_ACCEPTANCE.md`; no append-only M3 evidence row exists.
- `docs/ROADMAP.md` requires each Milestone's parity evidence to be recorded in the acceptance ledger with exact code SHA and CI evidence, followed by independent AUDITOR and REVIEWER conclusions.

**Required remediation**
- After the code finding is fixed and the candidate SHA/CI evidence is final, append an M3 evidence row to `docs/PARITY_ACCEPTANCE.md` using the allowed shared-write path. Record the exact candidate SHA, exact-head run, fixture/CLI commands, explicit limits (no live-upstream/device claim), and this audit's disposition accurately. Do not mark AUDITOR or REVIEWER PASS before those roles have independently concluded.
- Because this is a docs-only append, honor the main branch's paths-ignore behavior: trigger `workflow_dispatch` if the workflow is filtered and verify the run's `head_sha` equals the then-current main HEAD. The available GitHub connector actions in this environment expose no Actions dispatch write operation, so this audit did not fabricate a run or claim CI on any documentation commit.

**Status: OPEN; M3 exit evidence is incomplete.**

### AUD-M3-003 — P2 — Series-batch total request budget is a tested primitive, not yet enforced by an operation path

**Evidence**
- Rust candidate `crates/core-protocol/src/catalog.rs`: `CatalogSeriesBatchPlan::request_budget_tracker` at line 398 and `CatalogSeriesBatchRequestBudget::try_consume_request` at line 493 define the tracker. A scan of the complete candidate `catalog.rs` found no non-test production callsite consuming the tracker.
- `crates/core-protocol/tests/series_batch.rs`, lines 81–98, manually calls `try_consume_request` six times to simulate preflight/chunk/fallback phases. This proves the counter's local arithmetic, not that an actual batch operation charges every network attempt against one shared budget.
- The pinned Go `catalog_series_batch.go` implements `GetSeriesBatch`: line 71 wraps the complete operation in `withDeviceRecoveryOperationBudgetLimit`, and line 93 enters `doSignedCatalogRequestWithFallback` for the chunk request. The one operation budget therefore governs the real preflight, chunks and fallback attempts.
- Matrix row PM-CATALOG-017 explicitly retains the total fallback-request-budget KEEP. The current architecture assigns the unified runtime/facade and bounded lifecycle integration to M6, so the missing call path may be a planned layer boundary; it must not be reported as already enforced by this M3 protocol-only primitive.

**Required follow-up**
- Keep PM-CATALOG-017 open until the owning operation/runtime consumes one non-resettable tracker across device preflight, every chunk and every fallback attempt, and add an integration test that observes real attempted requests at the limit.
- If this behavior is deliberately implemented at M6, record it as an explicit unresolved KEEP follow-up in M3 acceptance and retain the M6 exit gate. Do not remove or downgrade the matrix row.

**Status: OPEN P2 follow-up; no claim of end-to-end budget enforcement.**

### AUD-M3-004 — P2 — PR description and validation evidence are stale

**Evidence**
- PR #3 body still says discovery, rank/short-rank, series detail/batch, person/works and short filters are pending, despite those adapters/fixtures being present in candidate `88ffdc1c01ba3c549cfce025c76ef9eea05a9f12`.
- The PR body cites partial CI run `47706734324` for older SHA `d2509bf72ee61cf8d07328aa70bf2b298f2324d8`, not the current exact-head run `47725274052`.

**Required remediation**
- Update the PR title/body to describe the actual scope and current exact-head evidence before Reviewer disposition. Keep PR #3 draft and unmerged until the independent review is complete.

**Status: OPEN P2 documentation/reviewability follow-up.**

## Global release gate

- Existing `AUD-M0-002` source-rights review remains **OPEN_RELEASE_GATE**. This M3 audit makes no legal/source-rights conclusion and does not authorize a public Release.
- No P0 finding was observed in the reviewed M3 candidate paths. The two P1 findings above remain open; the M3 audit therefore does **not** pass.

## Conclusion

**AUDIT FINDINGS OPEN — P1 remediation and M3 acceptance evidence are required; P2 follow-ups are recorded.** Keep PR #3 open/draft/unmerged. This report is not Reviewer approval, M3 acceptance, merge authorization, Tag authorization or Release authorization.
