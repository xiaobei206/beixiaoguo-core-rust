# M3 Developer Progress 6 — 2026-12-06

## Role and exact candidate

- Role: DEVELOPER / BUILD.
- Milestone/work item: M3 / M3-PROTOCOL-API-PARITY-001.
- Base main SHA: a8c33445e645b8b7800a0fcfee1990ec6f7598e2.
- Feature branch: rotator/m3-catalog-api-parity-20261206.
- Candidate SHA: ea0ba8cf95e0b8e4cfe8a33e1d5ea60551cf02f5.
- Draft PR #3 head equals the candidate SHA.
- Exact-head Rust Fast CI: run 47694929105, currently in progress.

## Failure history since M3 started

1. Run 47694098452 on 65082685... — Format failure: rustfmt diffs; fixed in bf0f37d.
2. Run 47694245270 on bf0f37d... — Clippy failed E0432: fixture profile function scope/import; moved helper to test module in 46ac528.
3. Run 47694401469 on 46ac528... — Format failure: extra blank line introduced when moving helper; fixed in feeadbc.
4. Run 47694493698 on feeadbc... — Test failure: fake server compared an absolute URL with path-only route strings; changed to parse_absolute_url in 60c2c.
5. Run 47694675623 on 60c2c... — Format failure: import ordering for parse_absolute_url; fixed in 4bc7135.
6. Run 47694795641 on 4bc7135... — Clippy failed E0308: route matching attempted to match String with &str patterns; fixed by using path.as_str() in ea0ba8cf95e0b8e4cfe8a33e1d5ea60551cf02f5.

The latest code fix is a normal technical recovery, not an infrastructure issue. Cumulative counters: root_attempt_count 28, strategy_switch_count 1, infra_failure_count 1, same_root_failure_streak 2, last_deep_replan_at_root_attempt_count 0. Treat the two route-path implementation failures (absolute URL vs path-only values, then String/&str match) as the same root cause chain; count it as two consecutive same-root failures. The next failure in this same root-cause chain must trigger a substantive route change and increment strategy_switch_count. Do not reset the counters.

## Implemented so far

- Search-tab GET request construction and bounded pagination parser.
- Search suggestions GET and structured/plain fallback parser.
- Search cues GET and bounded parser.
- Synthetic device profile plus Golden search/suggestion/cue fixtures.
- Fake RoundTripper test is now routed through parsed absolute URL path.
- parity-cli verify-m3, explicit/default fixtures.

Candidate CI run 47694795641 passed Format, then failed Clippy in the test module due to the String pattern mismatch. The currently running run 47694929105 is the authoritative exact-SHA result for the corrected candidate; no pass is claimed yet.

## Remaining M3 work

Keep every source-backed KEEP row PM-CATALOG-009 through PM-CATALOG-021. Outstanding APIs include album/seasons, series detail, categories/landing, discovery, hot search, new releases, person/works, rank, recommendations, series batch, short filters and short rank, plus their synthetic Golden fixtures, pagination/error/limit coverage and Fake Transport verification. Use Go Core pinned source SHA b4e4685d1f41246b2d418c68322853c4b88a3541 only. Never read lvguo-core.

The currently authorized write scope is core-protocol, parity-cli, fixtures/m3 and explicit shared allowlist; do not widen it unilaterally. If M3 data models require work outside the current allowed crates, keep implementation within this work item and record the scope mismatch for controlled state-machine authorization.

## Next action

1. Verify exact-head run 47694929105.
2. Fix any new technical issue automatically; if the same fake-route matching root fails again, perform a substantive route-testing redesign as required by the third-same-root threshold.
3. Keep PR #3 draft and continue M3.
4. Only after all M3 KEEP coverage and exact-SHA CI are complete should role change to AUDITOR, followed by independent REVIEWER.
