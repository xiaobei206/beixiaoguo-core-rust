# M2-PROTOCOL-DEVICE-SIGN-001 — Independent re-audit report

- Role: **AUDITOR**; this is a read-only audit of the exact candidate. No production code or tests were changed by the auditor.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Audited candidate code SHA: `3879864e5519ea9315f597d394e347f2d4318d88`.
- Live `main` base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`; PR #2 is still open/draft, its head matches the candidate SHA, its base is the live main SHA, and it is not merged.
- State branch HEAD before this report: `3c8a98643bd3d11ece1f4ebd9b02557345cb5a56`.
- Go Core compatibility checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`; relevant signer blob: `v103_signer.go` / `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`, with further query/transport baseline checks in `client.go` and `transport.go`.
- No `lvguo-core` source was read. No secrets or live credentials were used. M2 fixtures read in this audit are synthetic.

## Exact refs, diff, and CI

GitHub compare of `261827bf45fe4e018c10a03d35f90d1c5f690f0e...3879864e5519ea9315f597d394e347f2d4318d88` reports 10 commits ahead, 0 behind, with exactly these changed paths:

- `crates/core-protocol/src/device.rs`
- `crates/core-protocol/src/signing.rs`
- `crates/core-protocol/src/transport.rs`
- `crates/core-protocol/src/verify.rs`
- `fixtures/m2/signing_vectors.json`

All candidate changes are within the current M2 allowlist. No KEEP row was deleted or downgraded in the diff. There were no Cargo manifest, dependency, or license changes.

Rust Fast CI run [47684908062](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47684908062) was re-fetched:
- Event `pull_request`; run status/conclusion `completed/success`.
- Run `head_sha` exactly equals `3879864e5519ea9315f597d394e347f2d4318d88`.
- Required job `146194139137` completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks all succeeded.
- Job log totals: core-model 17 passed; core-protocol 25 passed; parity-cli unit 1 passed; CLI integration 5 passed. The M1/M2 fixture verification was included.
- No live-upstream or physical-device verification is claimed. CI validates the fake/injected transport boundary and synthetic fixtures; there is no concrete production socket/TLS/DNS adapter in this diff.

## Previous audit findings rechecked

The earlier report at `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit.md` was scoped to the old candidate `26f3526cd7f9287f59b61e2e17c8a784c485e307` and cannot approve this SHA. In the current candidate source and tests:
- **AUD-M2-001 (P1, decoded query routing):** the new `decode_query_component`/`decode_query_pairs` helpers decode percent escapes and `+` as space before route classification; regression tests cover encoded `ts` and encoded ShortRank key/value. Appears fixed.
- **AUD-M2-002 (P1, duplicate/malformed timestamp parameters):** `validate_timestamp_query` now parses every component, rejects malformed components/escapes and duplicate decoded `ts`/`_rticket`, and tests both literal and encoded duplicates. Appears fixed.
- **AUD-M2-003 (P2, malformed bracketed host):** `parse_absolute_url` now parses bracket contents as `std::net::Ipv6Addr` and validates the optional port. Appears fixed.
These dispositions are limited to the cases reviewed here and do not override the new open findings below.

## Findings

### AUD-M2-004 — P1 — signing permits HTTP despite Go Core's HTTPS-only contract — OPEN

**Affected code:** `crates/core-protocol/src/signing.rs:72-105,120-134`; `crates/core-protocol/src/transport.rs:127-141,289-315,366-380`.

**Baseline evidence:** At the pinned Go Core signer blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`, `V103Signer.Sign` parses the URL and rejects it unless `u.Scheme == "https"` before signing. Rust's `classify_signing_family` extracts a path from any string containing `://`, and `V103Signer::sign` has no equivalent HTTPS check. `parse_absolute_url` deliberately permits both `http` and `https`, including for requests with `signed: true`.

**Reproduction:**
```text
POST http://api.example.invalid/novel/player/video_detail/v1/?_rticket=1796292672345
```
With the same path/query in a Rust `SigningInput` whose family is `PlaybackV5`, route selection and timestamp validation can succeed. `execute_signed` does not require HTTPS, and `HttpClient::execute` will accept the HTTP URL and forward the returned signature headers to its `RoundTripper`. The Go signer rejects the same scheme before signing.

**Impact:** Signature-related request headers may be sent over cleartext HTTP, and Rust accepts an input that Go rejects. This is a protocol security boundary, not just a test-coverage gap.

**Required repair:** Enforce the Go URL preconditions before invoking the signature backend: absolute HTTPS URL, no userinfo, fragment, or opaque form. Independently prevent `HttpClient` from sending any `signed` request over HTTP, so a caller cannot bypass the signer-side guard. Add regression tests proving the backend/transport is not invoked for HTTP signed URLs and that normal unsigned HTTP behavior (if retained) is deliberately separate.

### AUD-M2-005 — P1 — route parsing can mistake a slash inside the query for the URL path — OPEN

**Affected code:** `crates/core-protocol/src/signing.rs:250-260` (`split_url_path_query`) and `crates/core-protocol/src/signing.rs:212-225` (`same_target`).

**Evidence:** `split_url_path_query` searches the entire post-scheme remainder for the first `/` without first stopping at the authority's `?` delimiter. `same_target` uses the same naive first-slash split. By contrast, the transport URL parser at `transport.rs:383-425` stops authority parsing at the first `/` **or** `?`. This allows the route classifier, signing target check, and HTTP transport to disagree about which path will actually be requested.

