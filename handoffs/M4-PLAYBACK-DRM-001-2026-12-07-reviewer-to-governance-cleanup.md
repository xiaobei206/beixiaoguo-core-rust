# M4 Post-merge → Repository Governance Cleanup Handoff

Work item: `M4-PLAYBACK-DRM-001` — technically accepted and merged.  
Current role/mode: **REVIEWER / GOVERNANCE_CLEANUP**.  
Next milestone: M5, but creation of any M5 branch or PR is blocked by `ROTATOR-OPS-P2-001`.

## Verified M4 completion

- Current `main`: `e5c99a51d8f09bd0754a489dc82150191d47773b`.
- M4 code SHA: `36acb166f3c40148f941440d512a6366c7cdbd56`; exact Rust Fast CI #47753015330 / job #146409991525 completed/success, 187 passed / 0 failed.
- Reviewed PR #4 HEAD: `3f3c41b9422679f897fb4e181ab6d907602f35e8`; exact Rust Fast CI #47753147625 / job #146410400520 completed/success, 187 passed / 0 failed.
- Independent Auditor report: `audits/M4-PLAYBACK-DRM-001-2026-12-06-reaudit-36acb16.md`, report commit `7404234c9ecece985c79b48abe5decd4f5ff9265`; `AUDIT_PASS_WITH_P2_FOLLOW_UPS`, M4-scoped P0/P1/P2 all zero.
- Independent Reviewer report: `reviews/M4-PLAYBACK-DRM-001-2026-12-06-reviewer-final.md`, commit `d248b914ad3fe7b73b15baaece7a9589f6f93ff3`; approved merge at that exact PR head with the governance P2 explicitly retained.
- PR #4 was squash-merged at `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`; exact merge CI #47754815380 / job #146415662662 passed (187/0).
- Lockfile reconciliation at `6909d726887ec2860bd75f3ee8322996a22a0bcd` passed Rust Fast CI #47754837935 / job #146415892753 (187/0).
- The current `main` commit `e5c99a51d8f09bd0754a489dc82150191d47773b` only appends the final row to `docs/PARITY_ACCEPTANCE.md`; the final M4 row is present and prior evidence rows remain preserved. This docs-only commit has no separate Rust CI run; merge and reconciliation code SHAs have their own green runs.

The M4 implementation covers PM-PLAYBACK-023, PM-PLAYBACK-024/030, the M4 scope of PM-IDENTITY-025, route/error/request-budget boundaries, Passport → resolver/transport → V103 → Dynamic/DASH parse/selection/diagnostics/key derivation, JSON/null/omitempty and redaction, cancellation/publication races, and seven independently verified fixture provenance hashes. Synthetic/offline only; no live service, real account, production key, physical-device or physical-playback claim. Keep PM-CATALOG-017 as an M6 KEEP, global PM-FIXTURE-029 pending, and AUD-M0-002 mandatory before public Release. Production Legacy signing and Android/iOS app-host CSPRNG wiring remain unproven.

## Hard gate: ROTATOR-OPS-P2-001

Live refs previously enumerated: `main`, `rotator-state`, `rotator/m2-go-compat-transport-20261206`, `rotator/m2-go-parity-fixes-20261206`, `rotator/m2-transport-hardening-20261206`, `rotator/m3-catalog-api-parity-20261206`, `rotator/m4-playback-drm-20261206`, and `rotator-m2-payload-staging`. Only the first two are permanent branches; the extra refs do not satisfy the required branch shape.

Draft PR #1 (`rotator/m2-transport-hardening-20261206` → `main`) remains open. Its head has four unique commits and changes `crates/core-protocol/src/device.rs` and `crates/core-protocol/src/transport.rs` (2,241 additions / 92 deletions). The visible diff includes substantial request URL/method/header validation, checked deadlines, request-budget accounting after obtaining an in-flight slot, restricted redirect handling and adversarial tests. This work has not been demonstrated redundant by the current review; do not delete its ref or discard/close its PR based only on age or branch naming.

The connected GitHub toolset exposes read, create/update-ref and file/tree/commit operations, but no safe delete-ref operation. No branch was deleted, rewritten, force-updated or closed in this handoff. Do not bypass that limitation with an unsupported API call.


## Read-only stale-ref inventory (completed in this call)

A recursive Git-tree comparison was performed against live `main` HEAD `e5c99a51d8f09bd0754a489dc82150191d47773b`; no tree was truncated.

