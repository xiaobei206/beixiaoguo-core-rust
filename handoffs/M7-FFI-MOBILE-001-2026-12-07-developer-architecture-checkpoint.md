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
