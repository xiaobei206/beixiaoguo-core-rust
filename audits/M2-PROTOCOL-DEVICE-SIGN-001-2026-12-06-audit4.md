# M2-PROTOCOL-DEVICE-SIGN-001 — Independent AUDITOR report (candidate 8e3cd3b)

- Role: **AUDITOR**; read-only review of the exact candidate. No production code or test files were modified.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Candidate code SHA: `8e3cd3b9474d7be26b474285934c87d8bff256cb`.
- Live `main` base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`; PR #2 is open, draft, unmerged, and its head exactly matches the candidate.
- Candidate compare: 13 commits ahead / 0 behind. The only changed paths are `crates/core-protocol/src/device.rs`, `crates/core-protocol/src/signing.rs`, `crates/core-protocol/src/transport.rs`, `crates/core-protocol/src/verify.rs`, and `fixtures/m2/signing_vectors.json`; all are within the active M2 allowlist.
- Go Core compatibility checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`, including `v103_signer.go`. No `lvguo-core` source was read.

## Exact-head CI evidence

Rust Fast CI run [47686694065](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47686694065) was fetched independently:
- Event: `pull_request`; status/conclusion: `completed/success`.
- Run `head_sha` exactly equals `8e3cd3b9474d7be26b474285934c87d8bff256cb`.
- Required job `146199714723` completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks all succeeded.
- Job log totals: core-model 17 passed; core-protocol 31 passed; parity-cli unit 1 passed; CLI integration 5 passed. Both M1 and M2 fixture verification commands were exercised.
- cargo-deny reported advisories, bans, licenses, and sources as OK.
- These are synthetic fixture/Fake Transport checks only; no live-upstream or physical-device verification is claimed. The Rust transport boundary still delegates concrete socket/TLS/DNS and incremental network reads to the adapter, as documented by the trait contract.

## Previous M2 findings rechecked

The prior audit findings were reviewed against the current candidate source and regression tests:
- `AUD-M2-001` P1 (decoded query routing), `AUD-M2-002` P1 (duplicate/malformed timestamp fields), and `AUD-M2-003` P2 (bracketed IPv6 literal validation) remain fixed in the current candidate.
- `AUD-M2-004` P1 (HTTPS-only signing), `AUD-M2-005` P1 (query slash confused with path), `AUD-M2-006` P2 (non-canonical method case), `AUD-M2-007` P2 (ShortRank pair match uniqueness), and `AUD-M2-008` P2 (Go request-body/redirect hard ceilings) are fixed in this candidate. Source guards are present at both signer and transport boundaries where applicable, and CI contains focused tests for each reported condition.
- The earlier device activation query-escaping correction retains Go-compatible space `+` and literal plus `%2B` behavior.

## Finding

### AUD-M2-009 — P2 — PlaybackV5 accepts a one-component query that Go Core rejects — OPEN

**Affected code:** `crates/core-protocol/src/signing.rs:181-197` (`validate_timestamp_query`, `SigningFamily::PlaybackV5`).

**Pinned Go evidence:** At Go Core checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`, `v103_signer.go` function `splitV103PlaybackQuery` first executes `parts := strings.Split(raw, "&")` and rejects `len(parts) < 2` before decoding the fields (the checked source range is lines 240-243). Thus PlaybackV5 requires at least two query components, as well as exactly one positive `_rticket` and no `ts`.

**Reproduction:**
```text
POST https://api.example.invalid/novel/player/video_detail/v1/?_rticket=2000
```
The Rust route classifier chooses PlaybackV5. Rust `validate_timestamp_query` currently accepts the single decoded `_rticket=2000` pair because it checks ticket count, absence of `ts`, and positivity, but never checks that the decoded pair list contains at least two components. The pinned Go `splitV103PlaybackQuery` rejects the same raw query because its split result has length one. The current Rust test around line 568 verifies only route classification for this one-pair input; it does not call timestamp validation, which is why the gap passes CI.

**Impact:** A malformed request that Go Core rejects can pass Rust's signing preconditions and reach the injected signature backend. This is an observable M2 signing-contract mismatch.

**Required repair:** For PlaybackV5, reject decoded query lists with fewer than two components before accepting the single positive `_rticket`; retain the existing exactly-one-ticket and no-`ts` rules. Add a regression asserting the one-component URL fails validation and a two-component valid URL still succeeds. Keep the fixture synthetic and preserve all existing KEEP rows.

## Other audit checks

- The signer now requires exact lowercase absolute HTTPS and uses the transport URL parser; the transport independently rejects signed non-HTTPS requests before invoking the RoundTripper.
- The shared URL parser stops authority parsing at the first slash or question mark, rejects fragments/userinfo/whitespace/backslashes, validates bracketed IPv6 literals and ports, and is reused for route classification and signature-target comparison.
- Method classification rejects values other than exact `GET` and `POST`; ShortRank requires exactly one decoded matching pair; transport construction caps request bodies at 8 MiB and redirects at 10 while retaining smaller caller limits.
- No Cargo manifest, dependency, license, matrix, or acceptance file changed in this candidate diff. All changed paths are in the active M2 allowlist. No KEEP row was removed or downgraded by this candidate.
- The MIT dependency/license CI steps passed. The repository-wide `AUD-M0-002` source-rights issue remains open as a mandatory pre-Release gate; this M2 audit does not resolve it or authorize a Release.

## Audit decision

**FAIL — M2 is not eligible for acceptance or merge.** No P0 and no open P1 were found on this candidate. One M2-scoped P2 finding remains open: `AUD-M2-009`. Carry-forward global release gate: `AUD-M0-002` (P2). The M2 work item must return to DEVELOPER/PATCH after the independent REVIEWER verifies this report. Do not merge PR #2, mark M2 accepted, or create a Release.
