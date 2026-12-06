# M3 Developer Handoff — progress 19

## Role and exact repository state

- Role: DEVELOPER / BUILD only. This handoff does not perform or claim an audit.
- Milestone: M3 — protocol API parity.
- Work item and failure group: `M3-PROTOCOL-API-PARITY-001`.
- Main base SHA: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`.
- Candidate branch: `rotator/m3-catalog-api-parity-20261206`.
- Candidate code SHA: `f598fd1147c6f940fc4e7289f370936997696968`.
- PR: [#3](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/3), open and draft; its observed head matches the candidate branch.
- Go Core compatibility checkpoint: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`.
- License remains MIT-only. No lvguo-core source was consulted; M0-only Clean-room restriction remains intact.
- `audit_sha: null`. M3 remains PARTIAL. Do not promote this work item to AUDITOR until every M3 KEEP row is implemented and developer evidence is complete.

## Implemented in this progress

Added the PM-CATALOG-012 Category Front / Category Landing slice under `crates/core-protocol`:

- Signed v1.0.3 Category Front GET builder and response parser, with legacy query ordering, category-tab configuration, bounded tabs, name/value validation, and number-or-string tab values.
- Signed Category Landing GET builder with exact supported filter mapping/order (`sub_category` to `sub_category_id`, `word_type` to `word_number`), tab 8 omission of `query_gender`, bounded offset and supported filter validation.
- Bounded Landing parser for category metadata, filter groups/options, book rows, words/score conversion, normalized descriptions, safe cover URLs and bounded arrays.
- Canonical `cat1.` URL-safe Base64 cursor wire contract (`v,c,t,f,omitempty,o`), sorted filter map, category/tab/filter binding and typed public cursor/request-options DTOs. The public decode API returns `CatalogCategoryLandingCursor`; the builder uses `CatalogCategoryLandingRequestOptions` to keep its signature within Clippy bounds.
- Four synthetic Golden response/expected fixtures under `fixtures/m3/`, category parser/build/cursor/boundary tests, public exports and `parity-cli verify-m3` assertions.

Files changed in this slice: `crates/core-protocol/src/catalog.rs`, `crates/core-protocol/src/lib.rs`, `crates/core-protocol/src/verify.rs`, and:
- `fixtures/m3/category_front_response.json`
- `fixtures/m3/category_front_expected.json`
- `fixtures/m3/category_landing_response.json`
- `fixtures/m3/category_landing_expected.json`

## Exact CI history for this progress

All listed failures are engineering failures on their exact candidate SHA; none was classified as infrastructure. Counts are cumulative and preserved.

| Run | Exact head SHA | Result | Root cause and resolution |
|---|---|---|---|
| [#47707752489](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47707752489) | `8332ac90140d6f23c68dfc980418488ee6a00b63` | failed: Format | First category slice rustfmt differences; exact formatter hunks were extracted and applied in `818163a45ca96cd3d5d083a6c03f373183d1754d`. |
| [#47708043048](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47708043048) | `818163a45ca96cd3d5d083a6c03f373183d1754d` | failed: Format | Remaining route-string layout; corrected and rechecked in `a4354f9c23bb17324d4db3e676f96a4c3807479a`. |
| [#47708073592](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47708073592) | `a7f5ea6117a1b7b2084acb6974205dc7cf224492` | failed: Format | Same formatter root persisted in verify URL assertions; formatted in `a4354f9c23bb17324d4db3e676f96a4c3807479a`. Three same-root formatter failures triggered a material strategy switch to applying complete exact CI rustfmt diff hunks, not cosmetic manual edits. |
| [#47708146585](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47708146585) | `a4354f9c23bb17324d4db3e676f96a4c3807479a` | failed: Clippy compile | Verifier omitted `CatalogCategoryLandingOptions` import; fixed in `2f6c0d64a9e24ceafbced2f7283720c9fb018a39`. |
| [#47708229406](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47708229406) | `2f6c0d64a9e24ceafbced2f7283720c9fb018a39` | failed: Clippy | Builder had 8 arguments and cursor decoder returned a complex tuple. Cumulative failure #50 triggered automatic deep replanning. Changed API to typed `CatalogCategoryLandingRequestOptions` and `CatalogCategoryLandingCursor`, returning typed resolved options in `f687394b33c006b61c0738a00bba12c1efd07924`. |
| [#47708443922](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47708443922) | `f687394b33c006b61c0738a00bba12c1efd07924` | failed: Format | One long public re-export line; corrected in `62156caed331045efe93d415050dde8586a61372`. |
| [#47708514262](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47708514262) | `62156caed331045efe93d415050dde8586a61372` | failed: Clippy compile | Category test module had not imported the two new typed DTOs; fixed in `f08edf935f0424e19ceaafd103f12e3fbb88601c`. |
| [#47708618500](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47708618500) | `f08edf935f0424e19ceaafd103f12e3fbb88601c` | failed: Test | Invalid Category Front bodies were accidentally routed through the Landing parser in the negative-test table. Split the cases so negative front-config cases exercise `parse_category_front_response`; fixed in `f598fd1147c6f940fc4e7289f370936997696968`. |

Latest candidate CI:
- Workflow: Rust Fast CI, run [#47708744391](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47708744391).
- Exact head: `f598fd1147c6f940fc4e7289f370936997696968`.
- At handoff preparation: `in_progress`; no success or acceptance is claimed. Previous exact-SHA steps on `f08edf935f0424e19ceaafd103f12e3fbb88601c` showed Format, Clippy and Build success, with one category negative-test failure fixed in the current SHA. The pending run must complete Format, Clippy, Build, Test and dependency license/advisory checks before any acceptance assertion.

## Preserved recovery counters

- `root_attempt_count: 53` (previous 45 plus eight exact engineering failures above; never reset).
- `strategy_switch_count: 2` (material switch after three consecutive same-root Format failures; typed-DTO/API redesign at the cumulative-50 deep replan).
- `infra_failure_count: 1` (unchanged; no infrastructure failure counted in this progress).
- `same_root_failure_streak: 0` (latest three failed roots were distinct: rustfmt export formatting, test-module imports, and invalid-test parser routing).
- `last_deep_replan_at_root_attempt_count: 50`.

## M3 remaining work and next action

PM-CATALOG-012 now has an implementation candidate but remains acceptance-pending until the exact `f598fd1...` run is green and source-level parity is independently checked. The previous successful Rust Fast CI run `#47706734324` was for parent baseline `d2509bf...`; it is historical evidence only and cannot substitute for the current SHA.

Still pending M3 KEEP rows:
- PM-CATALOG-011 Discovery and opaque channel/tab/continuation lifecycle.
- PM-CATALOG-013 classic rank groups/rows and NextOffset JSON semantics.
- PM-CATALOG-014 ShortRank content/board/change variants and exact excluded JSON fields.
- PM-CATALOG-016 Series detail and secondary metadata / unknown playability semantics.
- PM-CATALOG-017 bounded SeriesBatch deduplication/chunk/fallback request budget.
- PM-CATALOG-020 Person and PersonWorks tabs/cursor / json:"-" contracts.
- PM-CATALOG-021 ShortFilterPanel/ShortFilter selection and cursor round-trip.

Next task after current Category CI is green: continue DEVELOPER / BUILD in M3, starting PM-CATALOG-011 Discovery against the same pinned Go checkpoint. Keep all KEEP rows. Do not self-audit, do not merge PR #3, do not create a release, and do not set DONE. Global `AUD-M0-002` remains an open mandatory pre-release source-rights gate.
