# M2 independent AUDITOR handoff to REVIEWER — 2026-12-06

## Authoritative candidate snapshot

- Live main/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate SHA / PR #2 head: `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- PR #2 is open, draft, unmerged; base equals live main; head equals candidate.
- Main-to-candidate compare: 19 commits ahead / 0 behind; exactly five changed paths, all within the authorized M2 scope: `device.rs`, `signing.rs`, `transport.rs`, `verify.rs`, and `fixtures/m2/signing_vectors.json`.
- Incremental compare from previous audited candidate `83b6dedbcf8ebd39bccb372665bf907f6e560b3c`: two commits ahead / zero behind; only `crates/core-protocol/src/signing.rs` changed.

## Audit outcome

- Independent report: `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit7.md`.
- Report commit SHA: `c1950d34a02fd28d64f12311f573557f9b5fbf78`.
- `AUD-M2-011`: **VERIFIED_FIXED**. Rust signer rejects empty, leading/trailing whitespace, over-128-byte and Unicode-control DeviceIDs before route/backend invocation, matching the pinned Go `V103Signer.Sign` precondition. Anonymous pre-registration DeviceProfile semantics remain intact.
- Regression tests prove anonymous rejection with zero backend calls, invalid registered IDs with zero backend calls, and valid registered signing with exactly one backend call.
- M2-scoped P0=0, P1=0, open P2=0.
- Global `AUD-M0-002` remains OPEN as a mandatory pre-Release source-rights gate.
- No production code or tests were modified by this AUDITOR; no KEEP was removed, skipped or downgraded; no `lvguo-core` source was read.

## Exact-head CI

- Rust Fast CI run [47691757865](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47691757865): `completed/success`, event `pull_request`.
- Run `head_sha` exactly equals `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- Required job `146215639907`: completed/success; release panic/unsafe policy, Format, Clippy, Build, Test and dependency advisories/bans/licenses/sources all passed.
- Test totals: core-model 17, core-protocol 38, parity-cli unit 1, CLI integration 5; **61 passed / 0 failed**. CLI tests verified default and explicit M1/M2 fixture directories.
- Evidence is GitHub Actions with synthetic fixtures/Fake Transport only; no live-upstream or physical-device claim.

## Counter ledger

Preserve unchanged: `root_attempt_count=22`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`. The preceding format-only engineering failure remains recorded; the rustfmt-only follow-up candidate passed exact-head CI. This audit adds no failure and resets no counter.

## Next role: REVIEWER / REVIEW

Independently re-read live refs, PR #2, compare/diff, this audit report and exact-head run/job/log. Confirm `AUD-M2-011` and decide whether M2 meets the ROADMAP exit criteria. The current `docs/PARITY_ACCEPTANCE.md` M2 row is still PENDING; do not describe M2 as accepted until Reviewer records the evidence and disposition. If accepted, Reviewer may merge PR #2, update the acceptance evidence and create the next M3 DEVELOPER work item in ROADMAP order. Keep global `AUD-M0-002` open. No Tag or Release is authorized.

- Completed role: AUDITOR.
- Result: AUDIT PASS, pending independent REVIEWER.
- Next role: REVIEWER.
- Next mode: REVIEW.
