# M7 Developer handoff — M7-FFI-MOBILE-001

Date: 2026-12-07  
From: REVIEWER → DEVELOPER  
Status: READY_FOR_DEVELOPER

Start on `rotator/m7-ffi-mobile-bindings-20261207`, base and current HEAD `94bfada8ee78ce58521bb6b51f028b1546f7f006`. No PR exists; create only one PR after a complete candidate.

Work item scope: `crates/core-ffi/**`, `bindings/**`, `crates/parity-cli/**`, `fixtures/m7/**`, exact `.github/workflows/mobile-bindings-ci.yml`, and shared `Cargo.toml`, `Cargo.lock`, `docs/PARITY_ACCEPTANCE.md`. The workflow path is included because its current ubuntu-latest job guards iOS XCFramework build with runner.os == macOS, making it unreachable. Split into real Android/Linux and iOS/macOS jobs. Do not modify other workflows.

Baselines:
- Roadmap: `f253016efb6e9f028188d860b87def78e515cfff`
- Go API inventory: `58e26b15fdb83646de5e5ec8e93308cdef5e3dfc`
- Parity Matrix: `27354bd84ee3c1fc9a62dee9c90d01c86593638d`
- Acceptance Ledger: `4c3d2010d8d6b95764999b5d32b0f8bd0b1960ea`
- Root Cargo: `b1b9f7826959ab0d9ff332534c0f1996397667d5`
- Mobile Bindings CI: `91c8ac7f2a485ad2ac72aa8c9eddc73bba7c9e03`

Implement the C ABI, cbindgen/header, Android JNI/Kotlin and iOS Swift façades/SDK, verified version/update manifest, AAR, iOS 15.0 XCFramework and `parity-cli verify-m7`. Preserve PM-MOBILE-026/027/028 and every method signature in GO_API_INVENTORY §5 on both platforms. Preserve JSON/null/omitted/empty semantics, cursors, timeout, reset/cancel/close, playback diagnostics and no-KeyMaterial exposure. Keep all previous KEEPs: PM-CLIENT-001/002, PM-CATALOG-017, PM-DEVICE-004/005, PM-PLAYBACK-023/024/030 and PM-DANMAKU-022.

Prove FFI pointer/length/UTF-8 and alias safety, ownership, one `bxg_free_string` allocator, handle invalidation, concurrency/reentrancy, close/cancel and panic containment. No panic may unwind across C/JNI. Keep unsafe within a narrow, documented FFI boundary. Provide symbol/header/ABI checks, synthetic fixtures, AAR/XCFramework build and smoke evidence. Run exact-SHA Rust Fast CI and Mobile Bindings CI; inspect all jobs/steps/logs. Complete MIT-only provenance/license review; do not copy Go source/tests/fixtures or read lvguo-core GPL-3.0 sources.

Keep AUD-M6-007 as an M8 follow-up, not an M7 fix. Keep PM-FIXTURE-029 and AUD-M0-002 open. No Release is authorized. Complete all work on this one branch, then create one Draft PR and hand off to independent AUDITOR; do not self-audit or merge.
