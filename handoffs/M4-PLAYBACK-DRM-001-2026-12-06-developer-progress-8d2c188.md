# M4 Developer Handoff — 2026-12-06 (candidate 8d2c188)

## Role and current remote refs

- Completed role: **DEVELOPER** / mode **BUILD**.
- Next role: **DEVELOPER** / mode **BUILD**. The M4 candidate is not ready for AUDITOR.
- Milestone/work item/failure group: `M4 / M4-PLAYBACK-DRM-001` (preserve the same failure_group_id).
- Live main HEAD: `4c7a3b787b47dff8e3e92d0e7d6f8e7a69b70bd4`.
- M4 branch: `rotator/m4-playback-drm-20261206`.
- Current M4 candidate SHA: `8d2c1889f323506a63a29b7d2dc7b941f9e92aa2`.
- PR #4: open, draft, unmerged; base SHA `4c7a3b787b47dff8e3e92d0e7d6f8e7a69b70bd4`. Do not merge.
- rotator-state branch HEAD at handoff preparation: `5a37c91abd55c85e0dcd615ff4675f2b9b29eed6`. Re-fetch before updating.
- State file blob at handoff preparation: `d4c7c335abe00282135201b527855c154c9e4ce1`.

## Work completed in this slice

- Inspected exact CI failure #236 (`47736559635`, head `d89ea680e65ffec85d6e9040dba9a69a40840b37`): Format passed; Clippy failed on unused V103 imports, unused `Signature`/`Mutex`, a needless `DeviceDescriptor::default()` update, and missing `PlaybackProtocol` trait import in transport tests.
- Commit `2a7b50b323d9f09f3b443939c6cd713280fc1aa8` removed those unused/needless imports and brought the trait into test scope. Its exact CI #237 (`47737044819`) failed at Format because import ordering remained unformatted.
- Commit `37197eb33e1543c9103f3d993cc66da0b477664b` added two transport tests: pre-cancelled operation exits before signing or HTTP; oversized response is rejected by Core HttpClient with the configured response bound. Exact CI #238 (`47737108791`) also failed at Format, with import order, test signature layout and trailing blank-line differences.
- Commit `8d2c1889f323506a63a29b7d2dc7b941f9e92aa2` applies those exact rustfmt corrections on top of #238. This is the current PR head.
- Current exact-head Rust Fast CI run #239: `47737304983`, head SHA `8d2c1889f323506a63a29b7d2dc7b941f9e92aa2`, status **in_progress** at checkpoint; job `146360238839`. Verify its final conclusion and each step. Do not claim green yet.
- The run #237 and #238 engineering failures are now accounted as two new root attempts after the live state checkpoint at 85: current cumulative `root_attempt_count=87`; `same_root_failure_streak=2` for the consecutive Format/rustfmt root; `strategy_switch_count=4`; `infra_failure_count=1`; `last_deep_replan_at_root_attempt_count=100`; next deep replan threshold 150. Do not reset or reduce any counters. If another same-root failure makes the streak reach 3, follow the permanent policy and switch to a materially different validation/implementation route before continuing.
- The previous live state checkpoint had root count 85 after CI #236; it listed #238 as pending before #238 had completed. #237 and #238 are therefore both newly counted engineering failures.
- No GitHub auth or repository permission failure was encountered. A direct container clone was unavailable due runtime DNS/network resolution, but GitHub API/connector reads and writes are working; this is not NEEDS_HUMAN.

## Current M4 candidate scope

