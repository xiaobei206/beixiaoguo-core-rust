# M2-PROTOCOL-DEVICE-SIGN-001 — Independent AUDITOR report #6

- Role: **AUDITOR**; read-only audit of exact candidate SHA. No production code or test files were changed.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Live `main` HEAD and candidate base: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate code SHA: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- PR #2: open, draft, unmerged; base SHA equals live `main`; PR head equals candidate SHA.
- GitHub compare from live main to candidate: 17 commits ahead / 0 behind. Exactly five changed paths:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`
  All are within the state-authorized M2 paths (`crates/core-protocol/**`, `crates/parity-cli/**`, `fixtures/m2/**`); no shared-write path or unrelated crate was changed.
- Relative to the prior audited candidate `859536daa0c48899ba9319ff8a72d5cfac17d3ba`, the current candidate is 3 commits ahead / 0 behind; that delta touches only `signing.rs` and `fixtures/m2/signing_vectors.json`.

## AUD-M2-010 — VERIFIED_FIXED

The prior Reviewer finding was that Rust route classification compared the raw escaped URL path while the pinned Go Core uses decoded `url.URL.Path`. The compatibility baseline was independently checked at Go Core code/test checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`, `v103_signer.go` blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`. The Go signer parses the URL, dispatches on decoded `u.Path`, and uses `u.EscapedPath()` for signing input.

At candidate SHA `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`:

- `decode_url_path` accepts valid `%HH` sequences, rejects malformed/incomplete escapes and decoded non-UTF-8, and performs exactly one decoding pass.
- A literal `+` remains a path plus; query-style plus-to-space decoding is not applied to paths.
- `parse_signing_url` rejects malformed path escapes while leaving `ParsedHttpUrl.path` in its original escaped representation.
- `classify_signing_family` uses the decoded path for allowlisted route matching and numeric person/danmaku ID validation. The existing strict method and endpoint allowlists remain unchanged; this does not broaden signable routes.
- `same_target` compares the original escaped path and authority, so decoding for route interpretation does not rewrite the outgoing/signature target.
- The regression test `percent_escaped_path_matches_go_decoded_route_without_rewriting_target` verifies literal `v1` and escaped `v%31` classify identically, the escaped request target is retained (and is not treated as identical to the literal target), and `%2531` is not recursively decoded.
- `rejects_malformed_percent_escapes_in_route_paths` rejects malformed/truncated escapes. The numeric-route regression covers percent-escaped numeric IDs and rejects encoded slashes that would violate the numeric ID shape.
- `fixtures/m2/signing_vectors.json` contains synthetic escaped-path, malformed-path, person-ID and danmaku-ID vectors. `verify_m2` reads this actual file, checks timestamp validity and route-family expectations; the exact-head CI ran the checked-in fixture verifier.

The path behavior now matches the pinned Go observable contract for supported ASCII routes. No broader endpoint allowlist or KEEP change was found.

## Recheck of M2 candidate and previous findings

- Re-read the current M2 production sources, tests and fixture at the candidate SHA. The Go-compatible device query escaping keeps spaces as `+` and literal plus as `%2B`.
- Current signing validation decodes query keys/values once, rejects malformed components, enforces the Legacy/SignV3 terminal `ts` then `_rticket` pair, and enforces PlaybackV5's minimum two components, exactly one positive `_rticket`, and no `ts`.
- The candidate retains strict uppercase method dispatch, decoded ShortRank pair counting, the explicit signing route allowlist, HTTPS-only signer/transport boundaries, request-body and redirect hard ceilings, and bounded Fake Transport tests. The previously reported AUD-M2-001 through AUD-M2-009 repairs remain present in the current source and regression suite.
- The current M2 fixture verifier covers registration-response parsing, typed rejection classification, transport defaults, timestamp validation and route-family classification. This is fixture-backed validation rather than a hard-coded PASS.
- No KEEP row was deleted, skipped, downgraded or reclassified. No new third-party dependency, Cargo manifest/lockfile change, workflow change, or license-file change appears in the candidate diff.
- No live credentials, real device IDs, private signing keys or real DRM key material were found in the inspected M2 fixture. No `lvguo-core` source was accessed. Go Core was used only as the authorized business compatibility baseline.

## Exact-head CI

Rust Fast CI run [47690038536](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47690038536):
- Event: `pull_request`; status/conclusion: `completed / success`.
- Run `head_sha`: `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`, exactly equal to candidate branch and PR #2 head.
- Required job `146210165617`: completed/success.
- Verified steps: release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks all completed/success. The M0-only seed-report step was skipped as expected.
- Test log totals: core-model 17 passed; core-protocol 35 passed; parity-cli unit 1 passed; CLI integration 5 passed — 58 total, 0 failed.
- The core-protocol log includes the escaped-path, malformed-escape, numeric route-shape and checked-in M2 fixture tests. CLI tests verify the default and explicit M1/M2 fixture directories. cargo-deny reports advisories, bans, licenses and sources all OK.

CI proves automated build/test and synthetic/Fake Transport behavior only. It does not prove live-upstream compatibility or physical-device behavior. No local build is claimed.

## Findings and disposition

- P0: 0.
- P1: 0.
- M2-scoped open P2: 0.
- `AUD-M2-010`: **VERIFIED_FIXED** on exact candidate SHA `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`.
- `AUD-M2-001` through `AUD-M2-009`: prior fixes remain present in the current candidate and their prior independent evidence is retained.
- Global `AUD-M0-002`: **OPEN_RELEASE_GATE** (P2). Source-rights/re-licensing review remains mandatory before any public Release; this M2 audit does not clear it.

**AUDIT PASS — PENDING INDEPENDENT REVIEWER.** This report is not Reviewer approval, M2 acceptance, PR merge authorization, Tag or Release authorization. Keep PR #2 open/draft/unmerged until the separate REVIEWER independently checks this exact report, live refs, candidate diff and exact-head CI.
