# M4-PLAYBACK-DRM-001 — Final independent REVIEWER decision

- Role: **REVIEWER** / mode **REVIEW**.
- Decision: **M4 TECHNICAL ACCEPTANCE PASS; approve merging PR #4 at the verified head below**, with one explicit repository-governance P2 follow-up that blocks M5 branch creation until safely resolved.
- Live `main`: `fb664cc0aa7151a9e4f2dd15b89a9089330d4ddd`.
- Code-bearing candidate SHA: `36acb166f3c40148f941440d512a6366c7cdbd56`.
- Exact current PR #4 head: `3f3c41b9422679f897fb4e181ab6d907602f35e8`.
- PR #4: `rotator/m4-playback-drm-20261206` → `main`, open and draft at review start.
- Independent audit report: `audits/M4-PLAYBACK-DRM-001-2026-12-06-reaudit-36acb16.md`, commit `7404234c9ecece985c79b48abe5decd4f5ff9265`, result `AUDIT_PASS_WITH_P2_FOLLOW_UPS`.
- Pinned Go Core behavior checkpoint: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`.

## Independent verification

1. Re-read the live `main` and `rotator-state` heads, the M4 policy/agent/prompt/roadmap, `docs/PARITY_MATRIX.md`, `docs/PARITY_ACCEPTANCE.md`, the current PR metadata and changed-file list, the audit report, and the current candidate/source provenance.
2. Compared live base `fb664cc0aa7151a9e4f2dd15b89a9089330d4ddd` to PR head `3f3c41b9422679f897fb4e181ab6d907602f35e8`. The current PR diff contains 21 paths and is scoped to the M4 playback crate, parity CLI, Cargo membership/lock, synthetic M4 fixtures/provenance and the authorized acceptance ledger. No workflow, license, or out-of-scope business paths are changed. The existing PR has 99 historical commits; this review does not rewrite history. Squash merge is selected to avoid importing those internal commits as 99 mainline commits.
3. Re-queried live Actions/check-runs for both the code-bearing SHA and the current PR head:
   - Code SHA `36acb166f3c40148f941440d512a6366c7cdbd56`: Rust Fast CI run `47753015330`, job `146409991525`, completed/success.
   - Current PR head `3f3c41b9422679f897fb4e181ab6d907602f35e8`: Rust Fast CI run `47753147625`, job `146410400520`, completed/success.
   - On both jobs, release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory steps are success. Suite total: 187 passed / 0 failed. The skipped M0-seed reporting step is not a required M4 check. The local container has no `cargo`/ `rustc`; no local-pass claim is made.
4. Verified the audit's M4 KEEP disposition: PM-PLAYBACK-023 route/terminal-error/budget/DTO behavior; PM-PLAYBACK-024/030 key-material association, lifetime and redaction; PM-IDENTITY-025 generation/TTL/single-flight/owner-waiter cancellation/invalidation/close/late-result behavior; VideoTab bounded origin failover after identity refresh; full synthetic Passport → resolver/transport → V103 route → Dynamic/DASH → selection/diagnostics/key E2E; and the seven-fixture provenance hashes. The independent audit reports M4-scoped P0=0, P1=0, P2=0. I found no evidence supporting another M4 code remediation commit.
5. The acceptance ledger contains the M3 final independent Reviewer row and an M4 developer-candidate row, but the M4 row still predates the independent audit result. The post-merge state update must append an M4 final row recording this review, exact CI evidence and the actual merge SHA without rewriting historical rows.

## P2 disposition — ROTATOR-OPS-P2-001

**Accepted as an explicit non-blocking follow-up for merging M4; not resolved and not waived for M5.**

The live branch list still contains the two permanent branches plus the M4 branch and stale M2/M3/staging refs; draft PR #1 remains open. The audit's live comparison found four unique commits on its head, including changes in `crates/core-protocol/src/device.rs` and `transport.rs`. Deleting that branch or closing/discarding the PR based on age/name would risk losing work. The available GitHub connector has no delete-ref operation, so I did not mutate or force-delete any ref.

- Owner: repository maintainer / Reviewer.
- Target: **before creating any M5 development branch**.
- Required condition: review PR #1's four unique commits, decide what must be preserved, use an authorized ref-management path to retain/close the old PR deliberately and delete only refs proven redundant, then re-query all branch refs/open PRs. M5 branch creation remains blocked until the two-permanent-plus-one-active layout has been safely restored.
- This P2 does not invalidate the scoped M4 code, exact CI, or independent audit and therefore does not block the M4 merge itself.

## Retained gates

- `PM-CATALOG-017` remains an M6 KEEP.
- Global `PM-FIXTURE-029` remains `PENDING_FIXTURE_AUDIT`.
- `AUD-M0-002` source-rights/relicense review remains mandatory before public Release.
- Production Legacy signing is absent and the Legacy route remains gated.
- Android/iOS default-phone OS-CSPRNG wiring remains unproven.
- All tests are synthetic/offline; no live-upstream, production-account, physical-device or physical-playback acceptance is claimed.

## Merge instruction

Mark PR #4 ready, then squash-merge with expected head `3f3c41b9422679f897fb4e181ab6d907602f35e8`. If GitHub reports that the head changed or merge fails, re-read the live PR and do not force. After merge, verify the new main SHA, append the final M4 acceptance row with the actual merge SHA, and persist the branch-governance P2 as the hard prerequisite for M5.