- Existing M4A/B/C work remains on the branch: playback models/selection and bounded Dynamic/DASH parsing; stream-scoped, redacted DRM KeyMaterial; process-local identity cache; resolver route ordering, bounded retries/fallback and request budget.
- M4D V103 adapter and transport bridge are present: request mapping, V5 signing through the Core `V103Signer`, bounded `HttpClient`/RoundTripper path, redirect policy, response cap and explicit legacy signer injection (Legacy remains disabled without an explicit signer).
- Transport regression tests now cover signing input/outbound body behavior, gzip body/signature path, signer authority/path restriction, signature header validation, redirects, concurrency/deadline/response bounds, pre-cancelled operation and oversized response.
- M4E is **not complete**: confirm all Go Core route contracts and all enabled route payload/query/header/origin-failover variants, wire the actual adapter → resolver → parser → selector → diagnostics FakeTransport chain, exercise malformed/error/fallback and per-stream KeyMaterial lifecycle, and run `parity-cli verify-m4` plus applicable `verify-m1`, `verify-m2`, `verify-m3`.
- Check the M3 acceptance append remains additive and exact. Preserve all KEEP rows, especially `PM-CATALOG-017` (M6 end-to-end non-resettable budget gate). `AUD-M0-002` remains the global mandatory pre-Release source-rights gate.
- The only code scope remains `crates/core-playback/**`, `crates/parity-cli/**`, `fixtures/m4/**`; shared allowlist remains exactly `Cargo.toml`, `Cargo.lock`, `docs/PARITY_ACCEPTANCE.md`. MIT-only. Do not read `lvguo-core` in M4. Go Core pinned source baseline remains the behavior reference.

## Next concrete actions

1. Poll exact run #239 and inspect every job/step/log. If red, count this engineering/infra failure correctly, preserve the group/counters, fix or switch route per policy, and push a new exact candidate SHA. Never substitute a prior green run.
2. Once Rust Fast CI passes on the exact candidate, independently verify all required M4 tests/fixture paths and close M4E gaps before updating the PR description and handing the precise candidate to **AUDITOR**.
3. DEVELOPER must not self-audit, create an audit report, approve, merge or release. AUD-M0-002 still blocks public release.



## Exact-head CI checkpoint — 2026-12-06

- Rust Fast CI run #239 (`47737304983`) completed **success** on exact head `8d2c1889f323506a63a29b7d2dc7b941f9e92aa2`; job `146360238839` completed success.
- Verified successful steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory checks and post-job cleanup. The conditional “Report M0 seed state” step was skipped.
- Test output recorded 155 passed / 0 failed across suites (17 + 41 + 74 + 10 + 4 + 2 + 7). No workflow artifacts were emitted.
- This closes the latest same-root formatting streak: cumulative `root_attempt_count=87` remains preserved; `same_root_failure_streak=0`; `strategy_switch_count=4`; `infra_failure_count=1`; last deep-replan marker remains 100 (next threshold 150).
- Exact-head CI green is necessary but not sufficient. M4E end-to-end Go-baseline parity, full KEEP matrix and independent AUDITOR + REVIEWER remain outstanding. Keep PR #4 draft and unmerged.


## M4E integration test checkpoint — 2026-12-06

- New exact candidate commit: `5281363a96e4abad7dd9babec51d6ea858c08783` (parent `8d2c1889f323506a63a29b7d2dc7b941f9e92aa2`). PR #4 remains open/draft.
- Added `m4e_chain` in `crates/core-playback/src/v103_transport.rs`: a scripted Core `RoundTripper` sends two VideoTab 404 responses (observed host B→A fallback), a SingleV5 404, then the checked-in synthetic Dynamic/DASH response. It routes through real `V103PlaybackProtocol`, Core `V103Signer` + bounded `V103PlaybackTransport`, and `PlaybackResolver` into parser, stream selection, protected per-stream KeyMaterial and Spade derivation. The test asserts selected DynamicV5, 4 requests, budget=16, route diagnostics, request paths, bodyless VideoTab and signer invocations.
- Added `multi_body_uses_content_type_as_the_dynamic_map_key` in `v103.rs` against content type 1004. This tests the Go contract's content-type-specific `mixed_video_id_map` key and will expose an incorrect literal identifier key if the Rust JSON construction does not evaluate the key expression.
- Exact candidate CI run #240: `47737939563`, head `5281363a96e4abad7dd9babec51d6ea858c08783`, currently in progress at checkpoint (job `146362267598`). No outcome claimed yet; poll this exact run and inspect Format/Clippy/Build/Test/License.
- Failure counters remain `root_attempt_count=87`, `same_root_failure_streak=0`, `strategy_switch_count=4`, `infra_failure_count=1`; the new CI is still running and has not yet become a counted failure.
- Next: close any exact-head CI or behavior issue; extend integration coverage for fallback/error/terminal classifications and verify applicable CLI/parity commands. Only after M4E evidence is complete may work hand off to independent AUDITOR. Do not self-audit, mark ready, merge or release.

