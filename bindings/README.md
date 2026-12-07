# Mobile bindings (M7)

The Android AAR and iOS 15 XCFramework wrap the same versioned C ABI. The plain
constructor remains available for local profile/config inspection; network-backed
operations require an injected host adapter. Core never fabricates catalog,
device, signing, or playback success.

## Host adapter contract

BxgHostCallbacks ABI version 1 carries five callback slots: exchange, sign, and
registration_encode are required for a fully network-capable client; cancel_all and
close are lifecycle notifications. Each JSON callback receives UTF-8 JSON bytes plus
bounded input/output lengths and returns a status code: 0 success, 1 unavailable,
2 timeout, 3 canceled, 4 size limit or 5 redirect rejected; other nonzero values
indicate transport/signing failure. Callback output is JSON, not a final catalog or
playback result.

The exchange callback accepts a low-level request object emitted by Core
(method, URL, headers, base64 request body, timeout and redirect/resource limits)
and returns the response status, final URL, headers and base64 response body. The
sign callback receives the typed signing-family/input object and returns the URL
and headers required by that request. The registration callback handles the Core
registration/heartbeat envelope-encoding requests. See crates/core-ffi/src/host.rs
for the exact serialized fields and validation limits; do not infer fields from this
overview or replace these callbacks with mock success.

Callback implementations must be thread-safe: Core may invoke them concurrently
from native worker threads. Inputs/outputs are size-limited, redirect limits are
enforced by Core, cancellation is forwarded to cancel_all, and close releases
platform-owned context after the client drains. When the callback table has the
correct ABI version and size, ownership of its context transfers to Core for the
create attempt; Core invokes close exactly once if construction fails or when the
client closes. A structurally invalid callback table is not accepted and remains
the caller's responsibility.

## Kotlin

Implement BeixiaoguoHostCallbacks with the application's authorized HTTP transport,
signing implementation and registration-envelope encoder, then pass it when creating
the client:

    val client = BeixiaoguoClient.newClient(
        deviceJSON = deviceJson,
        profileJSON = profileJson,
        hostCallbacks = hostAdapter
    )

The Kotlin adapter methods can be reached from native worker threads, so they must
not depend on UI-thread-only state. Exceptions are returned to Core as a transport
or signing failure; do not return a success-shaped response after an adapter error.

## Swift

Pass a BeixiaoguoHostCallbacks value when constructing the client:

    let client = try BeixiaoguoClient(
        deviceJSON: deviceJson,
        profileJSON: profileJson,
        hostCallbacks: BeixiaoguoHostCallbacks(
            exchange: { requestJSON in try transport.exchange(requestJSON) },
            sign: { signingJSON in try signer.sign(signingJSON) },
            registrationEncode: { valueJSON in try registrationEncoder.encode(valueJSON) }
        )
    )

The closures may be called concurrently and must preserve the callback JSON contract.
The adapter is owned by the client until Core invokes its close closure. As in
Kotlin, the host callback implementations must come from the application's
authorized implementation—not from copied Go implementation code or production
credentials embedded in this SDK.

## Verification and release limits

bindings/scripts/verify-headers.sh, cargo test --locked -p core-ffi, and
cargo run --locked -p parity-cli -- verify-m7 are part of mobile CI. CI artifacts
are not release-authorized until the independent M7 audit/review, source-rights gate,
and required release asset/SHA-256 checks pass. Synthetic fixtures use .invalid
URLs and placeholder digests; they are verifier inputs only.
