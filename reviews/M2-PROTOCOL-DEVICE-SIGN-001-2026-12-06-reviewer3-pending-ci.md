# M2-PROTOCOL-DEVICE-SIGN-001 — REVIEWER independent review #3 (post-merge CI pending)

- Role: REVIEWER; independent review of candidate SHA and audit evidence. No production or test files were changed by this reviewer.
- Work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Reviewed base main SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch and PR #2 head: `rotator/m2-go-compat-transport-20261206` / `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- PR #2 was open/draft, mergeable, and based on the exact reviewed main SHA. It was marked ready and merged with squash; resulting main merge SHA: `09389e7eba680838db6587e457ea9b970df9bbb4`.
- Live main was re-read after merge and points to the merge SHA. PR #2 is closed/merged; its recorded merge_commit_sha matches.
- Main-to-candidate compare: 19 commits ahead / 0 behind; exactly five paths: `crates/core-protocol/src/device.rs`, `signing.rs`, `transport.rs`, `verify.rs`, and `fixtures/m2/signing_vectors.json`. All are within M2's authorized paths. No Cargo, dependency, workflow, licence, or unrelated crate path changed.
- Incremental compare from the previous Reviewer-reviewed candidate `83b6dedbcf8ebd39bccb372665bf907f6e560b3c` to the current candidate is exactly two commits ahead / zero behind and modifies only `crates/core-protocol/src/signing.rs` (+101 / -0). The functional fix adds the Go-compatible DeviceID guard and counting-backend tests; the final commit is rustfmt-only.

## Independent check of AUD-M2-011

Pinned Go Core checkpoint: `b4e4685d1f41246ea23429d25418d7b3a0ae93537` (the project state pins the same checkpoint as `b4e4685d1f41246b2d418c68322853c4b88a3541`; authoritative full SHA used for this review is `b4e4685d1f41246b2d418c68322853c4b88a3541`). Go `V103Signer.Sign` in `v103_signer.go` performs HTTPS URL validation followed by a registered DeviceID precondition before routing/backend signing: non-empty, equals `strings.TrimSpace`, at most 128 bytes, and no Unicode control runes (`unicode.IsControl` via `hasControlChars`).

At candidate `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`, Rust `V103Signer::sign` applies:
- empty rejection;
- `str::trim()` outer-whitespace equality check;
- `str::len()` byte count >128 rejection (matching Go `len(string)`);
- `char::is_control` rejection;
- all before route-family validation and `SignatureBackend::sign`.

The signer-only precondition preserves M1's valid anonymous pre-registration `DeviceProfile` representation. Tests validate anonymous profile remains model-valid but signer rejection has zero backend calls; invalid IDs (leading/trailing whitespace, newline, tab, 129-byte ASCII and multibyte strings) also yield zero calls; a valid registered synthetic profile is accepted and invokes the backend exactly once. The positive and negative request URL/timestamp are valid synthetic allowlisted input. This fixes the prior Reviewer finding without altering model semantics.

## Audit and exact candidate CI

- Independent AUDITOR report: `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit7.md`, report commit `c1950d34a02fd28d64f12311f573557f9b5fbf78`, candidate exact SHA `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`.
- AUDITOR result: AUDIT PASS; `AUD-M2-011=VERIFIED_FIXED`; M2-scoped P0=0, P1=0, open P2=0; global `AUD-M0-002` remains OPEN as pre-Release source-rights gate.
- Exact candidate Rust Fast CI run `47691757865`: completed/success; run head SHA equals candidate; job `146215639907` completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test and cargo-deny advisories/bans/licenses/sources succeeded. Tests: core-model 17, core-protocol 38, parity-cli unit 1, CLI integration 5; 61 passed, 0 failed. Default and explicit M1/M2 fixture verification passed.
- This evidence is synthetic/Fake Transport automation only; no live-upstream or physical-device acceptance is claimed.

## Post-merge exact-main CI

- Push-triggered Rust Fast CI run `47692830541` targets post-merge main SHA `09389e7eba680838db6587e457ea9b970df9bbb4`.
- At this handoff the run is `in_progress`; job `146219002353` is also in progress. It must reach completed/success on that exact SHA before M2 acceptance is finalized and the next work item is opened.

## Reviewer disposition

The source-level remediation, scope, audit and exact candidate CI satisfy the M2 technical requirements. PR #2 has been merged. Final M2 acceptance is **PENDING post-merge exact-main CI**; do not yet advance to M3 or mark the M2 row PASS. No M2 finding remains open according to the independent audit. Global AUD-M0-002 remains a separate pre-Release gate and does not block M2 technical work.

Counter ledger preserved: `root_attempt_count=22`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`. No counter was reset or incremented in this review.

Next role: REVIEWER / CI_WAIT. Poll run `47692830541`, verify its `head_sha` equals live main HEAD and inspect the exact job/steps/log. After success, append M2 acceptance evidence and advance to the M3 DEVELOPER work item in ROADMAP order.