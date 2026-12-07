# M3-PROTOCOL-API-PARITY-001 — Independent REVIEWER decision

- Role: **REVIEWER** (independent evidence and gate decision; no production source or test modifications).
- Main HEAD reviewed: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- rotator-state HEAD before this decision: c24ef6952c2ae321400b71fd40010715a7587ec2.
- Work item / failure group: M3-PROTOCOL-API-PARITY-001.
- Candidate code SHA reviewed: e494157210bd8e0a579ad11c6e8aa82c1140bafb.
- Candidate PR head: 6eb5ff55729f952850e3c1d150b3f802b99141f9 (docs-only M3 acceptance append on top of the code SHA).
- PR #3: open, draft, unmerged; base SHA a8c33445e645b8b7800a0fcfee1990ec6f7598e2; merge not authorized.
- Independent AUDITOR report: audits/M3-PROTOCOL-API-PARITY-001-2026-12-06-reaudit-e494157.md, report commit 270f63e18f01c8cf62ea3a2e7e918b2d44ad9cc2.

## Independent evidence checks

1. Re-fetched live main and rotator-state refs. Main remained a8c33445e645b8b7800a0fcfee1990ec6f7598e2; state ref was c24ef6952c2ae321400b71fd40010715a7587ec2.
2. Re-fetched PR #3 metadata: head 6eb5ff55729f952850e3c1d150b3f802b99141f9, base a8c33445e645b8b7800a0fcfee1990ec6f7598e2, open/draft/unmerged, 81 changed files.
3. Compared a8c33445e645b8b7800a0fcfee1990ec6f7598e2 to code SHA e494157210bd8e0a579ad11c6e8aa82c1140bafb: 86 commits ahead, 0 behind; all 80 code/test/fixture paths are within crates/core-protocol/**, crates/parity-cli/**, and fixtures/m3/**. The PR's 81st path is the allowed append-only docs/PARITY_ACCEPTANCE.md change.
4. Re-fetched Rust Fast CI run 47727272070: completed/success and its head_sha exactly equals e494157210bd8e0a579ad11c6e8aa82c1140bafb. Job 146328315875 completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory steps all succeeded; the M0-only report step was skipped. The audit report records 113 passed / 0 failed. This proves offline/synthetic candidate CI only, not live-upstream or physical-device behavior and not a separate workflow run on the later docs-only PR head.
5. Independently inspected Rust danmaku.rs at the candidate SHA and the pinned Go Core danmaku.go at b4e4685d1f41246b2d418c68322853c4b88a3541. Rust propagates wire_string(comment_id) conversion errors with transpose()?; Go treats the ID as json.RawMessage and skips only the row when v103WireString fails. This reproduces AUD-M3-005 as a real KEEP behavior mismatch.
6. Independently inspected verify.rs: the verify_m3 documentation comment still describes only search/suggestion/cue checks although the implementation now runs the wider M3 fixture verification suite. AUD-M3-006 is confirmed.
7. The M3 acceptance append exists at PR head and binds the evidence to code SHA e494157... and run 47727272070; it does not pre-claim AUDITOR or REVIEWER approval. PM-CATALOG-017 is still labeled KEEP and explicitly assigned its end-to-end request-budget enforcement to M6.

## Decision: RETURN_TO_DEVELOPER

No P0/P1 findings are reported and candidate CI is green, but the candidate is not ready to advance M3 while AUD-M3-005 remains open. It is a demonstrated behavioral mismatch in the current M3 Danmaku KEEP API, not an unrelated enhancement. A page with a malformed comment ID must skip that row and continue, consistent with the pinned Go Core behavior; rejecting the entire page is incompatible.

Required minimal patch on the existing PR branch:

- **AUD-M3-005:** For malformed non-null comment_id values that fail Go-compatible wire_string conversion, skip that Danmaku row rather than returning a page-level protocol error. Preserve valid string/numeric and null/missing ID behavior, existing length/control-character policy, and all other parser validation. Add a synthetic malformed-ID response fixture with another valid row and verify that the malformed row is skipped while the valid row is retained.
- Extend verify_m3_danmaku to read the new fixture and assert the row-level skip outcome. Keep all existing positive and negative fixtures and verifier invocations intact.
- **AUD-M3-006:** Correct the stale verify_m3 doc comment to state the current complete fixture-backed M3 coverage. Documentation-only code comment change is within the active M3 paths.
- Run formatting, Clippy, build, all tests and parity-cli verify-m3; push a new candidate code SHA and verify exact-head Rust Fast CI. Refresh PR #3 body with the precise new SHA/run and pending independent re-audit status.
- Return the updated candidate to AUDITOR. Do not self-audit, merge PR #3, or mark M3 accepted.

**AUD-M3-003 disposition:** Accept only as an explicitly tracked M6 owning-layer gate, not as implemented behavior. Keep PM-CATALOG-017 unchanged as KEEP. M6 must connect one non-resettable request tracker through device preflight, every batch chunk and every fallback attempt, with a Fake-Transport integration assertion at the limit. No M3 claim of end-to-end budget enforcement is permitted.

## Preserved controls

- PR #3 remains open/draft/unmerged; no merge, tag, or release authorization.
- Global AUD-M0-002 remains a mandatory pre-Release source-rights gate.
- Keep root_attempt_count=83, strategy_switch_count=4, infra_failure_count=1, same_root_failure_streak=0, and last_deep_replan_at_root_attempt_count=50. This review found a semantic mismatch but did not execute a failed engineering attempt; counters are preserved without reset or increment.
- Next role: **DEVELOPER**, mode **PATCH**, same M3 work item and failure group.
