# Mobile bindings (M7)

The Android AAR and iOS 15 XCFramework wrap the same versioned C ABI. The plain
constructor remains available for local profile/config inspection; network-backed
operations require a host HTTP exchange adapter. Signing and registration/heartbeat
encoding use built-in Rust V103 implementations unless a host override is supplied.
Core does not fabricate catalog, device, or playback success.

## Host adapter contract

BxgHostCallbacks ABI version 1 carries five callback slots: exchange is required;
sign and registration_encode are optional overrides for the built-in Rust V103
signing backend and registration/heartbeat encoder. cancel_all and close are
lifecycle notifications. Each JSON callback receives UTF-8 JSON bytes plus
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

Callback implementations must be thread-safe: Core may invoke request callbacks
concurrently from native operation threads. Inputs/outputs are size-limited and
redirect limits are enforced by Core. The lifecycle notifications `cancel_all`
and `close` run asynchronously on a dedicated native worker, not inline on the
Close caller; Core-owned operation and prefetch cancellation is signaled before
`cancel_all` is queued. The worker processes lifecycle notifications in order,
and invokes `close` exactly once after all already-admitted request callbacks and
earlier lifecycle notifications finish.

Close uses one shared grace deadline for admitted C-ABI calls, runtime operations
and host lifecycle notifications. If a callback is still running when that
deadline expires, Close returns `close_timeout`; the callback may finish later.
Core retains the opaque host context until the `close` callback itself returns,
including when Close already returned a timeout. When the callback table has the
correct ABI version and size, ownership of its context transfers to Core for the
create attempt; Core invokes `close` exactly once if construction fails or when
the client closes. A structurally invalid callback table is not accepted and
remains the caller's responsibility.

Device lifecycle transitions are non-reentrant per client. If a host callback
synchronously re-enters the same client with an operation that needs registration,
activation, reset or profile replacement, Core rejects that nested transition
immediately with `concurrency_limit`; it does not wait on the in-progress
transition mutex. The host must handle this bounded rejection rather than
synchronously waiting for the nested operation to succeed.

## Kotlin

Implement BeixiaoguoHostCallbacks with the application's authorized HTTP exchange
transport. Supply sign and registration-envelope encoding closures only when the app
needs to override the built-in Rust V103 implementations, then pass the adapter:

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
The adapter is owned by the client until Core invokes its close closure.
Independent callers that need registration/activation/revalidation are serialized
and reuse a completed lifecycle result; synchronous same-client re-entry from a
host callback returns `concurrency_limit` rather than deadlocking. As in Kotlin,
the host callback implementations must come from the application's authorized
implementation—not from copied Go implementation code or production credentials
embedded in this SDK.

## Protected MP4 playback proxy (PR #13 integration)

When the native host opts into the media proxy, Core returns a loopback-only URL and capability to its native caller. The proxy performs bounded upstream Range reads and streams the selected protected source through the Rust CENC reader; media bytes are not persisted to disk. The per-URL AES-128 key cache is bounded to 32 entries, uses zeroizing key storage and is cleared on client shutdown. Key material is not returned through ordinary JSON/FFI data.

The supported decryption scope is ISO CENC AES-CTR `cenc` for implemented classic MP4 and fragmented MP4 layouts, including supported `senc` or paired CENC `saiz/saio` auxiliary metadata. `cbcs/cens`, `seig` overrides, constant-IV and unsupported layouts are not claimed; they fail closed. CI uses synthetic samples and emulator/simulator smoke tests. It does not establish playback of a real protected service sample or audiovisual/performance acceptance on a physical phone.

## Update asset verification

`ValidateUpdateManifest` validates the schema, current ABI compatibility, HTTPS
asset locator, digest syntax, size bound and the exact supported target set:
Android `arm64-v8a` / `x86_64`, and the iOS `arm64-device` XCFramework package.
It does not claim that a syntactically valid digest matches a downloaded file.

After downloading an asset, the host must compute SHA-256 over the exact bytes
and count the exact byte length (streaming is permitted, up to the 2 GiB Core
asset bound). It must also inspect the package's Core version and ABI metadata.
Call `verifyUpdateAsset` on Android or iOS with those observed values. Core
compares the observed digest, byte length, platform/architecture, Core version
and ABI against the selected manifest entry and the current ABI; a mismatch
returns `invalid_update_asset`. The SDK does not download, extract, replace
executables, or implement crash rollback. SHA-256 comparison is an integrity
check against the supplied manifest, not publisher authentication; the host
must obtain the manifest through its trusted update channel.

## Verification and release limits

bindings/scripts/verify-headers.sh, cargo test --locked -p core-ffi, and
cargo run --locked -p parity-cli -- verify-m7 are part of mobile CI. CI artifacts
are not release-authorized until the independent M7 audit/review, source-rights gate,
and required release asset/SHA-256 checks pass. Synthetic fixtures use .invalid
URLs and placeholder digests; they are verifier inputs only.
