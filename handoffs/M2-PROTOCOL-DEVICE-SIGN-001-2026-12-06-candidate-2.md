# M2 developer candidate 2 — 2026-12-06

## Live refs
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Current `main` HEAD at checkpoint: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`
- Candidate branch: `rotator/m2-go-compat-transport-20261206`
- Candidate HEAD: `629aed849c0cd70ffe6646e2feb9a82051646501`
- PR #2: https://github.com/xiaobei206/beixiaoguo-core-rust/pull/2 (open, draft)
- Base SHA on PR: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`
- Role remains DEVELOPER; Milestone/work item remains M2 / `M2-PROTOCOL-DEVICE-SIGN-001`.

## Candidate changes (M2 allowed paths only)
- `crates/core-protocol/src/transport.rs`: transplanted the valid bounded HTTP client and redirect policy/tests from the prior draft branch but removed its duplicated, malformed tail. Current implementation validates HTTP(S) target, method and headers; enforces request/response limits, one deadline, concurrency slots and per-exchange request budget; only permits same-origin redirects for unsigned bodyless read-only requests; rejects ambiguous Location and adapter-followed redirects. Adversarial Fake Transport tests are retained.
- `crates/core-protocol/src/device.rs`: activation and registration URL query encoding now emits `+` for spaces in Go `url.QueryEscape` style; literal `+` remains `%2B`. The activation regression vector includes both a space and literal plus.
- `crates/core-protocol/src/signing.rs`: the exact POST route `/novel/commentapi/comment/list/{numeric-id}/v1/` maps to PlaybackV5; nonnumeric IDs and GET on this route are rejected by the added tests.
- No KEEP row was removed or weakened. No lvguo-core source was read. No acceptance ledger has been changed.

## Exact-head CI and remediation history
- `47682821802`, head `34cba13d632a2d279bec3121174ff4ec5b43e563`: failed Format; rustfmt differences in device/transport and an extra trailing blank line.
- `47682921429`, head `faef64bd86ddb1db8ed600a95f1b857e87e1aaff`: failed Format; `is_token_byte` match alignment still differed from rustfmt.
- `47683044998`, head `673f6bb99517b5b33f9b0719506dfc7c02f13db2`: Format passed; Clippy failed on `unnecessary_lazy_evaluations`, `manual_pattern_char_comparison`, and `if_same_then_else` in transport.
- Fixed these Clippy findings in candidate commit `629aed849c0cd70ffe6646e2feb9a82051646501`.
- Exact-head Rust Fast CI run `47683155478` URL: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47683155478. At handoff creation it was still in progress; its final status must be re-read. Do not claim CI green unless run is completed/success and `head_sha` exactly equals candidate HEAD.

## Next actions
1. Re-read live `main`, rotator-state and PR #2 heads; poll run `47683155478` and inspect each failed step/log if unsuccessful.
2. Continue automatic repair on the same M2 work item; run the M1 and M2 parity CLI fixture commands under the successful CI and preserve all KEEP contracts.
3. Keep M2 acceptance PENDING. DEVELOPER must not self-audit or self-approve the PR. When exact candidate CI is green, persist evidence, set role AUDITOR, and independently audit this exact candidate SHA.
4. Do not merge PR #1 or PR #2 from the DEVELOPER role. PR #1 is stale and based on `d1049c69...`; PR #2 is the current candidate based on `261827bf...`.
5. Preserve the global pre-Release rights gate `AUD-M0-002`; no Release is authorized while it remains open.

## Counter reconciliation
- Existing remote `root_attempt_count=10`, `strategy_switch_count=1`, and `infra_failure_count=1` were preserved as the baseline.
- Three failed candidate CI attempts above are engineering failures, not infrastructure failures: two Format failures and one Clippy failure. The next ledger snapshot records cumulative root attempts as 13; no counter is reset.
- The most recent root cause category at this checkpoint is Clippy, so `same_root_failure_streak=1`; the three-failure route-switch threshold has not been reached for this root cause. Last deep replan remains 0; threshold is 50.
