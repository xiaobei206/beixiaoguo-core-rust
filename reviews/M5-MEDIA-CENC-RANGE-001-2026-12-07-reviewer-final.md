# M5 Final REVIEWER report — M5-MEDIA-CENC-RANGE-001

Date: 2026-12-07  
Repository: xiaobei206/beixiaoguo-core-rust  
M5 base main before candidate: `e5c99a51d8f09bd0754a489dc82150191d47773b`  
Code SHA: `fdabe1771221a6404d69f6b14a2b04a84c2f4559`  
Final reviewed PR #5 HEAD: `c47dbc7a3fc40425fb9af3dc5f27c1113ec6d29e`  
PR #5 merge SHA / main code SHA: `923e9e81f14373d7ed035da2237f1690dc63cd9d`  
Post-merge docs-only main reconciliation SHA: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`  
Branch: `rotator/m5-media-cenc-range-20261207`

## Decision

**APPROVE_M5_RU001_FINAL_ACCEPTANCE_AND_MERGE — MERGED.**

The maintainer's explicit 2026-12-07 authorization resolved the one-row RU-001 matrix-status gate. Only the RU-001 status cell in `docs/PARITY_MATRIX.md` was changed; an append-only acceptance record was added to `docs/PARITY_ACCEPTANCE.md`. After the final documentation-bearing PR HEAD passed exact-SHA CI, PR #5 was marked Ready and squash-merged. The post-merge main code SHA also passed two independently-triggered exact-SHA Rust Fast CI runs.

## Live repository, PR and exact SHA verification

- Final PR #5: CLOSED / MERGED; reviewed head `c47dbc7a3fc40425fb9af3dc5f27c1113ec6d29e`; merge SHA `923e9e81f14373d7ed035da2237f1690dc63cd9d`; merged at 2026-12-07T12:17:29Z.
- Main HEAD at merge was exactly `923e9e81f14373d7ed035da2237f1690dc63cd9d`. A subsequent docs-only reconciliation commit `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc` updated the matrix status evidence and appended final merge/CI details; `.github/workflows/rust-ci.yml` has `paths-ignore: docs/**`, so this documentation-only reconciliation does not require another Rust code CI run.
- M5 code SHA `fdabe1771221a6404d69f6b14a2b04a84c2f4559`: Rust Fast CI #47806518079 / job 146585737144, exact head SHA, completed/success, 198 passed / 0 failed.
- Final PR HEAD `c47dbc7a3fc40425fb9af3dc5f27c1113ec6d29e`: Rust Fast CI #47818298210 / job 146625984194, exact head SHA, completed/success, 198 passed / 0 failed.
- Exact merged main SHA `923e9e81f14373d7ed035da2237f1690dc63cd9d`: Rust Fast CI push #47818545712 / job 146626820527, exact head SHA, completed/success, 198 passed / 0 failed; and workflow_dispatch #47818572768 / job 146627274677, exact head SHA, completed/success, 198 passed / 0 failed.
- All four relevant code/PR/merge runs completed the required release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory steps. cargo-deny advisories/bans/licenses/sources were all `ok`.
- The legacy temporary M2 formatting bridge run #47818545589 / job 146626819466 completed/success and made no main ref change.
- No local cargo/rustc/rustfmt was available; no local Rust preflight is claimed.

## RU-001 acceptance

The full row was checked against the pinned M5 implementation, exact fixtures, verifier and Auditor report:
- MP4 metadata parser source cap 64 MiB, box count cap 16K and nesting depth 16; structural boundary tests include ordinary, extended-size, size-zero, UUID and extended UUID headers, meta FullBox child offset and parent bounds.
- AES-128 CTR supports 8-byte and 16-byte CENC IVs and arbitrary sample-relative offsets; 16-byte-IV and 8-byte-IV independent synthetic vectors cover seven exact byte ranges and random seeks apiece, including non-aligned and block-crossing ranges.
- Counter and source-end overflow reject before partial mutation; bounded decrypt chunk max is 1 MiB and zero/over-limit chunks are rejected.
- The media interfaces use caller-owned Read/Seek/Write and do not create media files. Memory/source/box/depth limits are enforced and boundary-tested; no process RSS benchmark is claimed.
- `parity-cli verify-m5` validates the synthetic encrypted sample, source layout, exact range set and MP4 structure assertions.

Live main `docs/PARITY_MATRIX.md` now marks RU-001 `VERIFIED`, with code SHA, final reviewed PR head, merge SHA, exact code/PR/merge CI IDs and Auditor P0/P1/P2 evidence. The post-merge append-only M5 record is in `docs/PARITY_ACCEPTANCE.md`.

## Independent AUDITOR disposition

Report: `audits/M5-MEDIA-CENC-RANGE-001-2026-12-07-reaudit-fdabe177.md`  
Decision: `AUDIT_PASS_WITH_EXTERNAL_RU001_ACCEPTANCE_GATE`; P0=0 / P1=0 / P2=0. AUD-M5-001 through AUD-M5-004 were closed on code SHA `fdabe1771221a6404d69f6b14a2b04a84c2f4559`. The former external gate is now resolved only by the explicit maintainer authorization and the exact one-row matrix update; no KEEP was removed or downgraded.

## Branch governance and M6 handoff

Current live refs: main `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`, rotator-state (this checkpoint), and the merged M5 branch `rotator/m5-media-cenc-range-20261207` at `c47dbc7a3fc40425fb9af3dc5f27c1113ec6d29e`; there are no open PRs.

A recursive tree comparison was made between main and the retained M5 branch: both contain 164 blob paths; there are no path additions/deletions. Exactly two blobs differ, `docs/PARITY_MATRIX.md` and `docs/PARITY_ACCEPTANCE.md`, due only to post-merge status/ledger reconciliation. Every code and fixture path is identical. This establishes no unique M5 product-code/fixture work remains on that ref.

The GitHub connection does not expose a branch/ref DELETE action. Its generic fetch is GET-only and update-ref only moves a ref; force-moving or repointing is not deletion and is prohibited as a substitute. Repository `delete_branch_on_merge` is false. Therefore the merged M5 ref was not deleted. The live layout remains three refs, so an M6 activity branch must **not** be created yet: doing so would temporarily create four refs and violate the two-permanent-plus-one-active rule.

M6 roadmap scope is `core-runtime`, `rpc-http`, and `parity-cli`; RU-002 lifecycle/bounded concurrency/cancellation/cache/preload and RU-003 local HTTP RPC / media Range 206; preserve PM-CATALOG-017 as an M6 KEEP with one total non-resettable request budget and aggregate Fake-Transport proof. Before M6 branch creation, obtain a genuine safe DELETE-ref capability, re-fetch the exact merged M5 ref and PR #5 status, delete only the merged M5 ref, and verify only main + rotator-state remain. Then create one M6 branch from the current main and start one M6 work item/PR.

## Retained gates

- `PM-CATALOG-017`: M6 KEEP; not completed or removed by M5.
- `PM-FIXTURE-029`: global Fixture audit remains pending; M5 provenance does not close it.
- `AUD-M0-002`: source-rights/relicense audit remains mandatory before any public Release.
- Synthetic/offline validation only; no live-upstream, production DRM, real commercial media, physical-device or playback claim.
- No background worker is running or claimed.

**Reviewer disposition:** M5 accepted and merged. M6 handoff is prepared but branch creation is blocked only by the unavailable safe branch-ref deletion operation.
