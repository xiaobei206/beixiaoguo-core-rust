# M2 targeted patch #5 — DEVELOPER handoff to AUDITOR — 2026-12-06

## Authoritative refs re-read

- Repository: `xiaobei206/beixiaoguo-core-rust`.
- Live `main` HEAD: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate branch / PR #2 head: `859536daa0c48899ba9319ff8a72d5cfac17d3ba`.
- PR #2 remains open, draft, unmerged, base `main` at `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate-vs-main comparison: 14 commits ahead, 0 behind.
- Changed paths remain exactly within the active M2 allowlist:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`
- This patch commit changes only `crates/core-protocol/src/signing.rs` and `fixtures/m2/signing_vectors.json`. No Cargo files, dependencies, workflows, license files, parity matrix, or acceptance KEEP rows were changed.

## Repair of AUD-M2-009

Pinned Go Core business baseline: `xiaobei206/beixiaoguo-core` at code/test checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`, file `v103_signer.go`. Its `splitV103PlaybackQuery` uses `strings.Split(raw, "&")` and rejects fewer than two raw components before decoding, while also requiring exactly one positive `_rticket` and rejecting `ts`.

Rust `validate_timestamp_query` now rejects PlaybackV5 when the decoded component list has fewer than two entries before its existing ticket-count, positive-integer, and no-`ts` checks. The decoded parser rejects malformed components, so this preserves the Go behavior without relaxing malformed-query validation.

Focused unit regression `playback_v5_requires_at_least_two_query_components` now proves:
- `? _rticket=2000` as the sole component is rejected (actual URL has no whitespace: `?_rticket=2000`).
- `?aid=42&_rticket=2000` is accepted.

The M2 fixture was corrected so the former one-component PlaybackV5 positive vector is now negative, and a valid two-component `aid=42&_rticket=...` vector was added. Existing `verify_m2` already reads every row from `fixtures/m2/signing_vectors.json`; the CLI integration tests exercise default and explicit M2 fixture directories.

No `lvguo-core` source was read. No KEEP row was removed, skipped, weakened, or reclassified.

## Exact-candidate CI

- Workflow: Rust Fast CI.
- Run: [`47688021135`](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47688021135).
- Event: `pull_request`.
- Run head SHA: `859536daa0c48899ba9319ff8a72d5cfac17d3ba`, exactly equal to candidate branch and PR #2 head.
- Run status/conclusion: `completed / success`.
- Required job: `146203895267`, completed/success.
- Successful steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory checks. Cargo-deny reported advisories, bans, licenses, and sources all OK.
- Logged tests: core-model 17 passed; core-protocol 32 passed (including the new PlaybackV5 regression); parity-cli unit 1 passed; CLI integration 5 passed, including default and explicit M1/M2 fixture-directory verification.
- No live-upstream or physical-device verification is claimed. These results are automated Rust/fixture/Fake Transport checks only.

## Failure ledger and disposition

- `root_attempt_count=20` (preserved; not reset).
- `strategy_switch_count=1` (preserved).
- `infra_failure_count=1` (preserved).
- `same_root_failure_streak=0`: the reported root defect has been patched and exact-head CI passed, ending the consecutive-failure streak; cumulative root attempts remain unchanged.
- `last_deep_replan_at_root_attempt_count=0` (preserved).
- `AUD-M2-009` is repaired by this candidate but remains pending independent AUDITOR confirmation. No self-audit or acceptance claim is made.
- Global `AUD-M0-002` remains a mandatory pre-Release source-rights gate.
- No merge, tag, or Release is authorized. M2 acceptance remains PENDING.

## Next role: AUDITOR / AUDIT

Independently inspect exact candidate `859536daa0c48899ba9319ff8a72d5cfac17d3ba` against live main `261827bf45fe4e018c10a03d35f90d1c5f690f0e`, verify the new PlaybackV5 guard and one-/two-component regressions, re-run the Go checkpoint comparison, inspect all M2 KEEP coverage and the full candidate diff, and verify exact run `47688021135` plus job logs. Do not modify production code or tests and do not read `lvguo-core`. If the audit passes, write a fresh report on `rotator-state` and hand to REVIEWER; if any finding remains, return precise repairs to DEVELOPER.