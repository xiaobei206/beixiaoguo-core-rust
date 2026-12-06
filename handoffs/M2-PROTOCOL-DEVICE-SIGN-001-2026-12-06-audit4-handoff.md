# M2 independent audit handoff to REVIEWER — 2026-12-06

## Authoritative candidate snapshot

- Live `main` HEAD/base: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate code SHA / PR #2 head: `8e3cd3b9474d7be26b474285934c87d8bff256cb`.
- PR #2 remains open, draft, and unmerged; it is based on the live main SHA.
- Compare: 13 commits ahead, 0 behind. Changed paths are exactly `device.rs`, `signing.rs`, `transport.rs`, `verify.rs`, and `fixtures/m2/signing_vectors.json`, all within the active M2 allowlist.
- Pinned Go Core checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`.

## Exact candidate CI

- Rust Fast CI run [47686694065](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47686694065): `completed/success`; event `pull_request`; exact `head_sha` equals the candidate.
- Required job `146199714723`: completed/success. Panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory steps passed.
- Test counts: core-model 17, core-protocol 31, parity-cli unit 1, CLI integration 5. M1/M2 fixture verification ran. All checks are automated and synthetic/Fake Transport; no live-upstream or physical-device claim is made.

## Audit outcome

- Independent report: `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit4.md`.
- Report commit: `911e43c45d3ce921e347513598d2973e04ab26c3`.
- Findings `AUD-M2-001` through `AUD-M2-008` appear fixed on the current candidate.
- New open finding: `AUD-M2-009` P2 — Rust PlaybackV5 timestamp validation accepts a query containing only one `_rticket` pair, while pinned Go `splitV103PlaybackQuery` rejects queries with fewer than two components. Reproduction: `POST https://api.example.invalid/novel/player/video_detail/v1/?_rticket=2000`. The current route-classification unit test does not call timestamp validation, so the gap is not covered.
- No P0 or P1 remains on this candidate. Global `AUD-M0-002` remains a mandatory pre-Release source-rights gate.
- No production code or tests were modified by this AUDITOR. M2 remains unaccepted; do not merge PR #2.

## Counter ledger

- Prior authoritative counters: `root_attempt_count=19`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`.
- This independent audit found one additional engineering defect. Record `root_attempt_count=20` and `same_root_failure_streak=1`; preserve all other counters and the existing `failure_group_id=M2-PROTOCOL-DEVICE-SIGN-001`. No strategy switch threshold is reached.

## Next role: REVIEWER / REVIEW

Independently re-fetch the live refs, candidate diff, exact-head CI, and report commit `911e43c45d3ce921e347513598d2973e04ab26c3`. Confirm the one-component PlaybackV5 mismatch against the pinned Go source and route the same M2 work item back to **DEVELOPER / PATCH** with the precise `AUD-M2-009` repair. Preserve all M2 allowlists, KEEP rows, MIT-only, and clean-room restrictions. Do not merge, mark M2 accepted, or read `lvguo-core`.
