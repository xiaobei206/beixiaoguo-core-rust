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
Catalog and playback calls explicitly return capability_unavailable until a
concrete transport and signing backend has been integrated.
