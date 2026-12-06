# M1-CORE-MODEL-GOLDEN-001 — Independent AUDITOR report (follow-up)

- Audit role: AUDITOR
- Milestone / work item: M1 / `M1-CORE-MODEL-GOLDEN-001`
- Candidate code SHA: `e697e8840143d7ab00ce015751cbcbc5786aa7ba`
- Audit base SHA: `3ed165acf4a6e013a5945bf64ca559e91f9c5b3e`
- Live main HEAD verified during this audit: `e697e8840143d7ab00ce015751cbcbc5786aa7ba`
- rotator-state HEAD before this report: `e683ba2eff6e35449e82bf954e1dcd57d4595845`
- Go Core code/test checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`
- No lvguo-core source was read.
- No production code or tests were modified by AUDITOR.

## Exact candidate CI

Rust Fast CI run [47673693147](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47673693147) has:
- head SHA exactly `e697e8840143d7ab00ce015751cbcbc5786aa7ba`
- status `completed`, conclusion `success`
- job `146158465635`, completed/success
- successful steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory checks
- job log: 15 core-model unit tests, 1 parity-cli unit test and 3 CLI process tests passed; CLI process tests exercised default and explicit fixture-directory `verify-m1`.

This CI evidence is for this exact candidate; it is not substituted by a predecessor run.

## Independent remediation verification

### AUD-M1-001 — P1 — FIXED

Reviewed the exact candidate delta from `abcf9d777533b047dcab6808fa1563cea0d95dc5` to `e697e8840143d7ab00ce015751cbcbc5786aa7ba`:
- `crates/core-model/src/go_time.rs`
- `crates/core-model/src/config.rs`
- `crates/parity-cli/src/main.rs`
- `fixtures/m1/catalog_page_time_fractions.json`
- `fixtures/m1/catalog_page_time_fractions_expected.json`

The GoTime canonicalizer now removes trailing fractional zeroes, removes an all-zero fractional component, preserves non-zero offsets, renders zero offsets as `Z`, and limits represented fractional precision to nine digits. Direct unit coverage includes `.1200+05:30` -> `.12+05:30`, an all-zero fraction with `+00:00`, a nine-digit fraction, and a 1ns fraction. The real CatalogPage input/expected files are read by `parity-cli verify-m1`, not replaced by a hard-coded pass.

Independent reference evidence:
- Go 1.26 `time.Time.MarshalJSON` at `src/time/time.go`, blob `32a1ce4307d148d0079b092464adda3e49881788`, lines 1587–1600, calls strict RFC3339 formatting.
- Go `appendFormatRFC3339`, blob `05fddfca89f64caa7b0afc5cabe53f0e73dcc8ea`, lines 18–59, uses `appendNano` and emits `Z` for zero offset.
- Go `appendNano`, blob `ad5486f4d28f8930b37b01ec6e0957302395956e`, lines 510–532, removes trailing fractional zeroes and the decimal separator when no fractional digits remain.

Disposition: the previously reported fractional JSON serialization mismatch is fixed in the candidate.

### AUD-M1-002 — P2 — FIXED

`crates/core-model/src/config.rs` now directly tests `series_batch_request_budget: 65` and asserts that `resolve()` rejects it. This is the same upper-bound guard as the pinned Go Core `client.go` `NewClient` implementation (Go checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`). The exact-head CI log confirms `config::tests::rejects_negative_and_protocol_specific_overrides` passed.

Disposition: the missing boundary regression assertion is fixed; no production limit was loosened.

## New finding

### AUD-M1-003 — P2 — GoTime zero-value detection compares representation, not instant

**Location:** `crates/core-model/src/go_time.rs:34-35`; caller: `crates/core-model/src/device.rs:196-203`.

**Evidence:**
1. Rust `GoTime::is_zero()` currently returns `self.0 == GO_ZERO_TIME`. The value is held as a canonicalized RFC3339 string, retaining non-zero UTC offsets.
2. Rust `DeviceProfile::validate()` uses `self.created_at.is_zero()` to reject Go's zero `time.Time` value.
3. The pinned Go Core `device.go` blob `6526a709dd4b05ff8e6ef15bcbc8b2a45fef4c3c` implements `validateDeviceProfile` by calling `profile.CreatedAt.IsZero()`.
4. Go 1.26 `time.Time.IsZero()`, source blob `32a1ce4307d148d0079b092464adda3e49881788`, lines 262–267, tests the time instant (seconds and nanoseconds), not the input's textual spelling.
5. Go's RFC3339 parser applies the parsed numeric zone offset to the represented instant; the relevant Go source blob `05fddfca89f64caa7b0afc5cabe53f0e73dcc8ea` shows the offset adjustment at lines 142–149.

**Reproducer:** `0001-01-01T01:00:00+01:00` represents the same instant as `0001-01-01T00:00:00Z`. Go regards the parsed value as zero time, so Go Core rejects a DeviceProfile with that `created_at`. Rust accepts this timestamp, preserves its non-zero offset, and the current string-comparison implementation returns `is_zero() == false`; therefore `DeviceProfile::validate()` can accept a profile that Go Core rejects.

**Impact:** M1's zero-time validation contract is not fully Go-compatible for timestamps whose local representation differs but whose UTC instant is Go's zero value. This is an edge-case validation mismatch, not a reason to weaken or alter the existing fractional-formatting fix.

**Required remediation:**
1. Make `GoTime::is_zero()` test whether the parsed timestamp denotes the zero instant, independent of its retained local offset.
2. Preserve Go-compatible JSON formatting of non-zero-offset timestamps; do not normalize all timestamps to UTC merely to fix the predicate.
3. Add unit regression coverage for `0001-01-01T01:00:00+01:00` being zero and a nearby instant being non-zero.
4. Add a `DeviceProfile::validate()` regression proving this equivalent-zero timestamp is rejected. Keep the existing valid profile, null/omission, fractional-time Golden fixtures and all prior assertions intact.

## Scope and policy checks

- The candidate-to-prior-audit delta is limited to the M1 timestamp canonicalization, the SeriesBatch budget-boundary test, and the corresponding real input/expected fixture wiring.
- The M1 model code reviewed against the pinned Go contract retains the device/profile JSON aliases, Go zero-value/null handling, nil-versus-empty slices and profile payloads, stable error-code vocabulary, and redacted Debug/Display behavior.
- All inspected M1 fixtures use synthetic identifiers and contain no apparent real credentials, tokens or DRM key material.
- The root Cargo package and `core-model` inherit `license = "MIT"`; root LICENSE is MIT. No dual-license metadata was observed.
- Existing KEEP rows are not removed or downgraded.
- The separate historical finding `AUD-M0-002` remains open as a mandatory pre-Release source-rights gate. This audit does not close it and does not block safe M1 remediation.
- M1 acceptance remains pending. CI success does not override the new semantic parity finding.

## Audit decision

**FAIL — return to DEVELOPER for AUD-M1-003 remediation.** The two previously reported M1 findings are fixed, but M1 cannot advance while this P2 mismatch remains open. Keep `audit_sha: null`; do not start M2 and do not initiate Release.
