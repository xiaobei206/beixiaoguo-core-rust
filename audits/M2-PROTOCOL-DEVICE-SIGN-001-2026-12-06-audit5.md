# M2-PROTOCOL-DEVICE-SIGN-001 — Independent AUDITOR report (candidate 859536d)

- Role: **AUDITOR**; read-only review. No production code or test files were modified.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Live `main` HEAD and candidate base: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Exact candidate code SHA: `859536daa0c48899ba9319ff8a72d5cfac17d3ba`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`; PR #2 is open, draft, unmerged, and its head equals the candidate SHA. Base SHA equals live `main`.
- Independent compare: 14 commits ahead / 0 behind. Changed paths are exactly:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`
  All paths are inside the active M2 allowlist (`crates/core-protocol/**`, `crates/parity-cli/**`, `fixtures/m2/**`). The latest patch commit adds only the PlaybackV5 check/regression in `signing.rs` and the corresponding signing fixture vector.
- The previous audit4 report was scoped to parent candidate `8e3cd3b9474d7be26b474285934c87d8bff256cb`; it is retained as history, not treated as approval for this new SHA. This report checks the exact new candidate and the only new delta.

## AUD-M2-009 — independently verified fixed

The pinned Go Core compatibility source is repository `xiaobei206/beixiaoguo-core`, code/test checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`, file `v103_signer.go`, blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`. Its `splitV103PlaybackQuery` first splits the raw query on `&` and rejects fewer than two components; it then requires each component to contain `=`, applies QueryUnescape to keys and values, rejects decoded `ts`, and requires exactly one positive `_rticket`.

At candidate SHA `859536daa0c48899ba9319ff8a72d5cfac17d3ba`, Rust `decode_query_pairs` splits the raw query on the same `&` boundary and rejects malformed components/escapes. The PlaybackV5 branch of `validate_timestamp_query` now rejects `pairs.len() < 2` before retaining the existing exactly-one-positive-`_rticket` and no-`ts` checks. Because malformed components fail decoding, counting successfully decoded pairs does not permit an invalid raw component to be silently ignored.

The focused unit test `playback_v5_requires_at_least_two_query_components` proves that `?_rticket=2000` is rejected and `?aid=42&_rticket=2000` is accepted. The checked-in fixture was corrected from one-component-positive to one-component-negative and now includes the valid two-component vector. `verify_m2` reads the fixture file and checks the expected result; the CLI integration tests exercise the M2 verifier. This closes the exact discrepancy reported as AUD-M2-009 without changing the existing KEEP contract.

## Exact-head CI evidence

Rust Fast CI run [47688021135](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47688021135):
- Event: `pull_request`; status/conclusion: `completed/success`.
- Run `head_sha` exactly equals `859536daa0c48899ba9319ff8a72d5cfac17d3ba`.
- Required job `146203895267` completed/success.
- Independently inspected job steps/log: release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks all succeeded; cargo-deny reported advisories, bans, licenses, and sources as OK.
- Test log: core-model 17 passed; core-protocol 32 passed (including `playback_v5_requires_at_least_two_query_components` and `verify::tests::verifies_checked_in_m2_fixtures`); parity-cli unit 1 passed; CLI integration 5 passed (including default and explicit M2 fixture-directory verification).

These are CI, synthetic-fixture, and Fake Transport results only. No live-upstream or physical-device verification is claimed.

## Scope, KEEP, and license review

- No changed path escapes the active M2 allowlist. No Cargo manifest/lockfile, dependency, workflow, license, parity matrix, or acceptance file changed in the candidate diff.
- No KEEP row was removed, skipped, downgraded, or reclassified. Existing M2 changes remain limited to the previously reviewed protocol/transport implementation and synthetic fixtures.
- The candidate adds no third-party dependency and does not alter the repository's MIT-only license declaration or root LICENSE. The exact CI dependency-license/advisory checks passed.
- No `lvguo-core` source was read. No live credentials, private signing keys, real device identifiers, or real DRM key material were added.
- Global finding `AUD-M0-002` remains open as a mandatory **pre-Release** source-rights gate. This M2 audit does not resolve that gate or authorize a public Release.

## Findings and decision

- P0: 0.
- P1: 0.
- M2-scoped P2 open: 0.
- `AUD-M2-009`: **VERIFIED_FIXED** on exact candidate SHA `859536daa0c48899ba9319ff8a72d5cfac17d3ba`.
- Global `AUD-M0-002`: **OPEN_RELEASE_GATE** (P2), carried forward.

**AUDIT PASS — PENDING INDEPENDENT REVIEWER.** M2 may proceed to the separate REVIEWER decision. This report is not Reviewer approval, M2 acceptance, PR merge authorization, or Release authorization. Keep PR #2 open/draft/unmerged until the Reviewer independently verifies the exact refs, diff, this report, and exact-head CI.