**Reproduction:**
```text
POST https://api.example.invalid?x=/novel/player/video_detail/v1/?_rticket=1000&_rticket=2000
```
The Rust classifier finds the slash inside the query and interprets `/novel/player/video_detail/v1/` as the path. Timestamp validation then sees the real query beginning `x=/novel/player/video_detail/v1/?_rticket=1000&_rticket=2000`, which contains one decoded `_rticket` and no `ts`, so PlaybackV5 validation can pass. The transport parser interprets the actual URL path as `/`; the Go signer, using `url.Parse(...).Path`, does not see the allowlisted video-detail path and rejects it. The target comparison can be fooled in the same way.

**Impact:** The signer may process a URL under a signing family for a path that is not the actual request path, bypassing endpoint-scoped allowlisting and breaking the method/path/signature contract.

**Required repair:** Replace both ad-hoc splits with one strict URL parsing/normalization routine shared by classification and target comparison, matching Go's scheme/authority/path/query boundaries. Reject this reproduction before invoking the backend and add a regression test that proves no transport I/O occurs. Do not broaden the endpoint allowlist.

### AUD-M2-006 — P2 — method case is normalized instead of matching Go's exact method dispatch — OPEN

**Affected code:** `crates/core-protocol/src/signing.rs:72-76`.

**Evidence and reproduction:** Rust converts `method` with `to_ascii_uppercase()`. Go Core switches on exact `http.MethodGet` / `http.MethodPost`. Thus `classify_signing_family("post", "https://api.example.invalid/novel/player/video_detail/v1/?_rticket=2000")` selects a family in Rust, whereas the Go signer rejects the lower-case method. Rust then preserves the original lower-case method in the outgoing `HttpRequest`, so this is not merely internal normalization.

**Impact:** A non-equivalent request method is accepted for signing, diverging from the Go API's allowlist and possibly reaching a transport adapter with a different method string.

**Required repair:** Reject method strings other than the exact supported uppercase methods before classification/signing; add lower-case and mixed-case negative tests.

### AUD-M2-007 — P2 — ShortRank pair classification differs for duplicate matching `cell_id` values — OPEN

**Affected code:** `crates/core-protocol/src/signing.rs:88-95,321-325`.

**Baseline evidence:** Go Core's `v103RawQueryHasPair` counts matching decoded pairs and returns true only when `matches == 1`. Rust's `query_has_pair` returns true if **any** matching pair exists.

**Reproduction:**
```text
GET https://api.example.invalid/reading/bookapi/bookmall/cell/change/v1/?cell_id=7470092475068071998&cell_id=7470092475068071998&_rticket=2000
```
Rust classifies this as PlaybackV5 because at least one matching pair exists; PlaybackV5 timestamp validation sees one positive `_rticket` and no `ts`, so it accepts the query. Go's pair helper sees two matches and does not choose the ShortRank V5 branch; the legacy query validator then rejects the missing terminal `ts&_rticket` pair.

**Impact:** Duplicate query input that the Go implementation rejects can be sent to a different signer family in Rust.

**Required repair:** Match the Go exactly-one-match semantics (including decoded key/value semantics) and add a duplicate-pair negative fixture/test.

### AUD-M2-008 — P2 — configurable request-body and redirect limits can exceed the Go Core hard bounds — OPEN

**Affected code:** `crates/core-protocol/src/transport.rs:36-54,127-141,159-166,227-251`.

**Baseline evidence:** The pinned Go Core `client.go` sets `maxConfigurableRequestBodyBytes = 8 << 20` and rejects `MaxRequestBodyBytes` values above 8 MiB; `transport.go` uses a fixed `maxRedirects = 10`. Rust exposes both `max_request_body_bytes` and `max_redirects` as caller-supplied `TransportLimits` fields, but `HttpClient::new` only rejects zero values for the body limits and concurrency. It accepts a body cap above 8 MiB and redirect counts above 10.

**Reproduction:** Construct `TransportLimits { max_request_body_bytes: 16 * 1024 * 1024, max_redirects: 100, ..TransportLimits::default() }`; `HttpClient::new` accepts it, and execution applies the larger caller-supplied values.

**Impact:** The transport no longer preserves Go Core's hard request-body and redirect bounds when configured by a caller. This can increase signing-memory exposure and redirect exchange budget beyond the established contract.

**Required repair:** Enforce the same hard ceilings at construction (or make the Rust API explicitly document a reviewed UPGRADE, which is not currently authorized) and add boundary tests for 8 MiB/8 MiB+1 and 10/11 redirects. Keep smaller custom limits valid.

## Other checks and decision

- `device.rs` activation escaping now matches the checked Go QueryEscape space (`+`) and literal-plus (`%2B`) behavior.
- The V103 comment-list route is constrained to POST, numeric ID, and the exact versioned path; current tests include positive and negative method/ID cases.
- The HTTP transport enforces response/request caps supplied in `TransportLimits`, a checked deadline, in-flight slot accounting, per-exchange budget charging, duplicate-`Location` rejection, and restrictive unsigned same-origin redirect policy. This audit does not verify a concrete socket/TLS/DNS adapter or live network behavior.
- MIT dependency/license checks passed for the exact candidate CI. Global `AUD-M0-002` remains an unresolved mandatory pre-Release source-rights gate; this report neither resolves it nor authorizes a Release.

**Decision: FAIL — candidate is not eligible for M2 acceptance or merge.** No P0 was identified. New open findings: P1 = 2 (`AUD-M2-004`, `AUD-M2-005`); P2 = 3 (`AUD-M2-006`, `AUD-M2-007`, `AUD-M2-008`). Carry-forward global release gate: `AUD-M0-002`. The previously open `AUD-M2-001/002/003` appear fixed on this candidate, but the new independent defects require a focused DEVELOPER patch, exact-head CI, and another independent audit.

No merge, acceptance-row update, or Release is authorized.
