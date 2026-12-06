# M3 Developer Handoff — progress 17

## Ownership and role

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Milestone/work item: `M3 / M3-PROTOCOL-API-PARITY-001`
- Role/mode: `DEVELOPER / BUILD`
- Main base SHA: `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`
- Candidate branch: `rotator/m3-catalog-api-parity-20261206`
- Candidate code SHA: `ae566879b0b219559be77d7112a451db539f1bcf`
- PR #3: https://github.com/xiaobei206/beixiaoguo-core-rust/pull/3 (open, draft)
- Pinned Go Core compatibility checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`
- Current main remains `a8c33445e645b8b7800a0fcfee1990ec6f7598e2`; this work is on the M3 PR branch and is not merged.

## Completed work in this slice

In addition to the previously completed search/suggestions/cues, series-seasons, recommendations and HotSearch protocol slices, this candidate adds the Go-backed album-detail endpoint:

- `POST /novel/player/album_detail/v1/`, using the exact JSON request shape (`album_id`, `biz_param.video_platform=3`, `need_video_detail_info=true`, `series_ids=[]`).
- Ordered device query parameters plus `ts` and `_rticket`; `Content-Type: application/json; charset=UTF-8`; uppercase MD5 body `x-ss-stub`.
- `CatalogAlbum`/season DTOs matching the Go JSON contract, including always-serialized zero `cover_expires_at`, zero-count fallback, ordered first-ID-wins season deduplication, bounded metadata and HTTP(S) URL validation.
- Parser accepts `album_data` as an object or JSON-encoded object string, and falls back from `series_list` to `video_list` only when the former is absent or null.
- Synthetic, non-sensitive Golden fixtures:
  - `fixtures/m3/catalog_album_response.json`
  - `fixtures/m3/catalog_album_expected.json`
  - `fixtures/m3/catalog_album_fallback_response.json`
- Added request/parser boundary tests, bounded Fake RoundTripper coverage, `verify-m3` fixture verification and the POST route's Legacy signing-family regression test.
- Updated PR #3 body with the new implemented scope and exact CI result.

Go baseline evidence was inspected directly at the pinned SHA:
- `catalog_album.go` blob `8682d91ba0fe9bb04321227309711202d94cf4bd`
- `catalog_album_v103.go` blob `dc39eacc1ffac761af64bf262b1f80cb15141640`
- `v103_signer.go` confirms the album POST signing route.
- Compatibility assumptions are tied to those source files; no lvguo-core implementation was read or copied.

## Commits on candidate branch

1. `065222d0b796ecf6760132fd32d857c1be42353d` — `feat(m3): add fixture-backed catalog album protocol`
2. `6738eaf7c96e7b50be938fca68471f6aef624b75` — `style(m3): apply rustfmt to album protocol slice`
3. `f1ee76a979b4c0e16a1fe00ee2ba34953addd97e` — `fix(m3): assert album ID in POST body, not query`
4. `ae566879b0b219559be77d7112a451db539f1bcf` — `test(m3): assert Go install query key iid`

The last two test corrections are deliberate contract assertions: the Go album builder places `album_id` in the POST body, not the URL query; the Go device query uses `iid`, not `install_id`.

## Exact CI evidence

Required workflow: Rust Fast CI. The latest run is tied to the exact candidate SHA:

- Run #47700388425: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47700388425
- Event: `pull_request`
- `head_sha = ae566879b0b219559be77d7112a451db539f1bcf`
- Status/conclusion: `completed / success`
- Verified steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory checks.
- Workspace test counts: core-model 17; core-protocol 57; parity-cli unit 1; CLI integration 7; total 82 passed, 0 failed.
- This is candidate CI only; it is not M3 completion, an independent audit, reviewer approval, or post-merge CI.

Earlier failures are retained in the append-only ledger and were fixed:
- #47699978186 at `065222d...`: Format only; rustfmt layout differences. Resolved at `6738eaf...`.
- #47700140826 at `6738eaf...`: Test only; two assertions incorrectly expected album ID in the query. Resolved at `f1ee76a...`.
- #47700249291 at `f1ee76a...`: Test only; test expected `install_id` in the query rather than Go's `iid`. Resolved at `ae566879...`.
- No Actions or GitHub authorization fault occurred. These were normal technical failures.

## Counters

Preserve the cumulative ledger; do not reset it:
- `root_attempt_count = 42` (previous 39 plus three failed candidate CI attempts above)
- `strategy_switch_count = 1` (no single root cause reached three consecutive failures)
- `infra_failure_count = 1` (no new infrastructure failure)
- `same_root_failure_streak = 0` after the exact latest candidate CI passed
- `last_deep_replan_at_root_attempt_count = 0` (50-attempt deep-replan threshold not reached)

## Acceptance and audit status

- M3 technical acceptance: `PARTIAL`; only completed vertical slices are claimed.
- M3 audit: `NOT STARTED`; DEVELOPER must not self-audit.
- Reviewer: `NOT STARTED`; do not send to REVIEWER before the entire M3 KEEP scope and independent audit pass.
- M0 `AUD-M0-002` remains a separate mandatory pre-Release source-rights gate; it does not stop safe M3 development.
- MIT-only policy and every KEEP item remain in force. No license or KEEP downgrade was made.

## Next developer task

Continue in the current DEVELOPER/BUILD role. Implement the New Releases / public release-calendar slice next, grounded in pinned Go Core:
- `catalog_new_releases.go` blob `0475867765925f067d0239978b9a90830d958267`
- `catalog_extras_v103.go` blob `4262ab9e0e4059ac2d72fbb1319b1baa892f6038`
- `catalog_new_releases_test.go` blob `8650d804edf44de6a75c9652679b7d1a0aa5fe72`

Contract checkpoints: GET `/reading/user/subscribe/list/v1/`; query order and values for offset/date/session/calendar; string-or-number wire integers; bounded calendar dates/items/categories; released versus upcoming item extraction; `x-expires` cover expiry; next-offset/session validation; and the Go date-bound opaque `nr1.` cursor (version, offset, session, date). Use only synthetic fixture data. M3 still has other uncovered KEEP work (discovery, categories, rank/short-rank, detail/batch, person/works, short filters and any remaining parity gaps); do not request an audit until every KEEP is completed.

Next role: `DEVELOPER`; next mode: `BUILD`.
