# M3-PROTOCOL-API-PARITY-001 — Independent AUDITOR re-audit

- Role: **AUDITOR**. This round was read-only against production source, tests, fixtures, PR metadata and main. Only this report and the rotator-state handoff/state were written to the `rotator-state` branch.
- Milestone / work item / failure group: `M3` / `M3-PROTOCOL-API-PARITY-001` / `M3-PROTOCOL-API-PARITY-001`.
- Main HEAD at audit start: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- rotator-state HEAD at audit start: `5dbb7b7b98a2d464ee9dfc627ee8f984bc6660e4`.
- Go Core compatibility checkpoint: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`.
- Candidate code SHA audited: `e494157210bd8e0a579ad11c6e8aa82c1140bafb`.
- PR #3: open, draft, unmerged; base `main` at `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`; current PR head `6eb5ff55729f952850e3c1d150b3f802b99141f9`. The PR head is a later documentation-only acceptance-ledger append; it does not change the audited code SHA.
- Candidate code compare: `main...e494157` is 86 commits ahead / 0 behind, with 80 changed paths. All code/test/fixture paths are under `crates/core-protocol/**`, `crates/parity-cli/**`, or `fixtures/m3/**`, matching the M3 allowlist. The PR head contains 81 changed paths because it additionally includes the explicitly allowed `docs/PARITY_ACCEPTANCE.md` append. No out-of-scope crate or workflow change was found.
- No M0–M3 implementation read from `lvguo-core`; this audit used the pinned Go Core baseline only.

## Exact candidate CI

Rust Fast CI run [47727272070](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47727272070):
- Event: `pull_request`; status/conclusion: `completed / success`.
- Run `head_sha=e494157210bd8e0a579ad11c6e8aa82c1140bafb`, exactly equal to the audited candidate code SHA.
- Required job `146328315875`: completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all completed/success.
- Job log: 17 core-model + 74 core-protocol + 10 series-batch + 4 series-detail + 1 parity-cli unit + 7 CLI integration tests; **113 passed, 0 failed**. The M3 verifier unit test and both default/explicit fixture-directory M3 CLI integration tests passed.
- This is offline/synthetic candidate CI. It is not live-upstream or physical-device verification, and it is not CI for the later docs-only PR head `6eb5ff...`.

## Prior audit findings and remediation verification

### AUD-M3-001 — P1 — malformed Danmaku typed rows/text
**Disposition: FIXED on candidate `e494157...`.**

The parser at `crates/core-protocol/src/danmaku.rs:426-486` now distinguishes null/missing pointer rows from malformed non-null typed values: null rows and null/missing `comment` pointers are skipped; non-object rows, malformed present nested `common/content/expand/stat` values and present non-string `content.text` return protocol errors. Text is checked before offset-based row filtering, preserving Go's typed-unmarshal rejection even when the offset is absent.

The six checked-in negative fixtures cover scalar row, non-string text and malformed common/content/expand/stat objects; `verify_m3_danmaku` reads all six and rejects them. The positive page fixture includes a null row, exercising the Go-compatible null pointer behavior. The verifier is invoked by `verify_m3` at `crates/core-protocol/src/verify.rs:848`, and the exact candidate CI above passed.

The pinned Go source `danmaku.go:404-424` confirms the typed row structure; `danmaku.go:449-480` confirms nil comment pointers and row-level filtering. The original P1 reproduction is no longer accepted as a successful empty page.

### AUD-M3-002 — P1 — missing M3 acceptance ledger entry
**Disposition: FIXED as a candidate-branch documentation append.**

The PR candidate's `docs/PARITY_ACCEPTANCE.md` (blob `05731fda3d0db3d2bb436dc64d21d8ba5502dd5e`, PR head `6eb5ff...`) now has an append-only M3 row covering `PM-CATALOG-009–021`, `PM-DANMAKU-022` and the M3 fixture subset. It records code SHA `e494157...`, exact run `47727272070`, 113/0 tests, synthetic/offline limits, AUDITOR/REVIEWER still PENDING, and the PM-CATALOG-017 M6 gate. No PASS was pre-awarded to either independent role.

The appended documentation commit is not represented as code/test CI. The available GitHub connector surface has read and repository-content write actions but no Actions `workflow_dispatch` write action; no dispatch/run on the documentation-only PR head is claimed. The audited code SHA itself has the exact-head run above.

### AUD-M3-003 — P2 — SeriesBatch request budget is a primitive, not wired to an operation
**Disposition: OPEN; preserve as an M6 KEEP gate.**

At `crates/core-protocol/src/catalog.rs:398-422` the plan can create a non-cloneable tracker; `493-499` consumes a request. Candidate production source has no operation path that consumes this tracker across device preflight, all chunks and fallback attempts. The `series_batch.rs` test demonstrates the counter by manually consuming it; it does not prove a live/stateful operation path.

The pinned Go Core `catalog_series_batch.go` wraps the complete `GetSeriesBatch` operation in the operation request budget and performs chunk/fallback requests within that operation. The KEEP row `PM-CATALOG-017` remains unchanged. M6 must wire one non-resettable tracker through preflight, every chunk and every fallback attempt, and add a Fake-Transport integration assertion at the limit. Do not claim end-to-end budget enforcement in M3.

### AUD-M3-004 — P2 — stale PR description / CI evidence
**Disposition: FIXED.**

PR #3 title/body now describe the actual M3 fixture-backed catalog and Danmaku coverage, cite run `47727272070` and exact code SHA `e494157...`, explicitly retain the PM-CATALOG-017 M6 gate and global source-rights gate, and state that live-upstream/device verification has not occurred. PR remains draft/unmerged.

## New findings

### AUD-M3-005 — P2 — malformed Danmaku comment IDs are rejected instead of skipped

**Location:** `crates/core-protocol/src/danmaku.rs:496-500`.

**Evidence:** The Rust parser applies `wire_string(...).transpose()?` to `comment_id`, propagating an invalid-type error and failing the whole response. In the pinned Go Core, `danmaku.go:406` deliberately stores `comment_id` as `json.RawMessage`; at `danmaku.go:465-468`, a `v103WireString` conversion error causes only that row to be skipped. `catalog_v103.go:960-975` confirms the helper rejects booleans/objects/arrays as non-string/non-number values. Because `json.RawMessage` does not make such a value fail the initial typed-row unmarshal, this is a real row-level semantic difference.

**Reproduction:** Supply a row with otherwise valid non-empty text and numeric offset, but `comment_id: {}` (or `true`). Go skips that row and continues the page; Rust returns `ErrorCode::Protocol` from `parse_danmaku_response`.

**Required follow-up:** Match Go's row-level behavior by skipping the row when `comment_id` conversion fails, while retaining string/numeric/null semantics and existing length/control-character skips. Add a synthetic malformed-ID fixture that verifies the rest of the page is still returned.

### AUD-M3-006 — P2 — obsolete M3 verifier documentation comment

**Location:** `crates/core-protocol/src/verify.rs:126-127`.

The comment says this verifies only the initial search/suggestion/cue contracts and that other M3 KEEP APIs remain pending. The current function actually invokes the series detail/batch, seasons, ranking, person/filter and Danmaku fixture verifiers (including `verify_m3_danmaku` at line 848). This does not change runtime behavior, but it is now materially misleading for maintainers and audit readers.

**Required follow-up:** Update the comment to describe the complete fixture-backed M3 verification surface. Keep the verifier invocation and all fixtures/tests intact.

## Scope, license and fixture checks

- Candidate code diff is limited to the active M3 crates and `fixtures/m3/**`; the only additional PR path is the approved append-only acceptance ledger.
- Candidate `Cargo.toml` continues to declare `license = "MIT"`; there are no Cargo manifest/lockfile changes in the candidate code diff. Root `LICENSE` on main is the MIT license. No second license was introduced.
- M3 fixture device values are explicitly synthetic (for example `Synthetic`, `Model-X`, `synthetic-cdid-m3`, and deterministic test identifiers); no live cookie, token, private signing key or DRM KeyMaterial was observed in the inspected fixture set.
- The PR contains no production dependency or workflow edits.
- Global `AUD-M0-002` source-rights review remains **OPEN_PRE_RELEASE_RIGHTS_GATE**. This audit makes no legal/re-licensing conclusion and does not authorize public Release.

## Result and handoff

- P0: **0**
- P1: **0**
- Open P2: **3** — AUD-M3-003 (M6 KEEP gate), AUD-M3-005 (Danmaku invalid-ID row behavior), AUD-M3-006 (stale verifier comment).
- Fixed prior findings: AUD-M3-001, AUD-M3-002, AUD-M3-004.
- Audit result: **AUDIT_PASS_WITH_P2_FOLLOW_UPS; READY_FOR_INDEPENDENT_REVIEWER_DECISION**. The Reviewer must independently decide whether the documented M6 KEEP gate and P2 follow-ups are acceptable for M3 progression, or return the candidate to DEVELOPER. No M3 completion/merge is authorized by this report.
- Keep PR #3 open/draft/unmerged. Do not merge, tag or release in the AUDITOR role.
