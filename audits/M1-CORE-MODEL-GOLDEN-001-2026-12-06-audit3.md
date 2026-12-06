# M1-CORE-MODEL-GOLDEN-001 — Independent AUDITOR report (zero-instant follow-up)

- Audit role: AUDITOR
- Milestone / work item: M1 / `M1-CORE-MODEL-GOLDEN-001`
- Candidate code SHA: `96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd`
- Audit base SHA: `e697e8840143d7ab00ce015751cbcbc5786aa7ba`
- Live main HEAD verified: `96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd`
- rotator-state HEAD before this report: `3b24c5a4e2bb62ed8c335ae674fb9274c4697cb5`
- Go Core code/test checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`
- Go source independently checked: `device.go`, blob `6526a709dd4b05ff8e6ef15bcbc8b2a45fef4c3c`
- No lvguo-core source was read.
- AUDITOR made no changes to main production code or tests.

## Exact candidate diff

GitHub compare confirms the candidate is exactly three commits ahead of the previous failed-audit SHA, with no behind commits:

- Base: `e697e8840143d7ab00ce015751cbcbc5786aa7ba`
- Head: `96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd`
- Changed paths:
  - `crates/core-model/src/go_time.rs` (+75 net lines across the three commits)
  - `crates/core-model/src/device.rs` (+23 test lines)
- No workspace, dependency, fixture, CLI, or unrelated path changes in this remediation delta.

The three commits are:
1. `c1cd34062f7624cf437a65f507a509d1b6e6a12a` — offset-independent GoTime zero-instant logic and unit coverage.
2. `42e53ae9b1a2853578fa910d950cf8f531b9a97c` — DeviceProfile validation regression.
3. `96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd` — rustfmt-only changes to the new GoTime implementation.

## Exact-SHA CI

Rust Fast CI run [47675166022](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47675166022):

- `head_sha`: exactly `96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd`
- event: `push`; branch: `main`
- status: `completed`; conclusion: `success`
- job `146163161562`: `completed/success`
- verified steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory checks
- actual test log: 17 core-model unit tests, 1 parity-cli unit test, and 3 CLI integration tests passed; 0 failed.
- cargo-deny log: advisories, bans, licenses, and sources all reported `ok`.
- No run artifact was published by this workflow; no artifact-based claim is made.

This is the exact candidate run, not a predecessor run.

## Findings and dispositions

### AUD-M1-001 — P1 — Go RFC3339Nano fractional serialization — FIXED

Re-confirmed the prior remediation: the canonicalizer trims trailing fractional zeroes, removes an all-zero fraction, preserves non-zero offsets, and renders zero offsets as `Z`. The real input/expected fractional-time fixture pair remains wired through `parity-cli verify-m1`. The candidate diff does not regress this behavior.

### AUD-M1-002 — P2 — SeriesBatch budget upper-bound regression — FIXED

The explicit `series_batch_request_budget = 65` rejection assertion remains in the M1 config unit test. The candidate delta does not alter configuration logic or its coverage.

### AUD-M1-003 — P2 — GoTime zero-value detection must compare instants — FIXED

**Previously affected contract:** pinned Go Core `validateDeviceProfile` calls `profile.CreatedAt.IsZero()`; source evidence is Go `device.go` at checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`, blob `6526a709dd4b05ff8e6ef15bcbc8b2a45fef4c3c`. Go's check concerns the represented instant, not the RFC3339 text spelling.

**Candidate implementation:** `GoTime::is_zero()` now parses the already-validated civil date/time and numeric zone offset, converts local seconds to UTC seconds, and compares with the UTC instant for 0001-01-01T00:00:00Z. It does not rewrite the stored timestamp; original non-zero offsets remain intact for JSON serialization. Fractional nanoseconds remain non-zero because canonicalization removes only an all-zero fractional component.

**Regression evidence at the candidate SHA:**
- `0001-01-01T01:00:00+01:00` is detected as the Go zero instant.
- `0000-12-31T19:00:00-05:00` is detected as the same instant across a calendar-day boundary.
- The adjacent second is non-zero.
- A one-nanosecond fraction is non-zero.
- `DeviceProfile::validate()` rejects a profile whose `created_at` expresses the zero instant with `+01:00`.
- The CI log shows both `go_time::tests::detects_zero_instant_independent_of_local_offset` and `device::tests::rejects_created_at_that_is_go_zero_with_nonzero_offset` passed.

**Review conclusion:** the remediation satisfies all four requirements in the preceding AUD-M1-003 finding: instant-based detection, preserved offset serialization, direct timestamp regressions, and a DeviceProfile validation regression.

## M1 scope and compatibility checks

- Re-checked the complete candidate diff and the M1 model/CLI/fixture scope already covered by the prior independent audit: `config.rs`, `errors.rs`, `device.rs`, `catalog.rs`, `profile.rs`, `go_time.rs`, `serde_helpers.rs`, crate exports, `parity-cli`, and `fixtures/m1/*`.
- M1 DTO aliases, field omission/null/empty semantics, nil-versus-empty profile and catalog values, stable open error-code vocabulary, and redacted Debug/Display behavior remain consistent with the pinned Go contracts and previously audited field inventory.
- `parity-cli verify-m1` reads checked-in fixtures and compares typed round trips to expected JSON; it is not a hard-coded success result. Unit and CLI process tests passed on the exact candidate SHA.
- Inspected fixture inventory and representative content; fixtures use synthetic identifiers. No apparent production credentials, tokens, private signing material, or DRM KeyMaterial were observed.
- M1 paths remain within `core-model`, `parity-cli`, and `fixtures/m1`; the current patch changes only the two paths listed above. No KEEP was removed, skipped, or downgraded.
- Root Cargo metadata and package metadata remain MIT-only; no dual-license metadata was introduced. Workspace unsafe/clippy/panic policy remains intact. Dependency license checks passed in the exact candidate run.
- The candidate is not a live-upstream or physical-device verification, and no such claim is made.

## Carry-forward release gate

Historical finding `AUD-M0-002` remains open as a mandatory pre-Release source-rights gate. It is outside this M1 code remediation and does not prevent the M1 technical audit from passing. It must remain open until independently resolved before any public Release. This report does not grant Release authorization.

## Audit decision

**PASS — no open P0/P1/P2 finding remains for M1-CORE-MODEL-GOLDEN-001.** All three M1 findings are independently verified fixed. M1 acceptance is recorded as `PASS_PENDING_REVIEWER`; REVIEWER must independently verify this report, the exact candidate SHA/diff, the exact-head CI, and all M1 exit criteria before advancing to M2.

- P0: 0
- P1: 0
- P2 open for this M1 work item: 0
- Global carry-forward P2: `AUD-M0-002` (pre-Release source-rights gate)
