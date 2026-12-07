# Independent Reviewer decision — ROTATOR-OPS-P2-001 / PR #1

- Review date: 2026-12-07 UTC.
- Role: REVIEWER; this is a separate disposition after the read-only AUDITOR report.
- Repository: `xiaobei206/beixiaoguo-core-rust`.
- Main at review: `e5c99a51d8f09bd0754a489dc82150191d47773b`.
- Rotator-state parent before this checkpoint: `65e02926fa62dc6324cb75d0e789cec769ccb4d8`.
- PR #1: `rotator/m2-transport-hardening-20261206`, exact live head `498998106d8d5ac44b4c2c1d4151dfd4060efcce`.
- Audit report: `audits/ROTATOR-OPS-P2-001-PR1-audit-2026-12-07.md`, report commit `06beb2b2da6d3b209e1b5c89047fef5a040bcdb7`.
- Exact-head CI: Rust Fast CI run `47681645264`, job `146183825849`, completed/failure. The Format step failed; Clippy, Build, Test and dependency license/advisory steps were skipped.

## Decision

**CLOSE PR #1 AS OBSOLETE / REDUNDANT; DO NOT MERGE.**

I independently verified the audit's material evidence against the exact PR head and current `main`:

1. The PR branch's `crates/core-protocol/src/transport.rs` is 2,835 lines and repeats `validate_request` at lines 276, 921, 1558 and 2203; `parse_absolute_url` at 354, 999, 1636 and 2281; `resolve_redirect` at 437, 1083, 1719 and 2365; and `mod tests` at 499, 1145, 1781 and 2427. The exact-head CI failed at Format because the Rust source could not be parsed.
2. The PR copy's `validate_request` checks URL shape but does not require HTTPS for signed requests. Current `main` explicitly rejects signed non-HTTPS URLs with `SignatureInvalid` (`transport.rs:300-306`).
3. The PR copy accepts bracketed authorities without validating their contents as an IPv6 literal. Current `main` parses the literal as `std::net::Ipv6Addr` before accepting it (`transport.rs:397-402`).
4. The device-fixture constructor correction is already present on current `main` (`device.rs:960`), so that change is redundant too.

The branch does not contain a remaining M2 KEEP that needs to be ported. Its duplicated/unparsable transport code and security regressions make it unsuitable for merging or incremental repair. This is a disposition of the PR, not deletion of its history.

## Executed action

- Re-fetched PR #1 immediately before the write and confirmed it was still open, unmerged, and at the exact reviewed head above.
- Posted the Reviewer rationale as PR conversation comment `7473146042`.
- Closed PR #1 unmerged. A fresh read confirms `state=closed`, `merged=false`, and unchanged head `498998106d8d5ac44b4c2c1d4151dfd4060efcce`.
- Fresh repository inventory after closure: 8 branch refs and 0 open PRs. No branch ref was deleted, force-moved, or rewritten.

## M4 status cross-check

The requested M4 PR #4 is already closed and merged; it is not an open continuation target and must not be reopened or replaced.

- M4 code SHA: `36acb166f3c40148f941440d512a6366c7cdbd56`.
- PR #4 reviewed head: `3f3c41b9422679f897fb4e181ab6d907602f35e8`.
- PR #4 merge SHA: `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`.
- Exact code-SHA Rust Fast CI #47753015330 / job 146409991525: completed/success; panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory all succeeded; 187 passed / 0 failed.
- Exact PR-head Rust Fast CI #47753147625 / job 146410400520: completed/success with the same required steps; 187 passed / 0 failed.
- The current `docs/PARITY_ACCEPTANCE.md` has the final append-only M4 acceptance row, referencing independent audit report commit `7404234c9ecece985c79b48abe5decd4f5ff9265` and Reviewer report commit `d248b914ad3fe7b73b15baaece7a9589f6f93ff3`. M4-scoped P0/P1/P2 are 0.
- `PM-CATALOG-017` remains an M6 KEEP; global `PM-FIXTURE-029` remains pending; `AUD-M0-002` remains a mandatory pre-Release rights gate. Production Legacy signing and Android/iOS host CSPRNG wiring remain unproven.

## Remaining hard block — safe branch cleanup

The current inventory still has six non-permanent refs:
- `rotator/m2-go-compat-transport-20261206`
- `rotator/m2-go-parity-fixes-20261206`
- `rotator/m2-transport-hardening-20261206` (PR #1 branch; closed, retained)
- `rotator/m3-catalog-api-parity-20261206`
- `rotator/m4-playback-drm-20261206`
- `rotator-m2-payload-staging`

The connected GitHub tools expose ref reads and ref updates, but no safe DELETE-ref operation. Force-updating or repointing refs is not deletion and is prohibited. Some refs also require an explicit uniqueness/semantic comparison before deletion. Therefore `ROTATOR-OPS-P2-001` remains unresolved and **M5 branch creation remains blocked**. Do not create M5 until an authorized safe deletion path is available, each candidate is re-fetched immediately before mutation, and a new inventory proves the repository has only `main`, `rotator-state`, and at most one active Milestone branch.

## Next role

REVIEWER / GOVERNANCE_CLEANUP. Obtain or use a genuinely authorized safe ref-deletion capability; do not start M5 prematurely. Once the invariant is restored, hand off to DEVELOPER for one batched M5 work item.
