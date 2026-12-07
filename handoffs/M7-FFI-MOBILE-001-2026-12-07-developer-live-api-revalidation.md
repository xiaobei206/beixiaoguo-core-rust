# M7 developer live API revalidation — 2026-12-07

Role: DEVELOPER (continues)  
Work item: `M7-FFI-MOBILE-001`  
Failure group: `M7-FFI-MOBILE-001`  
Branch: `rotator/m7-ffi-mobile-bindings-20261207`  
Verified base / branch HEAD: `94bfada8ee78ce58521bb6b51f028b1546f7f006`  
Current PR: none; create no PR until the complete candidate is ready.

## Live repository facts

- `main` HEAD: `94bfada8ee78ce58521bb6b51f028b1546f7f006`.
- `rotator-state` HEAD before this checkpoint: `ac44b8b3ae05d38f017152958a6ca735cb69e3bb`.
- Active M7 branch `rotator/m7-ffi-mobile-bindings-20261207` HEAD equals current `main`; it contains no implementation delta.
- Open PR inventory is empty.
- Remote branch inventory: permanent `main` and `rotator-state`; one unfinished active milestone branch (M7); historical `rotator/m6-runtime-rpc-20261207`.
- M6 PR #6 is closed/merged. Merge SHA: `cc506ea971d3c4599c87c7f04a8f02de94a52d37`; final PR head/retained branch SHA: `c47dcfcb69d797f5c500ba37d1742d05f85f89cf`. Its branch tree and merge tree are identical (`52bd414079f80fdf923a65fe1f37d935bfe790d2)). The old ref is retired; cleanup remains `CLEANUP_DEFERRED`, is not a prerequisite, and does not block M7.
- No M7 candidate SHA, PR, candidate CI, audit, or review exists.

## Revalidated policy and project baselines

| Source | Verified blob SHA |
|---|---|
| `docs/ROTATOR_AUTOMATION_POLICY.md` | `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea` |
| `AGENTS.md` | `6c92e2aff221f6f142d807a58de44d1833a7491f` |
| `docs/ROADMAP.md` | `f253016efb6e9f028188d860b87def78e515cfff` |
| `docs/PARITY_MATRIX.md` | `27354bd84ee3c1fc9a62dee9c90d01c86593638d` |
| `docs/PARITY_ACCEPTANCE.md` | `4c3d2010d8d6b95764999b5d32b0f8bd0b1960ea` |
| `docs/GO_API_INVENTORY.md` | `58e26b15fdb83646de5e5ec8e93308cdef5e3dfc` |
| Root `Cargo.toml` | `b1b9f7826959ab0d9ff332534c0f1996397667d5` |
| `.github/workflows/mobile-bindings-ci.yml` | `91c8ac7f2a485ad2ac72aa8c9eddc73bba7c9e03` |

The M7 authorized scope remains exactly: `crates/core-ffi/**`, `bindings/**`, `crates/parity-cli/**`, `fixtures/m7/**`, the single `.github/workflows/mobile-bindings-ci.yml`, and shared `Cargo.toml`, `Cargo.lock`, `docs/PARITY_ACCEPTANCE.md`. No other crate or workflow is authorized.

## Source-level API composition revalidation

The controlling mobile contract remains the 30 methods in `docs/GO_API_INVENTORY.md §5`, plus `NewClient`:

1. Catalog search: `SearchCatalog`, `SearchCatalogWithOptions`, `SearchSuggestions`, `SearchCues`, `HotSearch`.
2. Catalog series: `SeriesBatch`, `SeriesRecommendations`, `SeriesSeasons`, `GetSeriesDetail`, `CatalogAlbum`.
3. Paging/ranking: `ShortRank`, `NewReleases`, `CatalogRankGroups`, `CatalogRankRows`, `DiscoverCatalog`.
4. Person/filter/category: `Person`, `PersonWorks`, `ShortFilterPanel`, `ShortFilter`, `CatalogCategories`, `CatalogCategoryLanding`.
5. Timed comments: `ListDanmaku`.
6. Device/profile: `EnsureActiveDevice`, `ResetProfile`, `ReplaceDeviceProfile`, `ProfileJSON`.
7. Playback: `ResolvePlayback`.
8. Lifecycle: `SetOperationTimeoutMillis`, `Cancel`, `Close`.

The implementation must preserve the exact signatures, input normalization, result JSON, cursor binding and omitted/null/empty semantics for both Kotlin/Android and Swift/iOS. No API may be a stub, a fabricated success, or a host callback returning final operation JSON.

Verified reusable source components and blobs:

- `core-model`: DTOs, `DeviceProfile`, `DeviceDescriptor`, `CoreConfig` and stable errors. Relevant blobs: `core-model/src/device.rs` = `8f39d3eb299a10ea1c91dab44186663b2dc8c220`; `core-model/src/config.rs` = `745c989a5cb96e505920528c65d7e8c3d4ea8672`.
- `core-protocol/src/catalog.rs` = `5f9b4480533a51fbf35de1cb9efdc973eb7bee93`: real V103 request builders/parsers for search, suggestions, cues, albums, series detail/batch, seasons, recommendations, hot search, new releases, category front/landing, discover, rank, person/works, short-rank and short-filter. New-release parser returns page plus decoded offset/session state; short-rank has explicit bound cursor encode/decode. Continue inspecting method-specific page/cursor assembly rather than flattening these contracts.
- `core-protocol/src/danmaku.rs` = `a5cdd645003aab7226708824d492d2f03f73ea73`: series/episode-bound cursor resolve/encode/decode, bounded request builder and parser.
- `core-protocol/src/device.rs` = `58cec2f128cc7234eea7a3db4775e345e23a94f3`: `DeviceProtocol`, `V103DeviceProtocol`, registration-envelope encoder, response parsing, profile store and transactional/recovery primitives.
- `core-protocol/src/transport.rs` = `e8e180769cb777fb2f217e3a13c6eb4589ad8bca`: bounded `RoundTripper`, deadlines, cancellation, response/request limits, HTTP client and request budget.
- `core-protocol/src/signing.rs` = `285a1d11b4fd7cf205fad4402211cd77c4f4fbd3`: injected `SignatureBackend`, route-family validation, `V103Signer` and signed execution. Signing algorithm remains host-injected.
- `core-runtime/src/lib.rs` = `41f733b446af9d3d875d18e45908daa71d617937`: bounded `CoreRuntime`/operation lease, generic one-operation execute/execute_signed, and a typed SeriesBatch executor. SeriesBatch requires a host-owned `SeriesBatchDeviceLifecycleHost` for durable profile and lifecycle behavior; preserve its one non-resettable aggregate budget.
- Playback correction remains in force: `core-playback/src/resolver.rs` = `12b6a50049b3fd18ffcebbaa746a5c434425005f`, `v103.rs` = `ccd1826a9402fc5fe496144534f87d49c8fae1ed`, `v103_transport.rs` = `fc5560f822d9882ee84a855d1dafb645f965e0ea`. Reuse `PlaybackResolver + V103PlaybackProtocol + V103PlaybackTransport`; do not reimplement route order/attempt/fallback orchestration. Add a mobile profile adapter and host transport/signing integration. Ordinary JSON/logs/diagnostics must never expose `PlaybackKeyMaterial`.

## CI and local validation facts

- Fetching workflow runs for current `main` SHA `94bfada8ee78ce58521bb6b51f028b1546f7f006` returned no push or pull-request runs. This is not an M7 candidate CI result.
- The current mobile workflow has one `ubuntu-latest` job. Its iOS XCFramework step requires `runner.os == macOS`, so it is unreachable in that job. Split this exact authorized file into real Android/Linux and iOS/macOS jobs and verify the resulting artifacts.
- Local executables `cargo`, `rustc`, `rustfmt`, `cbindgen`, `cargo-deny`, `gradle`, and `xcodebuild` are absent. `swift`, `clang`, `javac`, `kotlinc`, and `git` are present. A `git ls-remote` attempt failed because this environment could not resolve github.com; the GitHub connector remains available. No local Rust formatting, Clippy, build, test, or verifier command is claimed.
- No workflow/CI failure occurred in this invocation; do not increment or reclassify historical failure counters.

## Remaining single-batch work

Complete the typed Rust client composition and all 30 operation mappings; profile persistence, registration/activation/heartbeat/recovery and reset/replace semantics; SeriesBatch shared-budget integration; ResolvePlayback integration and redaction; the narrow documented C ABI with opaque-handle registry, complete pointer/length/UTF-8/alias/ownership checks, panic containment and one `bxg_free_string`; generated header/symbol audit; matching Kotlin/JNI and Swift/iOS 15.0 wrappers; strict update-manifest version/ABI/platform/length/SHA-256 checks; provenance-backed fixtures and non-vacuous `parity-cli verify-m7`; Android AAR and iOS XCFramework package/smoke scripts; and the platform-capable mobile workflow split.

Retain `PM-MOBILE-026/027/028`, all prior KEEPs listed in ROTATOR_STATE, `AUD-M6-007` as an M8 follow-up (not an M7 change), `PM-FIXTURE-029` as a global fixture audit gate, and `AUD-M0-002` as a pre-public-Release rights gate.

## Result of this invocation

This was a source-backed live-state and API-composition revalidation only. No production code or tests were changed, no candidate commit or PR was created, and no M7 pass/CI/audit/review/merge/Release is claimed. The active role remains DEVELOPER; the M7 work item is still incomplete and the next invocation must continue implementation rather than repeat this research checkpoint.

Historical counters are preserved exactly: `root_attempt_count=136`, `strategy_switch_count=13`, `infra_failure_count=1`, `same_root_failure_streak=1`.
