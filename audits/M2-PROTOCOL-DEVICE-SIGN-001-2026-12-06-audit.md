# M2-PROTOCOL-DEVICE-SIGN-001 — Independent AUDITOR report

- Role: **AUDITOR**; this audit is read-only against the candidate production code and tests.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Candidate code SHA: `26f3526cd7f9287f59b61e2e17c8a784c485e307`.
- Candidate base and live `main` HEAD: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- `rotator-state` HEAD before the audit write: `cba1ac03a797f59b423e934ba678baa0a818087b`; state blob read before this report: `291c935a1f17b243bf9267b9bd12471ca3606d89`.
- Latest handoff read: `handoffs/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit-handoff.md`, blob `fb0fed53b8dcaf29e837db65a7b41194d3a4bf8b`.
- Go Core compatibility checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`; relevant source: `v103_signer.go`, blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`.
- No `lvguo-core` source was read. No production code or test file was modified by the AUDITOR.

## Refs, diff, and exact-SHA CI

Live refs and PR #2 were independently re-read. PR #2 is open/draft and its head is exactly the candidate SHA above. GitHub compare reports 8 commits ahead, 0 behind and exactly these changed paths:

- `crates/core-protocol/src/device.rs`
- `crates/core-protocol/src/signing.rs`
- `crates/core-protocol/src/transport.rs`

The exact candidate Rust Fast CI run [47683246903](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47683246903) was fetched independently:
- Event: `pull_request`; status/conclusion: `completed/success`.
- `head_sha` exactly equals `26f3526cd7f9287f59b61e2e17c8a784c485e307`.
- Required job `146188903852` completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks all passed.
- Test counts in the job/handoff: core-model 17/17; core-protocol 23/23; parity-cli unit 1/1; CLI integration 5/5. M1/M2 fixture commands and checked-in M2 fixture verification were exercised.
- No live upstream or physical-device test is claimed. The CI verifies the injected transport contract and fake-transport tests, not a concrete production socket adapter.

## Findings

### AUD-M2-001 — P1 — signing-family routing compares raw query keys/values instead of Go QueryUnescape semantics — OPEN

**Affected code:** `crates/core-protocol/src/signing.rs:82-100`, `:136-171`, and `:252-269` (notably `query_has_key`, `query_has_pair`, and timestamp-query validation).

**Evidence from the pinned Go baseline:** `v103_signer.go` implements `v103RawQueryHasKey` and `v103RawQueryHasPair` by applying `url.QueryUnescape` to query names (and values for the pair match). `splitV103SigningQuery` and `splitV103PlaybackQuery` also decode each key/value before classifying timestamp fields. Rust's helpers currently compare raw strings.

**Reproduction:**
```text
POST https://api.example.invalid/novel/player/video_detail/v1/?%74s=1&_rticket=1000
```
Go decodes `%74s` to `ts`, selects the Legacy family, then validates the timestamp pair. Rust's `query_has_key(query, "ts")` misses the encoded key, routes this shared endpoint to PlaybackV5, and `validate_timestamp_query(PlaybackV5, ...)` also sees no literal `ts`; with one positive `_rticket`, it accepts the wrong signing family. The same raw-comparison mismatch affects the short-rank `cell_id` pair classifier.

**Impact:** A URL that Go Core classifies by decoded query semantics can be accepted by Rust under a different signature family. This is an externally observable compatibility defect in M2's explicit signing-family contract.

**Required repair:** Match Go's query-key/value decoding for route decisions and timestamp validation; reject malformed percent-encoding consistently; preserve the original parameter order/representation where the signing algorithm requires it. Add regression vectors for encoded `ts`, encoded `cell_id` key/value, and the correct Legacy/PlaybackV5 decision. Do not broaden endpoint allowlists.

### AUD-M2-002 — P1 — Legacy timestamp validation accepts duplicate `ts` fields — OPEN

**Affected code:** `crates/core-protocol/src/signing.rs:136-171`.

