#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SDK_ROOT="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-}}"
if [[ -z "$SDK_ROOT" ]]; then
    echo "ANDROID_SDK_ROOT is required." >&2
    exit 2
fi
NDK_VERSION="${ANDROID_NDK_VERSION:-27.2.12479018}"
NDK_DIR="$SDK_ROOT/ndk/$NDK_VERSION"
TOOLCHAIN="$NDK_DIR/toolchains/llvm/prebuilt/linux-x86_64/bin"
if [[ ! -x "$TOOLCHAIN/aarch64-linux-android24-clang" || ! -x "$TOOLCHAIN/x86_64-linux-android24-clang" ]]; then
    echo "Required Android NDK toolchain was not found at $NDK_DIR." >&2
    exit 2
fi

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TOOLCHAIN/aarch64-linux-android24-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$TOOLCHAIN/x86_64-linux-android24-clang"

cd "$ROOT"
rustup target add aarch64-linux-android x86_64-linux-android
cargo build --locked --release -p core-ffi --target aarch64-linux-android
cargo build --locked --release -p core-ffi --target x86_64-linux-android
mkdir -p build/native/android/arm64-v8a build/native/android/x86_64
cp target/aarch64-linux-android/release/libcore_ffi.so build/native/android/arm64-v8a/libcore_ffi.so
cp target/x86_64-linux-android/release/libcore_ffi.so build/native/android/x86_64/libcore_ffi.so

cd bindings/android
gradle --no-daemon --stacktrace :beixiaoguo-core:assembleRelease
AAR="beixiaoguo-core/build/outputs/aar/beixiaoguo-core-release.aar"
test -s "$AAR"
jar tf "$AAR" | grep -q '^classes.jar$'
jar tf "$AAR" | grep -q '^jni/arm64-v8a/libcore_ffi.so$'
jar tf "$AAR" | grep -q '^jni/x86_64/libcore_ffi.so$'
jar tf "$AAR" | grep -q '^jni/arm64-v8a/libbxg_jni.so$'
jar tf "$AAR" | grep -q '^jni/x86_64/libbxg_jni.so$'
echo "Android AAR verified: $ROOT/bindings/android/$AAR"