## M4E rustfmt correction checkpoint — 2026-12-06

- Exact run #240 (47737939563) completed failure on SHA 5281363a96e4abad7dd9babec51d6ea858c08783; all setup steps passed, but Format failed on the new test signature layout, long assert formatting and trailing blank line. Clippy/Build/Test/license were skipped by the workflow dependency chain. This is one engineering failure, not infrastructure.
- Failure counters updated monotonically: root_attempt_count=88, same_root_failure_streak=1, strategy_switch_count=4, infra_failure_count=1; deep-replan marker 100 and next threshold 150 remain unchanged. Another same-root failure would hit the threshold of three and trigger a materially different strategy.
- Corrective commit: d864facf44dbd730107e9e1310372fa5807f93b8 (parent 5281363a96e4abad7dd9babec51d6ea858c08783). It applies the exact rustfmt diff and corrects the dynamic JSON map key to evaluate the content_type_key expression (rather than risk serializing its identifier spelling), which the new content-type-1004 test specifically guards.
- The integration test in this commit exercises V103 adapter -> Core signer/transport -> resolver -> parser -> selection -> diagnostics. PR #4 remains open/draft/unmerged.
- Poll Rust Fast CI on exact SHA d864facf44dbd730107e9e1310372fa5807f93b8; no green result is yet claimed. On failure, inspect exact logs, preserve counters, and repair automatically.

## M4E second rustfmt correction checkpoint — 2026-12-06

- Exact run #241 (47738074528), SHA d864facf44dbd730107e9e1310372fa5807f93b8, completed failure at Format. The remaining diff was one function-signature brace placement in the new MultiV5 map-key test; no Clippy/Build/Test ran.
- Cumulative failure accounting: root_attempt_count=89, same_root_failure_streak=2, strategy_switch_count=4, infra_failure_count=1; marker100/next150 unchanged. One further same-root failure will reach the three-failure threshold and require a materially different route.
- Corrective code commit 1700b958e5772e6fc18fe6c8de8cf4ae482037a0 (parent d864facf44dbd730107e9e1310372fa5807f93b8) applies the exact rustfmt line layout. The dynamic JSON map key remains parenthesized to evaluate the content_type_key expression.
- Exact-head CI is pending for 1700b958e5772e6fc18fe6c8de8cf4ae482037a0. PR #4 stays draft/open/unmerged. Do not hand off to AUDITOR until the complete M4E test and parity gates are finished.

## M4E Clippy correction checkpoint — 2026-12-06

- Exact run #242 (47738165912) on SHA 1700b958e5772e6fc18fe6c8de8cf4ae482037a0: Format passed; Clippy failed only on type_complexity for the scripted fake RoundTripper's shared response-queue field. Build/Test/license did not execute because Clippy is a dependency gate.
- This is a new root cause (Clippy type complexity), not the prior rustfmt root. Cumulative counters now root_attempt_count=90, same_root_failure_streak=1, strategy_switch_count=4, infra_failure_count=1. The run #240/#241 rustfmt streak ended when #242 failed on a different cause. Deep marker100, next threshold150.
- Corrective commit 385e9e41f4a4d31eda329507eedd324b7891a570 (parent 1700b958e5772e6fc18fe6c8de8cf4ae482037a0) factors the scripted fake's queue and request-log field types into test-only aliases. It changes no production behavior.
- CI for exact SHA 385e9e41f4a4d31eda329507eedd324b7891a570 is pending. Keep PR #4 draft/open; continue M4E after exact-head CI. No audit or merge is authorized yet.

