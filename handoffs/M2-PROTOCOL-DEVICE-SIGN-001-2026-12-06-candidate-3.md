# M2 developer candidate 3 — 2026-12-06

## Remote snapshot
- Repository: xiaobei206/beixiaoguo-core-rust
- main HEAD/base SHA: 261827bf45fe4e018c10a03d35f90d1c5f690f0e
- Candidate branch: rotator/m2-go-compat-transport-20261206
- Candidate branch/PR #2 head: 26f3526cd7f9287f59b61e2e17c8a784c485e307
- PR #2: https://github.com/xiaobei206/beixiaoguo-core-rust/pull/2 (open, draft; latest metadata reports base SHA 261827...)
- Role: DEVELOPER; Milestone/work item: M2 / M2-PROTOCOL-DEVICE-SIGN-001.

## Work preserved in this candidate
- crates/core-protocol/src/transport.rs: bounded request/response transport contract, method/header/HTTP(S) validation, checked overall deadline, concurrent exchange slots, request budget charge per exchange, bounded same-origin unsigned read-only redirect behavior, ambiguous Location rejection, adapter redirect detection, and synthetic Fake Transport adversarial tests. Removed duplicated malformed trailing source from stale PR #1 branch.
- crates/core-protocol/src/device.rs: Go-compatible QueryEscape space handling (+) while literal plus stays %2B; activation test contains both values.
- crates/core-protocol/src/signing.rs: strict numeric-ID POST V103 comment-list endpoint classification as PlaybackV5 with negative vectors.
- Only crates/core-protocol/** was changed; no production acceptance claims and no merge. Main docs/PARITY_ACCEPTANCE.md is untouched/PENDING. No lvguo-core source was read. MIT-only and all KEEP rows preserved.

## Recent failed exact-head workflow runs
- Run 47682821802, SHA 34cba13d632a2d279bec3121174ff4ec5b43e563: Format failure (rustfmt layout in device/transport and trailing blank line).
- Run 47682921429, SHA faef64bd86ddb1db8ed600a95f1b857e87e1aaff: Format failure (token-byte match layout).
- Run 47683044998, SHA 673f6bb99517b5b33f9b0719506dfc7c02f13db2: Format passed; Clippy failed on unnecessary_lazy_evaluations, manual_pattern_char_comparison, and if_same_then_else.
- Run 47683155478, SHA 629aed849c0cd70ffe6646e2feb9a82051646501: Format failed because the URL authority find(['/', '?']) call needed to be on one line.
- The latter formatting defect was fixed in commit 26f3526cd7f9287f59b61e2e17c8a784c485e307.
- At this checkpoint, a new Actions run for the latest SHA had not yet appeared in the REST listing / exact commit workflow lookup. Re-query Actions and do not claim current CI success.

## Append-only failure accounting
- Prior state counter baseline: root_attempt_count=10, strategy_switch_count=1, infra_failure_count=1.
- Four new candidate CI failures above were engineering failures, not infra failures, so the next state ledger records root attempts 14, preserves strategy switches 1 and infra failures 1, and preserves the total historically.
- The sequence of root categories was Format, Format, Clippy, Format; current same-root streak is 1 (Format). The same-root threshold of three was not hit for one root. Deep replan threshold is 50; prior deep replan count marker remains 0.

## Required next steps
1. Re-read live refs, PR #2 head and Actions; confirm a run binds exactly to 26f3526cd7f9287f59b61e2e17c8a784c485e307 or newer branch HEAD.
2. If CI fails, inspect full logs, fix automatically and keep this work item with DEVELOPER; never treat a stale success as proof. If the third consecutive failure has the same root cause, materially switch route per docs/ROTATOR_AUTOMATION_POLICY.md.
3. Once exact-head Rust Fast CI is completed/success, verify it exercised Format, Clippy, Build, Test, dependency-license/advisory. Confirm M1/M2 fixture tests from logs. Then update the state and hand off to AUDITOR for independent review of the exact candidate SHA.
4. Do not merge either PR or advance to REVIEWER before an independent audit. Global pre-Release AUD-M0-002 remains a blocker.