**Reproduction:**
```text
POST https://api.example.invalid/novel/player/video_detail/v1/?ts=2&ts=1&_rticket=1000
```
Rust routes this shared endpoint to Legacy and checks only that the final two literal pairs are `ts=1` and `_rticket=1000`; the values are positive and `1000 / 1000 == 1`, so `validate_timestamp_query` accepts it despite the earlier duplicate `ts=2`. The pinned Go `splitV103SigningQuery` decodes and inspects all preceding pairs, rejects any earlier `ts` or `_rticket`, and returns an error for this input. Rust also builds its validation list with `filter_map`, silently discarding query components that lack `=`, rather than following the Go helpers' strict component parsing.

**Impact:** Ambiguous timestamp input reaches the signing backend and diverges from the Go rejection contract. CI's current minimal/PlaybackV5 duplicate tests do not cover this Legacy duplicate case.

**Required repair:** Parse and validate every query component; reject duplicate decoded `ts`/`_rticket` fields outside the single permitted terminal pair, and reject malformed components rather than silently dropping them. Add tests for duplicate Legacy `ts`, duplicate `_rticket`, encoded duplicates, and malformed components.

### AUD-M2-003 — P2 — bracketed host validation accepts malformed IP literals — OPEN

**Affected code:** `crates/core-protocol/src/transport.rs:366-413`, especially the bracket-authority branch and the host-character allowlist.

**Reproduction:** `parse_absolute_url("https://[not-ipv6]/v1")` passes the current character allowlist: bracket contents are not parsed as an IPv6/IPvFuture literal. Similar malformed bracketed authorities can be treated as syntactically valid before they reach a `RoundTripper`.

**Impact:** The new request validator and same-origin checker can classify malformed authority syntax as a valid HTTP URL, while a standards-compliant adapter may parse/reject it differently. Existing tests cover scheme, userinfo, port, fragment and backslash rejection, but not malformed bracketed IP literals.

**Required repair:** Validate bracketed host literals according to the accepted URL grammar (including IPv6 syntax and optional port), or use a well-tested standards-compliant URL parser after checking its dependency/license/MSRV impact. Add both valid IPv6/default-port cases and malformed IPv6/IPvFuture cases. This is a hardening defect, not evidence of a live-network exploit.

## Other audit checks

- The activation query escaping change in `device.rs` matches Go `url.QueryEscape` for the tested space (`+`) and literal plus (`%2B`) cases.
- The new V103 danmaku route in `signing.rs` is constrained to POST, a numeric ID, and the exact versioned path shape; the candidate tests cover the positive case, nonnumeric ID, and wrong method.
- The transport code uses checked deadline creation, an RAII in-flight slot, per-exchange request-budget charging, response/request size limits, duplicate-Location rejection, and restrictive bodyless unsigned same-origin redirects. Those properties are covered by fake transport tests. A concrete socket/TLS/DNS adapter and its incremental response buffering behavior are not present in this audited diff, so those real-I/O properties remain unverified.
- Changed paths are within the current M2 allowed paths. No KEEP row was removed or downgraded by this candidate diff. The M1 fixture verifier remains covered by the exact-head CI.
- MIT-only dependency/license checks passed on the exact candidate run. The repository-wide pre-Release source-rights gate `AUD-M0-002` remains open; this M2 audit does not resolve it and does not authorize a Release.

## Audit decision

**FAIL — M2 audit findings remain open.** No P0 was identified. There are two open P1 findings (`AUD-M2-001`, `AUD-M2-002`) and one M2-scoped P2 finding (`AUD-M2-003`). Do not mark M2 accepted or merge this candidate. The next role is REVIEWER, which must independently verify this report and route the work item back to DEVELOPER for repairs. After fixes, rerun exact-SHA CI and request a new independent audit.

- M2 audit P0: 0
- M2 audit P1 open: 2
- M2 audit P2 open: 1
- Global carry-forward P2: `AUD-M0-002` (mandatory pre-Release source-rights gate)
