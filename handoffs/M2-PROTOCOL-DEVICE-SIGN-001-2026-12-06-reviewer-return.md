# M2 REVIEWER return-to-DEVELOPER handoff — 2026-12-06

## Independent live snapshot
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Live `main` HEAD/base: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`
- `rotator-state` HEAD before this handoff: `fbde812c669c7f6f18d7a101c94e83877b32895d`
- Candidate / PR #2 head: `26f3526cd7f9287f59b61e2e17c8a784c485e307`
- PR #2 remains open, draft, base `main` at `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Independent compare: base...candidate = 8 commits ahead, 0 behind; changed paths are only `crates/core-protocol/src/device.rs`, `crates/core-protocol/src/signing.rs`, and `crates/core-protocol/src/transport.rs`, within the active M2 allowlist.
- Exact candidate CI: Rust Fast CI run [47683246903](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47683246903), event `pull_request`, completed/success, head SHA exactly equals candidate. Job `146188903852` passed panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks. Reported test counts: core-model 17, core-protocol 23, parity-cli unit 1, CLI integration 5. No live-upstream or physical-device verification is claimed.
- I independently inspected the report and candidate source, including `signing.rs` query routing/timestamp validation and `transport.rs` bracketed-host parsing.

## Reviewer decision: return to DEVELOPER
**M2 is not accepted. Do not merge PR #2.** The independent report `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit.md` (audit commit `99f78536a863694a3f549fb979d3ac17d2b3ed9e`) accurately identifies two P1 parity defects and one M2 P2 URL-validation defect:

1. **AUD-M2-001 P1 — query decoding mismatch.** `family_for_request` calls `query_has_key` / `query_has_pair` on raw query text, while Go's `url.QueryUnescape` semantics decode names and pair values. For example, `%74s=1&_rticket=1000` is not treated as `ts` by Rust and can select the wrong signing family. Implement decoded query classification, reject malformed percent encoding consistently, preserve original signing input/order, and add encoded-key/value regression vectors.
2. **AUD-M2-002 P1 — duplicate/malformed Legacy timestamp parameters.** `validate_timestamp_query` uses `split('&').filter_map(split_once('='))`, silently dropping malformed components, and checks only the final literal `ts` / `_rticket` pair. It therefore accepts inputs containing an earlier duplicate `ts` which Go rejects. Validate every component and decoded key; reject duplicate `ts`/`_rticket`, malformed components, and encoded duplicates. Add focused tests.
3. **AUD-M2-003 P2 — malformed bracketed host.** `parse_absolute_url` only checks allowed characters inside `[...]`; it does not parse an IPv6/IPvFuture literal. `https://[not-ipv6]/v1` passes. Validate bracketed literals and ports with a well-tested parser or strict grammar, review MSRV/license impact if adding a dependency, and test valid IPv6 plus malformed bracket cases.

Keep every M2 KEEP row; do not broaden signing endpoint allowlists or reduce existing tests. Work only within the existing state `allowed_paths` / `allowed_crates`. Preserve MIT-only licensing and do not read `lvguo-core`.

## CI and history
- Candidate CI is green, but this does not override the failing independent audit.
- Current main's previous `workflow_dispatch` run `47681573377` for SHA `261827bf45fe4e018c10a03d35f90d1c5f690f0e` concluded failure; candidate #2's exact-head run is separate and successful. Recheck current main/ref state and exact-head CI after the repair.
- Historical failure counters remain append-only. Prior ledger was `root_attempt_count=14`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=1`; record this audit rejection as one new engineering failure attempt (root count 15), without clearing any previous attempts or switching strategy absent the three-consecutive-same-root threshold.
- No production code or tests were modified in this REVIEWER round. No acceptance row was changed. Global `AUD-M0-002` remains an open mandatory pre-Release source-rights gate.

## Next role
- **DEVELOPER / PATCH**, work item and failure group remain `M2-PROTOCOL-DEVICE-SIGN-001`.
- Repair the three findings, add regressions/fixtures as applicable, run `parity-cli verify-m1` and `parity-cli verify-m2`, obtain completed/success Rust Fast CI bound to the exact candidate SHA, then hand back to **AUDITOR** for a fresh independent review. REVIEWER does not self-advance M2.
