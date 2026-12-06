# M1-CORE-MODEL-GOLDEN-001 — Independent AUDITOR report

- Audit role: AUDITOR
- Milestone / work item: M1 / `M1-CORE-MODEL-GOLDEN-001`
- Candidate code SHA: `abcf9d777533b047dcab6808fa1563cea0d95dc5`
- Audit base SHA: `3ed165acf4a6e013a5945bf64ca559e91f9c5b3e`
- Live main HEAD checked before audit: `abcf9d777533b047dcab6808fa1563cea0d95dc5`
- Go Core contract checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`
- Exact-head CI: Rust Fast CI run [47671858160](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47671858160), head SHA exactly `abcf9d777533b047dcab6808fa1563cea0d95dc5`, completed/success.
- Job: `146152587786`, completed/success. Verified release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory checks. Job log reports core-model 14/14, parity-cli 1/1 and CLI integration 3/3 tests passed.

## Scope reviewed

The independent diff from `3ed165acf4a6e013a5945bf64ca559e91f9c5b3e` to the candidate contains M1 core-model implementation, parity-cli, synthetic fixtures and the authorized shared Cargo/acceptance updates. The final child commit after `5ab1eac02d1444f08ff95cd917541a34aba7c7be` added the CLI process tests and automation-policy/prompt governance updates; it did not add further production-model implementation.

Reviewed:
- `crates/core-model/src/config.rs`, `errors.rs`, `device.rs`, `catalog.rs`, `profile.rs`, `go_time.rs`, `serde_helpers.rs`, and crate exports.
- `crates/parity-cli/src/main.rs` and `crates/parity-cli/tests/cli.rs`.
- `fixtures/m1/*`, Cargo workspace/dependency metadata, M1 KEEP rows in `docs/PARITY_MATRIX.md`, and `docs/PARITY_ACCEPTANCE.md`.
- Pinned Go declarations and behavior in `device.go`, `errors.go`, `catalog.go`, `profile_store.go`, and `client.go` at the recorded Go checkpoint.

## Positive observations

1. The candidate remains within the M1 authorized crates, fixture paths and shared write allowlist. The current diff does not remove or weaken any KEEP row.
2. DTO JSON names and the important profile aliases (`req_id`, `device_id_str`, `install_id_str`, etc.) match the pinned Go declarations. Optional strings/integers, nil-vs-empty catalog item slices and opaque profile nil-vs-empty payloads are represented explicitly.
3. `RegistrationResult` preserves Go's default exported-field JSON names (`DeviceID`, `InstallID`, `KlinkEGDI`). The stable error-code vocabulary remains open to unknown future string values; error/profile debug formatting redacts secret-bearing data.
4. `parity-cli verify-m1` reads checked-in fixture files and compares typed round trips to expected JSON; it is not a hard-coded pass. The checked fixtures inspected contain synthetic identifiers and no real credentials or DRM key material.
5. The workspace retains MIT-only package metadata, `unsafe_code = "deny"`, the configured Clippy denies and release `panic = "unwind"`. No M1 access to lvguo-core source was performed in this audit.

## Findings

### AUD-M1-001 — P1 — Go time.Time JSON serialization is not Go-compatible for fractional seconds

**Location:** `crates/core-model/src/go_time.rs:45-62` (particularly line 50 and line 61).

**Evidence:**
- Rust `Serialize` at line 50 writes the stored input verbatim using `serializer.serialize_str(&self.0)`. Deserialization at line 61 stores the raw RFC3339 input without canonicalizing it.
- The pinned Go Core defines `DeviceProfile.CreatedAt` / `RegisteredAt` as `time.Time` in `device.go`, and `CatalogItem.CoverExpiresAt` as `time.Time` in `catalog.go`. These are M1 DTO JSON contracts.
- Go Core `go.mod` at the pinned checkpoint declares Go 1.26.0. Go 1.26.0 standard-library `time.Time.MarshalJSON` (golang/go `src/time/time.go`, blob `32a1ce4307d148d0079b092464adda3e49881788`, lines 1591-1600) delegates to strict RFC3339 formatting. Its `appendFormatRFC3339` (golang/go `src/time/format_rfc3339.go`, blob `05fddfca89f64caa7b0afc5cabe53f0e73dcc8ea`, lines 18-45) uses `appendNano`; `appendNano` (golang/go `src/time/format.go`, blob `ad5486f4d28f8930b37b01ec6e0957302395956e`, lines 512-532) trims trailing fractional zeroes and removes the decimal separator when the fractional part is zero.
- Consequently a DTO input timestamp such as `2026-12-06T06:00:00.1200+05:30` is preserved by Rust as `.1200+05:30`, while the Go `time.Time` round trip serializes the same instant/offset as `.12+05:30`. Whole-second times with an explicit all-zero fractional part also differ: Go drops the fractional part, while this Rust implementation retains it. This affects the profile and catalog DTOs that contain Go `time.Time`.
- Existing M1 fixtures exercise zero and whole-second timestamps, but do not pin fractional-second canonicalization; the current passing CLI therefore misses this wire mismatch.

**Impact:** Exact Go-compatible JSON parity is a core M1 exit requirement. A valid timestamp received with a fractional component can serialize differently from Go, causing deterministic Golden JSON and cross-client contract mismatches.

**Required remediation:**
1. Serialize `GoTime` using Go 1.26 RFC3339Nano-compatible canonical fractional formatting (preserve the represented instant and offset; trim trailing fractional zeroes and omit the decimal point when the fraction becomes empty; match Go's zero-offset rendering).
2. Add input/expected fixtures with fractional digits including trailing zeroes (for example `.1200+05:30` -> `.12+05:30`), an all-zero fraction, a non-zero nanosecond fraction and a zero time. Exercise them through `parity-cli verify-m1`.
3. Add focused unit tests for the exact serialized outputs and retain invalid calendar/offset rejection. Do not weaken existing fixtures or KEEP requirements.

### AUD-M1-002 — P2 — SeriesBatch request-budget ceiling lacks a regression test

**Location:** `crates/core-model/src/config.rs:54-55` and `crates/core-model/src/config.rs:110-128`.

**Evidence:** `resolve` explicitly rejects `series_batch_request_budget > 64` at line 54. The current `rejects_negative_and_protocol_specific_overrides` test covers a negative request timeout, an oversized request body and `playback_request_budget = 65`, but does not exercise the SeriesBatch upper bound. The M1 coverage note describes defaults and negative/oversized bounds as covered, so this branch is currently unprotected against regression.

**Impact:** The implementation guard is present, but an advertised configuration boundary lacks direct executable evidence.

**Required remediation:** Add an independent assertion for `series_batch_request_budget = 65` returning an error. Keep the production validation unchanged unless further source evidence shows a defect.

## Scope / compliance disposition

- No production or test files were modified by AUDITOR.
- No lvguo-core source was consulted.
- MIT-only repository policy and M0 clean-room/source boundaries remain intact in the inspected candidate.
- The existing M0 finding `AUD-M0-002` remains a mandatory pre-Release source-rights gate; it is not a reason to block safe M1 remediation, and this report does not close it.
- M1 acceptance remains `PENDING_NOT_PASS`. CI success does not override the P1 parity defect.

## Audit decision

**FAIL — return to DEVELOPER for remediation.** P1 `AUD-M1-001` must be fixed and independently re-audited before M1 can advance. P2 `AUD-M1-002` should be closed with the focused boundary regression test. Keep `audit_sha: null`; do not start M2 and do not initiate Release.
