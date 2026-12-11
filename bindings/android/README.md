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

## Built-in V103 and protected-media proxy

Rust provides the built-in V103 signing and registration/heartbeat envelope
encoding by default; host sign and registration-encoding callbacks are optional
overrides. The application still supplies the authorized low-level HTTP exchange
adapter. Missing required exchange capability or callback errors must remain
explicit failures, not success-shaped catalog/playback output.

The native host may explicitly opt into the loopback-only media proxy for
supported protected MP4 playback. It uses bounded upstream HTTP Range reads and
streams through the Rust CENC reader without persisting media to disk. The
per-URL AES-128 key cache is limited to 32 entries, held in zeroizing buffers,
and cleared on client shutdown. The supported scope is ISO CENC AES-CTR
`cenc` on implemented classic/fragmented MP4 layouts; `cbcs/cens`,
`seig` overrides, constant-IV and unsupported layouts are not claimed and fail
closed.

Android emulator/CI tests use synthetic cases. They do not prove playback of
real service-provided protected media, behavior on every vendor decoder, or
physical-device audiovisual synchronization/performance.

## Release and redistribution boundary

This document describes the package contract; it does not authorize publication.
The global fixture audit, source/reuse rights and third-party licensing,
NOTICE/attribution, and release asset/checksum verification are separate gates.
Do not publish this AAR, attach it to a public Release, create a release tag, or
mark the Core DONE until those gates have been independently accepted.