## M4E diagnostics assertion correction — 2026-12-06

- Exact Rust Fast CI run #243 (47738304444) on SHA 385e9e41f4a4d31eda329507eedd324b7891a570: Format, Clippy and Build passed. Test executed 42/43 tests successfully; only m4e_chain failed because PlaybackResolver deliberately appends a final stage=complete diagnostics record, so the diagnostic vector contains five entries for four HTTP requests. Request count assertion=4 had already passed.
- New total root_attempt_count=91. The immediately preceding root was Clippy type_complexity; the current failure root is an incorrect test expectation about diagnostics, so same_root_failure_streak is 1 (not chained to the Clippy or rustfmt roots). strategy_switch_count=4; infra_failure_count=1; deep marker100 / next150 preserved.
- Corrective commit cf2a153268ec139b05e714a2f5b2e9c14e6ec5ee (parent 385e9e41f4a4d31eda329507eedd324b7891a570) now asserts five diagnostic rows and filters stage=complete when comparing the four route request attempts; it also explicitly asserts the terminal completion row is present.
- Exact-head Rust Fast CI for cf2a153268ec139b05e714a2f5b2e9c14e6ec5ee is pending. The MultiV5 dynamic content_type key regression passed in the previous #243 Test run. Keep PR #4 open/draft/unmerged.

## M4E exact-head CI green checkpoint — 2026-12-06

- Rust Fast CI run #244 (47738507181) completed success on exact candidate SHA cf2a153268ec139b05e714a2f5b2e9c14e6ec5ee; job 146364058174 success.
- Verified all workflow gates: panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory; post-job cleanup also passed. Test suites report 17 + 43 + 74 + 10 + 4 + 2 + 7 = 157 passed, 0 failed. No workflow artifacts were produced.
- This exact-head pass covers the integration chain through V103 adapter, Core signer/transport, resolver, parser, playback selection, per-stream protected KeyMaterial/Spade derivation and diagnostics; it also verifies the dynamic MultiV5 content_type map key. The diagnostic assertion correctly accounts for the resolver's final stage=complete row.
- The candidate's previous root failure was corrected and CI is green, so same_root_failure_streak resets to 0. Cumulative root_attempt_count remains 91, strategy_switch_count 4, infra_failure_count 1, last deep-replan marker100 / next threshold150.
- M4E remains open: add an end-to-end V103 fallback API integration case (ByteVC2-only primary -> bounded signed-query-preserving H264 fallback), expand terminal response coverage as needed, and ensure parity-cli verifies M1/M2/M3/M4. Then recheck all PM-PLAYBACK-023/024/025 and applicable KEEP/allowed-path/MIT-only evidence. Independent AUDITOR and REVIEWER remain mandatory; no self-audit, merge or release.

## M4E V103 fallback and CLI verification candidate — 2026-12-06

