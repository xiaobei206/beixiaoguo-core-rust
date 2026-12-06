# M2 independent REVIEWER decision — return to DEVELOPER/PATCH — 2026-12-06

## Authoritative refs independently re-read

- Repository: `xiaobei206/beixiaoguo-core-rust`.
- Live `main` HEAD: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Live `rotator-state` HEAD before this reviewer write: `ed6c6ee50b75e2901b58dc1150e783f273bf038e`.
- Candidate branch `rotator/m2-go-compat-transport-20261206` HEAD: `8e3cd3b9474d7be26b474285934c87d8bff256cb`.
- PR #2: open, draft, unmerged; base `main` at the exact live main SHA; head equals the candidate SHA.

## Independent diff and scope review

GitHub compare from `261827bf45fe4e018c10a03d35f90d1c5f690f0e` to `8e3cd3b9474d7be26b474285934c87d8bff256cb` reports 13 commits ahead, 0 behind. The only changed paths are:

- `crates/core-protocol/src/device.rs`
- `crates/core-protocol/src/signing.rs`
- `crates/core-protocol/src/transport.rs`
- `crates/core-protocol/src/verify.rs`
- `fixtures/m2/signing_vectors.json`

All are inside the active M2 `allowed_paths`; no Cargo manifest, dependency, license, parity matrix, or acceptance file changed. I found no KEEP deletion or downgrade in the candidate diff. No production or test files were modified by this REVIEWER.

## Exact-candidate CI verification

- Workflow: Rust Fast CI; run [47686694065](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47686694065).
- Event: `pull_request`; run status/conclusion: `completed/success`.
- Run `head_sha`: `8e3cd3b9474d7be26b474285934c87d8bff256cb`, exactly equal to candidate branch and PR #2 head.
- Required job `146199714723`: `completed/success`.
- Verified successful steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory checks. Cargo-deny reports advisories, bans, licenses, and sources all OK.
- Job log test totals: core-model 17 passed; core-protocol 31 passed; parity-cli unit 1 passed; CLI integration 5 passed. M1/M2 fixture verification ran.
- This CI evidence is automated synthetic/Fake Transport evidence only; it does not establish live-upstream or physical-device verification.

## Independent confirmation of AUD-M2-009

The audit report `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit4.md` is present at report commit `911e43c45d3ce921e347513598d2973e04ab26c3`; its candidate SHA, base SHA, PR head, exact-head run, and scope all match the refs independently fetched above.

I independently confirmed the reported behavioral mismatch:

- Rust candidate `crates/core-protocol/src/signing.rs`, `validate_timestamp_query`, PlaybackV5 branch: it collects all decoded `_rticket` pairs, requires exactly one, rejects `ts`, and validates a positive integer. It does not require at least two decoded query components.
- Pinned Go Core checkpoint: `xiaobei206/beixiaoguo-core` at `b4e4685d1f41246b2d418c68322853c4b88a3541`. In `v103_signer.go`, `splitV103PlaybackQuery` executes `parts := strings.Split(raw, "&")` and rejects `len(parts) < 2` before parsing components.
- Therefore `POST https://api.example.invalid/novel/player/video_detail/v1/?_rticket=2000` is classified as PlaybackV5 by Rust and currently passes the Rust PlaybackV5 timestamp validator, while Go rejects the one-component query.
- The nearby Rust test verifies route classification for this URL only; it does not invoke timestamp validation. The exact-head CI is green but does not cover this acceptance gap.

## Reviewer disposition

**RETURN_TO_DEVELOPER_PATCH. M2 is not accepted and PR #2 must not be merged.**

Required focused repair, without expanding scope:

1. In PlaybackV5 timestamp validation, reject decoded query component lists with fewer than two components before accepting the ticket.
2. Preserve the existing exactly-one positive `_rticket` and no-`ts` requirements.
3. Add a regression that proves the one-component URL fails validation and a valid two-component PlaybackV5 URL still succeeds; include a synthetic fixture/parity-cli check where appropriate.
4. Run `parity-cli verify-m1` and `verify-m2`, obtain Rust Fast CI completed/success on the new exact candidate SHA, then hand to an independent AUDITOR.
5. Keep M2 allowed crates/paths and every KEEP unchanged. Do not read `lvguo-core`; no new source reference is needed.

Finding ledger: AUD-M2-009 remains open (P2). No P0/P1 was identified by the audit on this candidate. Global AUD-M0-002 remains an unresolved mandatory pre-Release source-rights gate. No acceptance, merge, tag, or Release is authorized.

Failure counters are preserved, not reset: `root_attempt_count=20`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=1`, `last_deep_replan_at_root_attempt_count=0`. This reviewer decision does not double-count the same audit finding. The same-root streak is below the three-failure route-switch threshold.

## Next role

**DEVELOPER / PATCH**, same `M2-PROTOCOL-DEVICE-SIGN-001` work item and failure group.
