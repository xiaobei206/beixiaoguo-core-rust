# M3 Developer Progress 4 — 2026-12-06

## Authoritative position

- Role: DEVELOPER / BUILD.
- Milestone/work item/failure group: M3 / M3-PROTOCOL-API-PARITY-001.
- Base main SHA: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Feature branch: rotator/m3-catalog-api-parity-20261206.
- Current candidate: 60c2c1185765d2b3ad0170464d818f8f6695af84.
- Draft PR #3 head is verified equal to the candidate SHA.
- Do not switch to AUDITOR; the M3 KEEP matrix is not implemented yet.

## New CI result / technical recovery

Run 47694493698 tested exact candidate feeadbc8cb46b0e38a672272709646b75534f83d:
- Format: success.
- Clippy: success.
- Build: success.
- Test: failure, 40 core-protocol tests passed and one failed.
- Failing test: catalog::tests::fixture_fake_server_serves_all_three_catalog_routes.
- Root cause: the Fake RoundTripper compared the entire absolute request URL (including scheme/authority) against path-only route strings because splitting before '?' did not remove the origin.
- Fix: route on parse_absolute_url(&request.url).map(|parsed| parsed.path) instead, reusing the transport URL parser. This is candidate 60c2c1185765d2b3ad0170464d818f8f6695af84.
- Exact-head Rust Fast CI run 47694675623 was created for 60c2c1185765d2b3ad0170464d818f8f6695af84 and is currently in progress. Do not claim it passed.

Cumulative counters: root_attempt_count 26, strategy_switch_count 1, infra_failure_count 1, same_root_failure_streak 1, last_deep_replan_at_root_attempt_count 0. The Fake Server URL/path matching issue is a new root cause, so streak remains 1. No route-switch threshold is met. Preserve all counters.

## M3 implemented slice

- Search request builder/parser with cursor and allowlisted filter normalization.
- Suggestions request/parser (structured then plain fallback).
- Search cues request/parser.
- Synthetic profile and search/suggestions/cues Golden fixtures.
- Fake RoundTripper test using the bounded HttpClient; route matching now parses the absolute URL path.
- parity-cli verify-m3 and explicit/default fixture test commands.

## Remaining M3 implementation scope

Use the pinned Go Core source checkpoint b4e4685d1f41246b2d418c68322853c4b88a3541 and docs/GO_API_INVENTORY.md / PARITY_MATRIX.md. Remaining KEEP APIs include album and season routes, series detail, category front/landing, discovery tabs/cells, hot search, new releases, person/profile/works pagination, rank groups/rows, recommendations, series batch, short-filter panel/query, and short rank. Add synthetic Golden fixtures, parser/request builders, Fake Server route coverage, pagination/error/limit tests and JSON shape validation for every item. Do not delete/downgrade any KEEP row and do not access lvguo-core.

## Next execution

1. Verify run 47694675623 exact candidate 60c2c1185765d2b3ad0170464d818f8f6695af84. Resolve new failures automatically.
2. Continue M3 in test-first vertical slices; PR #3 remains draft until the complete M3 matrix and acceptance are satisfied.
3. After full M3 completion and green exact-SHA CI, hand off to independent AUDITOR, then independent REVIEWER.
4. AUD-M0-002 remains a mandatory pre-Release source-rights gate, but it does not block this technical work.
