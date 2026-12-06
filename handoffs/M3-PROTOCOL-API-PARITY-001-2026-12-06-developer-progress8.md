# M3 Developer Progress 8 — 2026-12-06

## Authoritative position

- Role: DEVELOPER / BUILD.
- Milestone/work item/failure group: M3 / M3-PROTOCOL-API-PARITY-001.
- Main SHA: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Feature branch: rotator/m3-catalog-api-parity-20261206.
- Candidate SHA: 6b2d1385749951d0f230fd3d1a7ac31b468b83ec.
- Draft PR #3 head exactly equals candidate SHA.
- Full M3 is not complete; no AUDITOR handoff yet.

## CI evidence and accounting

- Run 47695301868 tested exact SHA 7a78b8cddd68696bf4f09b5249577dfdf06d951e and failed at Format only. New request-boundary and malformed-response tests had unformatted long signatures/assertions. Resolved by rustfmt-equivalent edits in c322ef24b286199e0d202e175ea07ee0b8acba09.
- Run 47695472861 tested exact SHA c322ef24b286199e0d202e175ea07ee0b8acba09 and completed success. Verified release policy, Format, Clippy, Build, Test, dependency license/advisory checks and cleanup all passed.
- A parallel DEVELOPER continuation added a source-backed GetSeriesSeasons protocol slice on commit 4dbbb63ba076d465c86f21013a042a3ba58bdea0: CatalogAlbumSeason, plan request builder, show_type=547 parser, synthetic Golden fixtures, bounded parser tests and Fake RoundTripper coverage. Its run 47695726900 failed at Format only, with formatting diffs in catalog.rs.
- Applied the exact rustfmt changes reported by run 47695726900; current candidate is 6b2d1385749951d0f230fd3d1a7ac31b468b83ec.
- Rust Fast CI run 47695826851 is attached to exact candidate 6b2d1385749951d0f230fd3d1a7ac31b468b83ec and is in progress. Do not claim it passed.

Cumulative counters:
- root_attempt_count: 30 (prior 28 + the two new Format failures).
- strategy_switch_count: 1.
- infra_failure_count: 1.
- same_root_failure_streak: 1 (current failure was a new formatting issue in the season slice; remediation is awaiting exact-SHA CI).
- last_deep_replan_at_root_attempt_count: 0.
Do not reset counters or alter failure_group_id. Since the streak is 1, no automatic route switch threshold is met.

## Implemented M3 slices

1. Search tab request/response with filters, cursor validation and Golden fixtures.
2. Search suggestions request/response, structured and plain fallback.
3. Search cues request/response.
4. Synthetic search/profile fixtures, malformed/error/oversized response cases, numeric and string ID normalization.
5. parity-cli verify-m3 and bounded Fake RoundTripper coverage.
6. Series seasons request builder and parser, typed CatalogAlbumSeason, show_type=547 selection, season order, numeric/string values, cover URL validation, bounds, synthetic Golden fixtures and bounded Fake RoundTripper test.

The series-seasons slice is implemented in the currently permitted crates/core-protocol/** paths; no core-model or workspace scope expansion was made.

## Remaining M3 KEEP scope

Continue all PM-CATALOG-009 through PM-CATALOG-021 requirements:
- Catalog album request/parser (distinct from series-season rows).
- Series detail, categories/front/landing, discovery tabs/cells, hot search, new releases.
- Person profile/works/tabs and cursor lifecycle.
- Rank groups/rows, recommendations, series batch.
- Short-filter panel/query and short rank.
- Full per-method Golden request/response, error/pagination/limit behavior and Fake Server coverage.
Use only pinned Go Core baseline SHA b4e4685d1f41246b2d418c68322853c4b88a3541 and repository docs. Do not read lvguo-core or remove/downgrade KEEP.

## Next actions

1. Verify run 47695826851 against exact head 6b2d1385749951d0f230fd3d1a7ac31b468b83ec; repair any new CI findings.
2. Continue DEVELOPER M3 work within allowed paths, using test-first synthetic fixtures.
3. Keep PR #3 draft until all M3 KEEP and acceptance evidence is complete.
4. Then hand off to independent AUDITOR; REVIEWER must independently verify the exact candidate, all findings and required CI before milestone advancement.
5. AUD-M0-002 remains a mandatory pre-Release source-rights gate and does not block current technical work.
