# M3 Developer Progress 11 — 2026-12-06

## Role and live candidate

- Completed and current role: DEVELOPER / BUILD only.
- Milestone/work item/failure group: M3 / M3-PROTOCOL-API-PARITY-001.
- Main baseline: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Candidate branch: rotator/m3-catalog-api-parity-20261206.
- Latest candidate and PR #3 head: a094b850be16da3e4cd05fa29b72b5f115cf36eb.
- PR #3 remains open and draft. No merge, audit or milestone acceptance is claimed.
- Previously validated partial candidate: e50b9590ddcbc9d06cb91717f14e1ba1f04e2a2d, Rust Fast CI run 47696179545, exact head SHA, completed/success.
- New recommendations implementation commit: aab06da677406233b4612ae503171837dabd8ec5.
- CI 47696518304 for aab06da... failed Format only. Formatter requested Rustfmt-specific wrapping across catalog.rs, lib.rs and verify.rs.
- Formatting repair commit: 583f8bbe1f07e2a5106d5f381c06938debd47f7b. CI 47696624489 for that exact SHA failed Format on one residual assert layout in catalog.rs.
- Final single-expression formatting repair: a094b850be16da3e4cd05fa29b72b5f115cf36eb.
- Exact-head Rust Fast CI run 47696698200 is in_progress for a094b850...; no green result is claimed yet.

## New M3 vertical slice: related-work recommendations

Added in allowed paths only:
- GET request builder for /reading/bookapi/plan/v1/ with from=select_panel_recommend, scene=10, book_id, session_uuid and anonymous user flag.
- Public protocol result DTO for cell title/session and related CatalogItem rows.
- Response parser preferring show_type=160, falling back to the first non-empty cell; video_data then cell_data fallback; top-level session fallback.
- Aggregate preflight over all candidate row lists, max 128 cells and max 100 total candidate rows; field, identity, description, count and URL validation.
- Synthetic response and Golden fixtures, bounded Fake RoundTripper route, request/parser/fallback/error/limit/transport tests, and verify-m3 fixture check.
- Go compatibility source inspected at pinned baseline xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541. No Go source was copied; no lvguo-core source was accessed.

## Current M3 coverage status

Implemented but only partly verified: catalog search, suggestions, cues, series seasons and series recommendations. The recommendations slice is awaiting exact-head CI 47696698200. Remaining M3 KEEP rows include hot search, album, series detail, category, discovery/front/landing, new releases, person/profile/works, ranks, series batch, short filters and short rank. Each requires source-backed contract, synthetic Golden fixture, Fake Server, invalid/boundary/paging tests and exact-head CI. M3 remains PARTIAL, not accepted.

## Recovery counters — cumulative, not reset

- root_attempt_count: 35
- strategy_switch_count: 1
- infra_failure_count: 1
- same_root_failure_streak: 2 (since the last exact-head green candidate e50b959...; next same-root failure will trigger the policy strategy switch).
- last_deep_replan_at_root_attempt_count: 0

The two new failures are preserved: 47696518304 and 47696624489, both Format-only Rustfmt findings. The final fix is committed and exact-head CI is running. Do not clear historical failure evidence or counters.

## Constraints and next action

- Current allowed crates/paths remain core-protocol, parity-cli, crates/core-protocol/**, crates/parity-cli/** and fixtures/m3/**; shared allowlist remains Cargo.toml, Cargo.lock and docs/PARITY_ACCEPTANCE.md only.
- Do not widen scope into core-model without a Reviewer ruling. Keep MIT-only and every KEEP row intact.
- Keep Go Core as the business compatibility baseline; lvguo-core remains M0-only clean-room technology reference.
- AUD-M0-002 is an open pre-Release source-rights gate; it does not block safe M3 implementation.
- No release/tag is authorized or attempted.
- Next role: DEVELOPER / BUILD. Verify run 47696698200 against exact head a094b850..., fix any ordinary failure while maintaining counters, then continue M3 KEEP API slices. Only send M3 to AUDITOR when all M3 required evidence is complete.
