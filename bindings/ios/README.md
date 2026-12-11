# iOS 15 Core binding

The Rust ABI is shipped in BeixiaoguoCore.xcframework; the Swift façade source is
in Sources/BeixiaoguoCore/Client.swift and is packaged by bindings/Package.swift.
Build from the repository root with:

    bindings/ios/build-xcframework.sh --ci

The generated XCFramework contains device arm64 and simulator arm64/x86_64
static libraries. The Swift target imports the shared ABI header through
BeixiaoguoCoreC. Link the generated XCFramework in the app target. Persist
ProfileJSON only in the app's encrypted/private storage, never in logs or
analytics.

Network-backed operations use the typed Rust catalog, device, danmaku and playback
protocols, with low-level HTTP exchange provided by the application's
`BeixiaoguoHostCallbacks`. Signing and registration-envelope callbacks are optional
overrides; when omitted, Rust's built-in V103 implementations are used. Without a
usable host exchange adapter, the Core reports a capability or adapter error rather
than fabricating a successful result.

## Protected MP4 playback proxy

The native host may explicitly opt into the loopback-only media proxy. It performs
bounded upstream Range reads and streams supported protected media through the
Rust CENC reader; media is not written to disk. URL-bound AES-128 keys are kept
in a cache bounded to 32 entries, stored in zeroizing buffers, and cleared on
client shutdown. Supported scope is ISO CENC AES-CTR `cenc` for implemented
classic MP4 and fragmented MP4 layouts. `cbcs/cens`, `seig` sample-group
overrides, constant-IV and other unsupported layouts are not claimed and fail
closed.

This binding does not claim playback verification with a real service-provided
protected sample, physical iPhone audiovisual synchronization, universal decoder
compatibility, or production performance/RSS. CI iOS simulator lifecycle smoke is
not a substitute for a physical-device playback session.
