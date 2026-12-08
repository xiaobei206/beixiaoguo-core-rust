# Android AAR package contract

## Supported Android package

- Minimum Android API: **24** (`minSdk = 24`).
- Supported native ABIs: `arm64-v8a` and `x86_64`.
- Native Rust libraries are linked with the Android NDK API-24 toolchain drivers:
  `aarch64-linux-android24-clang` and `x86_64-linux-android24-clang`.
- The AAR packages `libcore_ffi.so` and the JNI bridge library for each listed
  ABI. The consumer rules preserve JNI entry points and host callback methods.
- The release consumer smoke test installs a minified Release app and runs the
  callback-path checks against the packaged AAR. Continue to run it for AAR
  changes.

API 23 is not a supported minimum for this package. A package rebuild and
independent review are required for any future minimum-SDK or ABI changes.
CI/emulator smoke is not proof of operation on every physical device or Android
vendor build.

## Release and redistribution boundary

This document describes the package contract; it does not authorize publication.
The global fixture audit, source/reuse rights and third-party licensing,
NOTICE/attribution, and release asset/checksum verification are separate gates.
Do not publish this AAR, attach it to a public Release, create a release tag, or
mark the Core DONE until those gates have been independently accepted.
