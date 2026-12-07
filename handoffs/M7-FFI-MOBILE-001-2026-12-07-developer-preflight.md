# M7 developer preflight checkpoint — 2026-12-07

Status: PREFLIGHT_COMPLETE_IMPLEMENTATION_PENDING  
Role: DEVELOPER (continues)  
Work item: M7-FFI-MOBILE-001  
Failure group: M7-FFI-MOBILE-001

## Verified live GitHub facts

- `main` HEAD: `94bfada8ee78ce58521bb6b51f028b1546f7f006`.
- `rotator-state` HEAD before this checkpoint: `22afe994f31f7ce4537d50c98c70715b5f721108`.
- Active M7 branch `rotator/m7-ffi-mobile-bindings-20261207` HEAD: `94bfada8ee78ce58521bb6b51f028b1546f7f006`, exactly equal to the freshly verified main base. No M7 implementation commit exists yet.
- Open PR search for this repository returned zero open PRs. The M7 PR is correctly not created before a complete candidate.
- Remote refs: `main`, `rotator-state`, `rotator/m6-runtime-rpc-20261207`, `rotator/m7-ffi-mobile-bindings-20261207`.
- M6 PR #6 is closed/merged; merge SHA `cc506ea971d3c4599c87c7f04a8f02de94a52d37`; final PR head / retained branch head `c47dcfcb69d797f5c500ba37d1742d05f85f89cf`. The Git tree for the final PR head and merge commit is identical (`52bd414079f80fdf923a65fe1f37d935bfe790d2)). Its remote ref is historical/retired and `CLEANUP_DEFERRED`; it does not count as an active Milestone and does not block M7. The compare endpoint's commit-ancestry divergence reflects the squash merge, not an unmerged M6 PR.
- No branch deletion, force update, PR mutation, or main write was attempted.

## Revalidated main baselines

| Path | Blob SHA |
|---|---|
| `docs/ROTATOR_AUTOMATION_POLICY.md` | `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea` |
| `AGENTS.md` | `6c92e2aff221f6f142d807a58de44d1833a7491f` |
| `docs/ROADMAP.md` | `f253016efb6e9f028188d860b87def78e515cfff` |
| `docs/PARITY_MATRIX.md` | `27354bd84ee3c1fc9a62dee9c90d01c86593638d` |
| `docs/PARITY_ACCEPTANCE.md` | `4c3d2010d8d6b95764999b5d32b0f8bd0b1960ea` |
| `docs/GO_API_INVENTORY.md` | `58e26b15fdb83646de5e5ec8e93308cdef5e3dfc` |
| `.github/workflows/mobile-bindings-ci.yml` | `91c8ac7f2a485ad2ac72aa8c9eddc73bba7c9e03` |
| Root `Cargo.toml` | `b1b9f7826959ab0d9ff332534c0f1996397667d5` |

## M7 implementation facts and risks

- Root `Cargo.toml` does not yet list `crates/core-ffi`; the `bindings/` tree is absent on main. The allowed M7 scope explicitly authorizes both.
- The current Mobile Bindings CI has one `ubuntu-latest` job. Its iOS XCFramework step is guarded by `runner.os == 'macOS'`, so that step cannot execute in the only job. M7 must split Android and iOS into platform-capable jobs and verify each artifact on the exact candidate SHA.
- Current `core-runtime` exposes bounded `Runtime`, generic `CoreRuntime<T: ManagedRoundTripper>`, operation execution/signing and typed SeriesBatch execution. It does not expose a ready-made Go-compatible mobile `Client` façade. Protocol request builders/parsers and playback contracts exist in the existing crates, but the FFI layer must map the complete mobile API surface from `docs/GO_API_INVENTORY.md` §5. Do not ship placeholder methods or return fabricated success for an unimplemented operation.
- Preserve PM-MOBILE-026/027/028 method and argument/return contracts on both platforms, and preserve the existing client/device/catalog/playback/danmaku KEEPs. In particular, no KeyMaterial may enter ordinary JSON, logs, diagnostics, or platform return objects.
- FFI must document and test pointer/length/UTF-8/alias/ownership/thread/reentrancy rules, reject invalid/closed handles, catch panics at every ABI boundary, and use only `bxg_free_string` for returned Rust-owned strings. Keep unsafe confined to `core-ffi` with a justified local lint exception; preserve workspace `unsafe_code = "deny"` and release `panic = "unwind"`.
- M7 also requires version/update-manifest validation (platform, ABI, length and SHA-256), cbindgen/header verification, Android AAR build/smoke, iOS 15.0 XCFramework build/smoke, versioned synthetic fixtures/provenance and `parity-cli verify-m7`.
- Local `cargo`, `rustc`, and `rustfmt` are unavailable in this execution environment. No local Rust preflight is claimed; the policy permits CI-only verification when recorded honestly.

## Candidate and evidence status

- No M7 source files have been changed or committed.
- No M7 PR exists; no candidate SHA, CI run, audit report or Reviewer decision exists.
- No acceptance row is marked passed. No merge or Release is authorized.
- Historical counters are unchanged: `root_attempt_count=136`, `strategy_switch_count=13`, `infra_failure_count=1`, `same_root_failure_streak=1`.

## Next DEVELOPER batch

Complete the whole M7 work item on the existing M7 branch as one candidate: implement the real C ABI and all mobile operation mappings within the authorized `core-ffi`/bindings scope; generate and verify the public C header; add Swift and Kotlin wrappers with contract parity; implement manifest/version/ABI/hash validation; split the Mobile Bindings workflow into real Android and macOS jobs; add non-empty M7 fixtures with per-file provenance and `verify-m7`; append a pending (not passed) M7 acceptance evidence row; complete static path/license/source/safety review; then atomically create one candidate commit and one Draft PR. Verify Rust Fast CI and both platform artifact jobs against the exact final PR head before handing the complete diff to the independent AUDITOR.

The next role remains DEVELOPER. This checkpoint is research/status persistence only, not a code candidate or milestone completion.
