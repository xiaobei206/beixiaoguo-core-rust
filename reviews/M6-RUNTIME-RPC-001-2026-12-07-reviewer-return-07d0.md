# M6 Reviewer decision — PR #6 exact head 07d0b858

Date: 2026-12-07
Role: independent REVIEWER
Decision: RETURN_TO_DEVELOPER_SCOPE_CORRECTION
Reviewed main: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
Reviewed rotator-state before checkpoint: be92b29c3f3b2c12f236d7839278b7d9bb6361de
PR: #6 — M6: bounded runtime lifecycle and loopback media RPC
Branch: rotator/m6-runtime-rpc-20261207
Base SHA: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
Code SHA: 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8
Exact PR head reviewed: 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be

## 1. Live repository and PR verification

The live branch inventory contains only `main`, `rotator-state`, and the one active M6 branch. PR #6 is the only open PR, is open/unmerged, targets `main` at the stated base SHA, and currently points to the reviewed head SHA. GitHub reports mergeable=true; that metadata does not override the repository's scope and acceptance gates. No merge, ref deletion, force-update, tag, or Release action was performed.

The complete PR file listing contains 15 paths. The implementation is limited to the authorized M6 crates (`core-runtime`, `rpc-http`, `parity-cli`), fixtures under `fixtures/m6/**`, Cargo workspace files, and the append-only `docs/PARITY_ACCEPTANCE.md` evidence row, plus the previously maintainer-directed Rotator governance prompt/policy updates. One additional path is not authorized by the active M6 work-item checkpoint: `docs/PARITY_MATRIX.md`.

## 2. Reviewer finding — P1

### REV-M6-001 — P1 — out-of-scope mutation of the parity matrix

**Path:** `docs/PARITY_MATRIX.md`, RU-002 and RU-003 rows (current candidate lines 62–63).

**Evidence:**
- The current M6 authorization checkpoint in `docs/ROTATOR_STATE_HISTORY_2026-12-07.md` authorizes `crates/core-runtime/**`, `crates/rpc-http/**`, `crates/parity-cli/**`, `fixtures/m6/**`, plus the shared write allowlist `Cargo.toml`, `Cargo.lock`, and `docs/PARITY_ACCEPTANCE.md`.
- Main `docs/ROADMAP.md` defines that same shared write allowlist. The candidate's `docs/PARITY_ACCEPTANCE.md` update is within it.
- The main-branch `docs/PARITY_MATRIX.md` blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d` records RU-002 and RU-003 as `PLANNED`.
- The candidate-branch `docs/PARITY_MATRIX.md` blob `15db973b9444214b438559ad6d33265fcc03b909` changes both rows to `CANDIDATE_CI_PASS_AUDIT_PENDING`.
- `docs/PARITY_MATRIX.md` is neither an M6 allowed path nor part of the M6 shared write allowlist. The maintainer-directed Rotator governance-document changes do not grant blanket permission to change the parity matrix.

**Impact:** This is an unauthorized scope change in the acceptance source of truth. The status wording is candid about audit still being pending, but its factual accuracy does not make an out-of-scope file mutation permissible. This blocks merge independently of code CI and the Auditor's code result.

**Required correction:** On the existing M6 branch/PR, revert only the RU-002 and RU-003 status cells in `docs/PARITY_MATRIX.md` to the exact base value `PLANNED`, leaving no `docs/PARITY_MATRIX.md` diff. Preserve the M6 candidate evidence row in `docs/PARITY_ACCEPTANCE.md`, all implementation/test/fixture changes, the retained KEEPs, and the authorized governance updates. Do not create another branch or PR. Do not change or weaken a KEEP. Re-fetch the complete PR diff after correction and prove the matrix file is absent from the diff.

The Rust Fast CI workflow has `paths-ignore` only under `push`; its `pull_request` trigger has no path-ignore. Therefore even this docs-only PR synchronize update is expected to trigger the PR workflow. Verify the resulting workflow against the exact new PR head; do not reuse the old PR-head run as evidence for a new SHA. If only the matrix correction is made, the already-audited code SHA remains unchanged and does not require a second code audit. Any production code/test/fixture/dependency change requires a new exact-SHA CI run and independent Auditor re-review.

## 3. Independent Auditor result and P2 disposition

The independently persisted Auditor report `audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-5ac534a.md` was re-read. It covers code SHA `5ac534a72ef20ae40f955cb0417bfd3f440d8eb8` and exact PR head `07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be`, and records P0=0, P1=0, P2=1. The Auditor verified the seven earlier findings as fixed and left AUD-M6-007 open.

I independently checked the pinned Go Core source `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`, `device.go` (blob `6526a709dd4b05ff8e6ef15bcbc8b2a45fef4c3c)). Its guest-cookie capture lowercases names and skips empty or invalid values. The current Rust helper still compares names case-sensitively, writes empty allowlisted values, and returns an error for invalid values. AUD-M6-007 is therefore a valid P2 and is **not fixed**.

**P2 disposition: ACCEPTED AS AN M8 FOLLOW-UP**, subject to the following recorded ownership and acceptance:
- **Owner:** Rotator DEVELOPER, in the M8 core-runtime compatibility/audit work item.
- **Target:** M8, before M8 final acceptance.
- **Verification:** case-insensitive matching of only `ttreq`, `store-region`, and `store-region-src`; ignore empty, oversized (>4096 bytes), control-character, and semicolon-containing values without clearing prior values or failing an otherwise valid lifecycle response; synthetic regressions for uppercase/mixed-case names, each invalid-value class, preservation of existing cookie values, and rejection of non-allowlisted names; run the M8 verifier and full required CI on the exact candidate SHA; independent Auditor and Reviewer explicitly close AUD-M6-007 at M8.
This is an accepted follow-up, not a claim that the current code is fixed.

## 4. Exact-SHA CI verification

| Evidence | Run / job | Exact head SHA | Result |
|---|---|---|---|
| Code candidate | Rust Fast CI #47881968944 / job 146848818914 | 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8 | completed / success |
| Final PR head | Rust Fast CI #47882683160 / job 146851328630 | 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be | completed / success |

Both jobs were independently re-fetched. In each, Verify release panic and unsafe policy, Format, Clippy, Build, Test, and Dependency license and advisory checks completed/succeeded. Decoded job logs show 225 passed / 0 failed. cargo-deny reports advisories, bans, licenses and sources all `ok`. These results validate the stated code SHA and current pre-correction PR head only; a later PR-head change requires verification against that new exact head.

The local Rust toolchain was unavailable in this execution environment. No local cargo/rustc/rustfmt, build, test or clippy run is claimed. The CI evidence is synthetic/offline and does not establish live-upstream, production-host adapter, physical-device, playback, or measured RSS behavior.

## 5. Retained KEEPs, gates, and Reviewer decision

Retain unchanged: `PM-CLIENT-001`, `PM-CLIENT-002`, and `PM-CATALOG-017`.
Keep open: `PM-FIXTURE-029` global fixture audit and `AUD-M0-002` pre-public-release source-rights gate.
No release authorization is granted.

**Final Reviewer decision:** RETURN_TO_DEVELOPER for REV-M6-001 P1 scope correction. Do not merge PR #6 yet. Once the matrix-only scope correction is pushed, independently re-fetch the full PR diff, confirm `docs/PARITY_MATRIX.md` is no longer changed, verify the new exact PR-head CI, and make the final merge decision. If the correction changes only that matrix file and no reviewed code, the current Auditor result and code-SHA CI remain applicable; the new docs-bearing PR head still needs its own exact PR CI result.

No branch cleanup is applicable: the M6 branch and PR remain active/open. No merge or Release was performed.