- `rotator/m4-playback-drm-20261206` at `3f3c41b9422679f897fb4e181ab6d907602f35e8` has the same 159 tracked-file paths as current main and no changed code-file blobs. The only seven differing blobs are `AGENTS.md`, `Cargo.lock`, `docs/GPT_HANDOFF_PROMPT.md`, `docs/PARITY_ACCEPTANCE.md`, `docs/ROADMAP.md`, `docs/ROTATOR_AUTOMATION_POLICY.md`, and `docs/ROTATOR_PROMPT.md`. M4 code is merged; this branch is a safe deletion candidate once a supported authorized delete-ref path is available.
- `rotator/m2-go-compat-transport-20261206` and `rotator/m2-go-parity-fixes-20261206` are old snapshots with 67 tracked files each; each lacks 92 files now present on main and has 14 / 17 differing blobs respectively. These raw tree differences alone do not prove safe deletion.
- `rotator/m3-catalog-api-parity-20261206` has 144 tracked files, is missing 15 newer paths from main (including M4 files/fixtures), and differs in 11 blobs. It is an older milestone snapshot; do not delete solely from branch name.
- `rotator-m2-payload-staging` has 66 tracked files, lacks 93 files now on main, and has 18 differing blobs. It also requires safe ref disposition.
- Draft PR #1 remains open and its branch head has the four unique commits `28265a85457252118166e196cda5f091c9246f6f`, `c83618f69f6c9bf0c4966c3565a4f7ed55a1196d`, `7c43f343bc1d80f5099d97423068c55b85f8549d`, and `498998106d8d5ac44b4c2c1d4151dfd4060efcce`. Its transport diff adds substantial request URL/method/header validation, checked deadlines, in-flight-slot-aware budget charging, restricted redirect handling and adversarial tests. Preserve pending a deliberate disposition; do not discard it.

No stale Milestone or staging refs were deleted or rewritten during this inventory. The rotator-state ref was updated only to persist this corrected state/handoff. The current connector still has no safe delete-ref operation, so the two-permanent-plus-one-active layout cannot be restored by available tools. M5 remains blocked.

## Next action

1. Continue as REVIEWER / GOVERNANCE_CLEANUP. The M4 branch is a deletion candidate after authorization; preserve draft PR #1 until its unique transport changes receive a deliberate disposition.
2. Obtain an authorized GitHub ref-management path capable of deleting refs safely. Preserve any required unique transport work deliberately; remove only refs proven redundant, and decide PR #1 disposition without losing unique commits.
3. Re-query the live branch list and open PR list after cleanup. M5 branch creation is permitted only after the required `main` + `rotator-state` + at most one active Milestone branch layout is restored.
4. Once the branch gate is actually resolved, update ROTATOR_STATE and hand off to DEVELOPER for a single batched M5 work item. Do not create an M5 branch now, and do not claim background execution.

 
## Live recheck — 2026-12-07 UTC

- Live `main` HEAD: `e5c99a51d8f09bd0754a489dc82150191d47773b`; pre-update `rotator-state` HEAD: `63423672b5d4f5f632a1e000259e3d26baa77988`.
- PR #4 is already closed/merged (merge `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`), so the user-requested M4 branch/PR cannot be treated as an open candidate or receive further changes as if it were unmerged.
- Exact code-SHA CI is live and green: run `47753015330`, job `146409991525`, `head_sha=36acb166f3c40148f941440d512a6366c7cdbd56`. The exact reviewed PR HEAD is also green: run `47753147625`, job `146410400520`, `head_sha=3f3c41b9422679f897fb4e181ab6d907602f35e8`. Panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory steps all completed successfully on their respective exact SHAs.
- The live branch query still returns eight refs: `main`, `rotator-state`, `rotator/m2-go-compat-transport-20261206` (`9c3dece32bb0e1ff4367044a27662a4dc396f1fe`), `rotator/m2-go-parity-fixes-20261206` (`261827bf45fe4e018c10a03d35f90d1c5f690f0e`), `rotator/m2-transport-hardening-20261206` (`498998106d8d5ac44b4c2c1d4151dfd4060efcce`), `rotator/m3-catalog-api-parity-20261206` (`500f773c4f9b26a5b5a4be5bd538b21582751f3c`), `rotator/m4-playback-drm-20261206` (`3f3c41b9422679f897fb4e181ab6d907602f35e8`), and `rotator-m2-payload-staging` (`bfe3a1dd9a4709091c02caded254eef028930a6a`). The open-PR query shows only draft PR #1.
- A fresh compare of `main` against PR #1's head reports `diverged`, four commits ahead and 15 behind, with changes in `crates/core-protocol/src/device.rs` and `crates/core-protocol/src/transport.rs`. This is not safe evidence to discard the branch or close its PR.
- The available GitHub connector has no delete-ref operation. No stale refs were deleted, rewritten, force-updated, or closed. M5 remains blocked by `ROTATOR-OPS-P2-001`; the next role remains REVIEWER / GOVERNANCE_CLEANUP until safe ref management is available.
