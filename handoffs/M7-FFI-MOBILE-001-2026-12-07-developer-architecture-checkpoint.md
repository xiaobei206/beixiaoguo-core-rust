# M7 developer architecture checkpoint — 2026-12-07

Status: IMPLEMENTATION_PENDING; DEVELOPER remains the active role.  
Work item: `M7-FFI-MOBILE-001`  
Branch: `rotator/m7-ffi-mobile-bindings-20261207`  
Verified base/head: `94bfada8ee78ce58521bb6b51f028b1546f7f006`  
Open M7 PR: none. No candidate code or acceptance result exists.

## Findings established from the pinned main tree

The mobile API inventory in `docs/GO_API_INVENTORY.md` §5 defines 30 public façade methods under PM-MOBILE-026/027/028. The corresponding KEEP rows require identical compatible Android and iOS method/JSON contracts.

The Rust repository already has useful implementation building blocks:
- `core-model` provides the device, profile, catalog and resource-limit models.
- `core-protocol` provides real catalog request builders and bounded response parsers, timed-comment parsing, device request/response contracts, a host-injected `SignatureBackend`, and bounded `RoundTripper`/HTTP transport contracts.
- `core-runtime` provides bounded operation lifecycle and a typed SeriesBatch executor. SeriesBatch deliberately requires a host-provided `SeriesBatchDeviceLifecycleHost`; the host owns persistent identity state and lifecycle scheduling.
- `core-playback` provides V103 playback response parsing, playback validation/selection, diagnostics data structures, per-stream key isolation and explicit derived-key accessors.

But the current Rust crates do not provide a general Go-compatible mobile `Client` façade. In particular, the playback crate has no complete V103 request-route/attempt/fallback orchestrator, and the mobile layer has no standalone EnsureActiveDevice/ResetProfile/ReplaceDeviceProfile façade. These API methods cannot be implemented honestly by merely exporting symbols or forwarding arbitrary method names to a callback.

The transport and signing algorithms are intentionally injected boundaries. The intended binding design must connect real platform network and signing adapters to `RoundTripper` and `SignatureBackend`, while keeping actual operation orchestration, validation, parsing and JSON contracts in Rust. A host callback that simply fabricates the final operation JSON would not satisfy the M7 acceptance contract.

The existing `.github/workflows/mobile-bindings-ci.yml` has only an `ubuntu-latest` job; the iOS XCFramework step is conditional on `runner.os == 'macOS'` and therefore cannot run in that job. The exact authorized workflow must be split into Android/Linux and iOS/macOS build jobs.

Local `cargo`, `rustc` and `rustfmt` are unavailable in this execution environment. This remains CI-only verification; no local Rust validation is claimed.

## Next implementation batch

Continue on the existing single M7 branch, without a new slice branch or interim product commit. Implement real Rust endpoint execution for every method in inventory §5, including device lifecycle, SeriesBatch and ResolvePlayback. Add the stable C ABI with a narrow documented unsafe boundary, panic containment, safe opaque-handle validation, a single `bxg_free_string` allocator, and explicit pointer/length/UTF-8/ownership/thread/reentrancy/cancel/close rules. Bind real host transport/signature adapters. Generate and audit the public C header and exported symbols.

Expose the exact same compatible public method/JSON contract through Kotlin/Android and Swift/iOS 15.0 wrappers. Add version/update-manifest validation, meaningful synthetic fixtures with per-file provenance, and a non-vacuous `parity-cli verify-m7`. Split Mobile Bindings CI so the Android AAR and iOS 15.0 XCFramework builds actually execute on capable runners, each with smoke evidence. Keep all KEEPs unchanged and retain AUD-M6-007 as an M8 follow-up.

Do not create the M7 PR until this full batch, its static/license/source checks and required evidence are complete. Then create one candidate commit and one Draft PR; verify exact-head Rust Fast CI and both platform jobs, and hand off to the independent AUDITOR. No self-audit, merge, tag or Release is authorized.

## Non-claims

No M7 implementation, candidate SHA, CI run, Android AAR, iOS XCFramework, smoke test, audit, review, merge or Release has been completed in this checkpoint. Historical counters remain unchanged: root_attempt_count=136, strategy_switch_count=13, infra_failure_count=1, same_root_failure_streak=1.


## Live source revalidation correction — 2026-12-07

This append-only correction supersedes the earlier architecture paragraph in this checkpoint that said the Rust playback crate had no complete V103 route/attempt/fallback orchestrator. That statement is not true of the currently verified `main` tree.

### Verified reusable implementation (main SHA `94bfada8ee78ce58521bb6b51f028b1546f7f006`)

- `crates/core-playback/src/resolver.rs` (blob `12b6a50049b3fd18ffcebbaa746a5c434425005f`) exposes `PlaybackResolver`, route order, bounded attempts, terminal-error handling, fallback codec variants, request-budget accounting, optional playback-identity refresh, cancellation, response bounds, stream selection and diagnostics.
- `crates/core-playback/src/v103.rs` (blob `ccd1826a9402fc5fe496144534f87d49c8fae1ed`) exposes `V103PlaybackProtocol`, builds VideoTab, SingleV5, DynamicV5, MultiV5 and NoSceneMultiV5 requests, and uses an explicit injected legacy signer rather than claiming an absent signing algorithm.
- `crates/core-playback/src/v103_transport.rs` (blob `fc5560f822d9882ee84a855d1dafb645f965e0ea`) exposes `V103PlaybackTransport<T: RoundTripper, B: SignatureBackend>`, joining the V103 resolver transport boundary to the existing bounded HTTP/signing contracts.
- `crates/core-protocol/src/catalog.rs` (blob `5f9b4480533a51fbf35de1cb9efdc973eb7bee93`) already exposes builders/parsers for search, suggestions, cues, album, detail, SeriesBatch planning/chunks, seasons, recommendations, hot search, new releases, category front/landing, discover tab/cell, rank groups/rows, short rank, person/profile/works and short-filter.
- `crates/core-protocol/src/danmaku.rs` implements bounded cursor, request construction and response parsing; `crates/core-protocol/src/device.rs` provides the DeviceProtocol, V103 device routes, registration parser/encoder and transactional replacement contracts.
- `crates/core-runtime/src/lib.rs` provides CoreRuntime, bounded operation leases, execute/execute_signed, and the typed SeriesBatch path with a host-owned device lifecycle contract.

