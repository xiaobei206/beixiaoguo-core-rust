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

This binding does not claim a physical-device or live-upstream playback test.
Network-backed operations use the typed Rust catalog, device, danmaku and playback
protocols, with low-level HTTP exchange provided by the application's
`BeixiaoguoHostCallbacks`. Signing and registration-envelope callbacks are optional
overrides; when omitted, Rust's built-in V103 implementations are used. Without a
usable host exchange adapter, the Core reports a capability or adapter error rather
than fabricating a successful result.