- New candidate commit 8f9df3cacb1aeb7a3eaa7ccfbd1a02159c594331 (parent cf2a153268ec139b05e714a2f5b2e9c14e6ec5ee).
- Added m4e_fallback_chain to the Core V103 transport tests: two VideoTab endpoint 404s, SingleV5 primary with a ByteVC2-only model and fallback_api, then a synthetic H264 fallback response. Assertions cover SingleV5 as the selected route, fallback_used, request budget/count, H264 fallback stream, no KeyMaterial on clear fallback, no Spade derivation for a clear stream, first fallback variant preserving the original signature query while adding codec_type=1 and force_codec=h264, and that the pre-signed fallback does not use the V5 signer (3 signer inputs for 4 HTTP requests).
- Added checked-in parity CLI tests for verify_m2 and verify_m3 alongside existing verify_m1/verify_m4 fixture tests. This ensures cargo test invokes all four parity verifiers and therefore covers applicable M1–M4 CLI fixture verification in CI.
- Rust Fast CI is expected to trigger on the exact new PR head. No conclusion yet. Need poll exact head, inspect rustfmt/Clippy/build/tests/licenses. Candidate stays in developer branch; PR #4 remains draft/open/unmerged.
- Counters remain root_attempt_count=91, same_root_failure_streak=0, strategy_switch_count=4, infra_failure_count=1; deep-replan marker100 / next150. The previous exact-head green is cf2a153 (#244, 157 tests); it does not certify the new fallback/CLI code.

## M4E formatting correction after candidate #245 — 2026-12-06

- Exact Rust Fast CI run #245 (47738716345), head 8f9df3cacb1aeb7a3eaa7ccfbd1a02159c594331, completed failure at Format only. Exact diff was: collapse the fallback_complete predicate to one line; remove the extra blank line before closing the transport test module; remove one extra blank line before the new M2 verifier unit test in parity-cli. No compile/test failure was observed because dependent steps were skipped.
- This is one new formatting root after #244 green: root_attempt_count=92, same_root_failure_streak=1, strategy_switch_count=4, infra_failure_count=1; marker100 / next150 preserved.
- Corrective commit 3e1b8a073959019c3d47f365c143ec8adafc62d4 (parent 8f9df3cacb1aeb7a3eaa7ccfbd1a02159c594331) applies the three exact rustfmt changes. It does not alter behavior.
- Added fallback integration + explicit verify-m2/verify-m3 CLI tests are retained. Poll exact-head CI for 3e1b8a073959019c3d47f365c143ec8adafc62d4 and inspect all checks; previous #244 pass is not valid for this candidate.

## M4E fallback/CLI exact-head CI green — 2026-12-06

- Rust Fast CI run #246 (47738896750) completed success on exact head SHA 3e1b8a073959019c3d47f365c143ec8adafc62d4; job 146365269572 success.
- Every required workflow step passed: panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory; post-job cleanup passed. Test output: 17 + 44 + 74 + 10 + 4 + 4 + 7 = 160 passed, zero failed. The newly added fallback integration and parity CLI M2/M3 verifier tests were included in the passing test suites. No Actions artifact was emitted.
- Failure root from #245 was formatting only and is now closed by exact-head success. Monotonic counters remain root_attempt_count=92, same_root_failure_streak=0, strategy_switch_count=4, infra_failure_count=1, marker100 / next150.
- M4E remains open: concrete V103 terminal-status integration coverage (401/429/5xx must not downgrade), all route × response/error evidence, and full PM-PLAYBACK-023/024/025 reconciliation. The integration and verifier tests passing does not itself mean M4 is accepted. Continue DEVELOPER work; independent AUDITOR then REVIEWER required, no merge or release.

## M4E V103 terminal HTTP status test checkpoint — 2026-12-06

- New code candidate 68f1a01d7da6d914982414ef57ecaf4cca7df814 (parent 3e1b8a073959019c3d47f365c143ec8adafc62d4). Added `v103_terminal_http_statuses_do_not_downgrade_routes`, iterating 401/403→Authentication, 429→RateLimited, 500/503→Server. Each case builds the concrete V103 protocol + Core V103 signer/bounded transport + scripted RoundTripper + real PlaybackResolver; assertions verify terminal route failure, one HTTP request only, one V5 signing call, no selected route and no fallback/downgrade.
- Existing generic resolver tests already exercise auth/rate/server terminal handling; this new concrete V103-level test closes the adapter mapping gap. Exact candidate CI lookup has not yet returned a run; check branch Actions list and exact SHA runs. No green claim is made for this candidate.
- Current counters remain root_attempt_count=92, same_root_failure_streak=0, strategy_switch_count=4, infra_failure_count=1, deep marker100 / next150. PR #4 remains draft/open/unmerged.

## M4E terminal-status test rustfmt checkpoint — 2026-12-06

- Exact Rust Fast CI run #247 (47739065617), head 68f1a01d7da6d914982414ef57ecaf4cca7df814, failed at Format only. Diff consisted of: compacting the one-element scripted response queue, matching rustfmt's selected_route assert argument layout, and removing the extra final blank line. No Clippy/Build/Test was executed.
- Counter update: root_attempt_count=93, same_root_failure_streak=1, strategy_switch_count=4, infra_failure_count=1; deep marker100 / next150 unchanged. This was one new formatting failure after #246 exact-head green.
- Corrective commit 43ff3a06ec791ddd3341407b2164a11f7b80e05d (parent 68f1a01d7da6d914982414ef57ecaf4cca7df814) applies the exact three rustfmt changes only. Exact-head CI for this candidate is pending.
- The concrete test covers 401/403 Authentication, 429 RateLimited, 500/503 Server and asserts a single GET + single V5 signature, selected_route=None and no fallback. Keep PR #4 draft/open; no audit or merge.

## M4E terminal HTTP status exact-head CI green — 2026-12-06

- Rust Fast CI run #248 (47739148489) completed success on exact SHA 43ff3a06ec791ddd3341407b2164a11f7b80e05d; job 146366084629 success.
- Verified every gate: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory; post-job cleanup success. Test output: 17 + 45 + 74 + 10 + 4 + 4 + 7 = 161 passed, zero failed. Terminal 401/403/429/500/503 concrete V103 integration test is included and passed. No artifacts emitted.
- Failure #247 was rustfmt-only and is closed by #248 exact-head success. Counters remain root_attempt_count=93, same_root_failure_streak=0, strategy_switch_count=4, infra_failure_count=1; marker100 / next150.
- M4E still has remaining work: reconcile all Go identity cache edge cases against Rust (including invalid TTL/identity and waiter cancellation tests), compare all playback-specific KEEP rows and source contract, and complete exact M4 CLI evidence. After developer gaps close, hand off to independent AUDITOR, then REVIEWER; no merge/release while AUD-M0-002 is open.

## M4 identity cache parity tests added — 2026-12-06

- New candidate commit b59e82eaf8b46d133a077f76ae60a3301ad9b9b1 (parent 43ff3a06ec791ddd3341407b2164a11f7b80e05d).
- Added `rejects_invalid_ttl_and_identity_values` matching Go `TestPlaybackIdentityCacheRejectsInvalidTTLAndIdentity`: zero and >24h TTL are rejected, exactly MAX_TTL is accepted, invalid refreshed identity is rejected and never cached.
- Added `waiter_cancellation_does_not_abort_shared_refresh` matching Go's single-flight waiter cancellation behavior: a waiter is canceled while a shared refresh is in flight, the shared flight cancellation token remains live, no second refresh runs, and the owner subsequently publishes the valid identity.
- Exact candidate CI is pending lookup; do not reuse #248 without exact head. Previous exact-head #248 passed 161 tests on SHA 43ff3a06ec791ddd3341407b2164a11f7b80e05d.
- Counters remain root_attempt_count=93, same_root_failure_streak=0, strategy_switch_count=4, infra_failure_count=1; marker100/next150. PR #4 remains open/draft/unmerged.

## M4 identity cache parity rustfmt correction — 2026-12-06

- Exact Rust Fast CI run #249 (47739360532), SHA b59e82eaf8b46d133a077f76ae60a3301ad9b9b1, failed at Format only. Diff covered import ordering, waiter test signature layout, the owner get closure wrapping, the waiter channel send layout and the trailing blank line. Clippy/Build/Test were skipped; no behavior failure was observed.
- Monotonic counters: root_attempt_count=94, same_root_failure_streak=1, strategy_switch_count=4, infra_failure_count=1, deep marker100 / next150.
- Corrective commit 8f5c078714962299d077de660da82483cec81175 (parent b59e82eaf8b46d133a077f76ae60a3301ad9b9b1) applies the exact rustfmt output only. Exact-head CI is pending.
- The new identity tests cover Go Core invalid TTL/identity and cancellable waiter semantics; do not claim validated until this SHA's tests run successfully.

## M4 identity cache parity exact-head CI green — 2026-12-06

- Rust Fast CI run #250 (47739469254) completed success on exact candidate SHA 8f5c078714962299d077de660da82483cec81175; job 146367085739 success.
- Verified all workflow gates: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory. Test suites: 17 + 47 + 74 + 10 + 4 + 4 + 7 = 163 passed, zero failed. This includes rejects_invalid_ttl_and_identity_values and waiter_cancellation_does_not_abort_shared_refresh (both passed), parity-cli M1/M2/M3/M4 fixture verifier tests and CLI integration tests. Artifact count: 0.
- The Format-only failure #249 is closed by this exact-head pass. Cumulative counters remain root_attempt_count=94, same_root_failure_streak=0, strategy_switch_count=4, infra_failure_count=1; marker100 / next150.
- Current M4 implementation now includes end-to-end primary route, ByteVC2 fallback, terminal HTTP status handling, dynamic content-type map-key regression, and Go identity-cache TTL/validation/waiter-cancellation regressions. Remaining DEVELOPER work: complete exact field/JSON and route/error matrix reconciliation for PM-PLAYBACK-023, key lifecycle and identity KEEP rows PM-PLAYBACK-024/025, and verify parity-cli M4 fixture evidence. M3 final acceptance remains PENDING until the separately required independent auditor/reviewer act; no fabricated M3 PASS.
- PR #4 remains open/draft/unmerged. Only after M4 evidence is complete may this candidate be handed to independent AUDITOR, followed by independent REVIEWER. AUD-M0-002 blocks Release.

## M4 PM-PLAYBACK-023 JSON KEEP regression — 2026-12-06

- New exact candidate commit 1c50d8a9e67852f322351a1757afb0d1d609a9b0 (parent 8f5c078714962299d077de660da82483cec81175). Added `playback_models_preserve_go_json_tags_and_internal_exclusions` in core-playback tests.
- The regression asserts Go-compatible independent JSON behavior for PlaybackStreamCandidate, PlaybackCandidate, PlaybackStream and Playback: protected is always emitted even when false; omitempty string/numeric/false fields are absent; Playback keeps required episode_id and streams (including empty streams); candidate empty streams are omitted; fallback_api and per-stream key_material are excluded; encoded DRM material is absent from JSON and Debug; media URLs remain in JSON as required by Go tags but are redacted from Debug.
- Go baseline remains `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`; PM-PLAYBACK-023 is an explicit KEEP requirement in main PARITY_MATRIX.md. Existing M3 final independent PASS row is already present append-only in the M4 branch's PARITY_ACCEPTANCE.md (blob `8e26fb4ee1b4d0bab0c4fb5ddc4e0ef8efd21d37`); do not create a duplicate or retain the stale claim that M3 acceptance is pending.
- Exact Rust Fast CI run #251 `47739877911`, head SHA `1c50d8a9e67852f322351a1757afb0d1d609a9b0`, job `146368397282`, is in progress. No conclusion is claimed yet. Previous #250 success on parent SHA 8f5c is not a pass for this candidate.
- Counters remain root_attempt_count=94, strategy_switch_count=4, infra_failure_count=1, same_root_failure_streak=0, deep-replan marker100/next150. PR #4 remains draft/open/unmerged.

## M4 PM-PLAYBACK-023 JSON contract rustfmt correction — 2026-12-06

- Exact Rust Fast CI run #251 (47739877911), head 1c50d8a9e67852f322351a1757afb0d1d609a9b0, completed failure at Format only. All setup and release-policy steps passed; Clippy/Build/Test/license were skipped. The exact diff was rustfmt wrapping of long `is_some_and` assertions checking optional-field omission and `key_material`/`fallback_api` exclusions.
- This is one new root failure after #250 green: root_attempt_count=95, same_root_failure_streak=1, strategy_switch_count=4, infra_failure_count=1; deep-replan marker100 / next150 unchanged.
- Corrective commit 84825ee89e6dabb65301bf02915b6d6546736371 (parent 1c50d8a9e67852f322351a1757afb0d1d609a9b0) applies those exact rustfmt changes only. The PM-PLAYBACK-023 field-level serialization assertions remain intact.
- Exact-head CI is pending for 84825ee89e6dabb65301bf02915b6d6546736371; prior #250 pass on parent does not validate this correction. PR #4 remains open/draft/unmerged.

## M4 PM-PLAYBACK-023 JSON contract exact-head CI green — 2026-12-06

- Rust Fast CI run #252 (47740023116) completed success on exact SHA 84825ee89e6dabb65301bf02915b6d6546736371; job 146368397282 success.
- All workflow gates passed: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory; cleanup passed. Test suites 17 + 48 + 74 + 10 + 4 + 4 + 7 = 164 passed, 0 failed. Artifact count 0.
- The PM-PLAYBACK-023 DTO JSON regression now passes. It verifies PlaybackStreamCandidate / PlaybackCandidate / PlaybackStream / Playback field serialization against Go: required Protected even false, required Playback episode_id and streams (including empty streams), omission semantics for optional fields, fallback_api exclusion, key_material exclusion, encoded key material absent from JSON/Debug, and media URL included in JSON but redacted from Debug.
- The Format-only failure #251 is closed by this exact-head success. Cumulative counters root_attempt_count=95, same_root_failure_streak=0, strategy_switch_count=4, infra_failure_count=1, deep-replan marker100 / next150.
- Current M4 code has concrete V103 primary/fallback/terminal status integration, M1-M4 parity CLI fixture tests, Go identity TTL/invalid identity/waiter cancellation parity tests, and the DTO JSON contract test. Remaining gates are a source-mapped route/error/response matrix closure plus PM-PLAYBACK-024/030 protected key lifecycle and PM-IDENTITY-025 full cache/rotation KEEP audit. Independent M4 AUDITOR and REVIEWER still required; PR #4 remains draft/open/unmerged.

## M4 PM-PLAYBACK-024/030 explicit DRM accessor regression — 2026-12-06

- Candidate `e9a975b981f2e15c71b9888af1307611dc8c469d` added `drm_sensitive_accessors_are_explicit_and_formatters_redact`: verifies KeyMaterial.is_zero/encoded, default-zero semantics, exact Display/Debug redaction, DerivedKey.hex/version explicit copies, and Display/Debug redaction of both derived values using the checked-in Dynamic/DASH fixture.
- Exact Rust Fast CI run #253 (`47740584794`) on `e9a975b981f2e15c71b9888af1307611dc8c469d` failed at Format only. The three formatter differences were exact layout of the KeyMaterial Debug assertion and the Display/Debug assertions for DerivedKey. Clippy, Build and Test were skipped.
- This is one new root attempt after #252 green: root_attempt_count=96, same_root_failure_streak=1, strategy_switch_count=4, infra_failure_count=1; deep-replan marker100 / next150 unchanged.
- Corrective commit `272544ae572dd0abc53593d333bffdeb932503a6` (parent `e9a975b981f2e15c71b9888af1307611dc8c469d`) applies only those rustfmt assertion layout changes; the test and protected-key logic are unchanged.
- Exact-head Rust Fast CI for `272544ae572dd0abc53593d333bffdeb932503a6` is pending; previous #252 green does not certify this commit. PR #4 stays draft/open/unmerged.