The mobile gap is therefore not a missing playback algorithm. It is the missing Go-compatible mobile Client that composes these already implemented components, concrete host adapters, persistent profile boundaries, and the C/JNI/Swift ABI. Do not rewrite or duplicate the playback resolver. Implement a mobile profile adapter for `PlaybackProfile` / `V103PlaybackProfile`, connect `V103PlaybackTransport` to the same host `RoundTripper` and `SignatureBackend`, then invoke the existing `PlaybackResolver::resolve`.

### §5 mobile façade operation map

All 30 existing Client methods remain required; no row is a placeholder:

| Façade method group | Existing Rust operation to compose |
|---|---|
| `SearchCatalog`, `SearchCatalogWithOptions` | `V103CatalogProtocol::build_search_request` + `parse_search_response`; normalize the two Go input shapes without changing JSON/null semantics. |
| `SearchSuggestions`, `SearchCues`, `HotSearch` | Corresponding build/parse pairs: search suggestions, cues, hot search. |
| `SeriesBatch` | Existing `CoreRuntime` typed SeriesBatch operation, shared operation budget, device lifecycle host, chunk/fallback logic and ordered result assembly. |
| `SeriesRecommendations`, `SeriesSeasons`, `GetSeriesDetail`, `CatalogAlbum` | Existing recommendations, seasons, detail and album builders/parsers. |
| `ShortRank`, `NewReleases` | Existing cursor decode/resolve, request builder, parser, page and cursor encoder. |
| `Person`, `PersonWorks` | Existing person profile/works request and parser; keep internal `NextCursor` excluded and encode the opaque bound cursor. |
| `ShortFilterPanel`, `ShortFilter` | Existing panel/request builders, selection normalization, cursor decode/encode and page builder. |
| `CatalogCategories`, `CatalogCategoryLanding` | Existing category front/landing builders, filter normalization, cursor validation and page parse. |
| `DiscoverCatalog` | Existing channel resolution, tab/cell requests, continuation cursor and page merge. |
| `CatalogRankGroups`, `CatalogRankRows` | Existing rank groups/rows builders and parsers with offset progression. |
| `ListDanmaku` | Existing bounded Danmaku options/cursor/request/parser; use series/episode-bound cursor and supplied start window. |
| `EnsureActiveDevice`, `ResetProfile`, `ReplaceDeviceProfile`, `ProfileJSON` | Compose existing DeviceProtocol/V103DeviceProtocol, RegistrationEnvelopeEncoder, ProfileStore/transactional replacement and the SeriesBatch lifecycle invariants; persist only the anonymous profile, never registration tokens or playback credentials. |
| `ResolvePlayback` | Existing PlaybackResolver + V103PlaybackProtocol + V103PlaybackTransport; keep KeyMaterial out of ordinary JSON/logs/diagnostics and expose only the explicitly allowed derived-key escape hatch. |
| `SetOperationTimeoutMillis`, `Cancel`, `Close` | One bounded client operation/lifecycle layer; timeout accepts only 1,000–300,000 ms; cancellation is per-client and close prevents admission, cancels/waits and drops in-memory identity. |

The exact public signatures and argument/return contracts remain bound to `docs/GO_API_INVENTORY.md` §5 at blob `58e26b15fdb83646de5e5ec8e93308cdef5e3dfc`. Host callbacks may provide bounded I/O, signing, registration-envelope encoding and app-private profile persistence; they must not manufacture final operation JSON or replace Rust request validation/parsing.

### ABI and platform implementation constraints

- Prefer opaque integer handles backed by a synchronized registry so a caller-supplied arbitrary handle is compared as a value, never dereferenced. Define thread/reentrancy and close/cancel behavior; never invoke a host callback while holding registry/profile locks.
- Catch unwind at every exported ABI entry. Keep unsafe operations in the narrow documented FFI module; validate all pointer/length/UTF-8/alias invariants before constructing slices. Use exactly one Rust-owned byte/string allocation contract and `bxg_free_string` for its matching deallocation. Document that foreign callers must free each returned buffer exactly once and may not pass arbitrary pointers to the deallocator.
- Bind the exact same 30-method contract from Kotlin/Android and Swift/iOS 15.0. Verify generated C declarations and exported symbols. Include package and smoke scripts rather than build-only placeholders.
- Strictly validate update-manifest version, ABI, platform, bounded artifact length and SHA-256 before accepting metadata. Keep dynamic loading/atomic replacement/crash rollback owned by the host as specified in AGENTS.md.
- Keep fixtures synthetic/de-identified with per-file provenance, a non-vacuous `parity-cli verify-m7`, and real Linux/Android AAR plus macOS/iOS 15.0 XCFramework jobs in the single authorized mobile-bindings workflow.

No implementation commit, candidate SHA, CI, audit or acceptance is created by this correction. Complete the entire M7 batch on the existing branch before creating its single candidate PR.
