# M6 developer scope-correction handoff — PR #6 exact head c47dcfc

Date: 2026-12-07
Role: DEVELOPER
Decision: SCOPE_CORRECTION_COMPLETE_HANDOFF_TO_REVIEWER

## 1. Live candidate identity

| Item | Verified value |
|---|---|
| Repository | xiaobei206/beixiaoguo-core-rust |
| main HEAD / PR base | `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc` |
| Active development branch | `rotator/m6-runtime-rpc-20261207` |
| PR | #6, OPEN, UNMERGED |
| Current PR head / correction commit | `c47dcfcb69d797f5c500ba37d1742d05f85f89cf` |
| M6 code SHA (unchanged) | `5ac534a72ef20ae40f955cb0417bfd3f440d8eb8` |
| PR base SHA | `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc` |

The live branch inventory contains only `main`, `rotator-state`, and the one active M6 development branch. PR #6 is the only open PR.

## 2. REV-M6-001 correction

The Reviewer returned P1 `REV-M6-001` because the candidate had changed the RU-002 and RU-003 status cells in `docs/PARITY_MATRIX.md` outside the active M6 write scope.

The Developer made one docs-only commit on the existing M6 branch:
- Commit: `c47dcfcb69d797f5c500ba37d1742d05f85f89cf`
- Message: `docs(m6): restore planned parity matrix status`
- RU-002 status restored from `CANDIDATE_CI_PASS_AUDIT_PENDING` to `PLANNED`.
- RU-003 status restored from `CANDIDATE_CI_PASS_AUDIT_PENDING` to `PLANNED`.
- The corrected candidate `docs/PARITY_MATRIX.md` is byte-for-byte identical to main: blob SHA `27354bd84ee3c1fc9a62dee9c90d01c86593638d`.
- The complete current PR changed-file list has 14 paths and does **not** include `docs/PARITY_MATRIX.md`.

The correction changed no production code, tests, fixtures, dependencies, KEEPs, or unrelated documentation. The authorized append-only M6 evidence in `docs/PARITY_ACCEPTANCE.md` remains intact (candidate blob SHA `c0228e9229b8af1f120ff401dc85b51652eeb1cb`); the maintainer-directed governance changes and all implementation/fixture changes remain in the PR.

## 3. Exact-SHA CI

The new PR-head workflow was fetched by exact commit SHA `c47dcfcb69d797f5c500ba37d1742d05f85f89cf`:

| Evidence | Run / job | Exact SHA | Status |
|---|---|---|---|
| Corrected PR head | Rust Fast CI #47888299062 / job 146871307394 | `c47dcfcb69d797f5c500ba37d1742d05f85f89cf` | completed / success |
| Audited code candidate | Rust Fast CI #47881968944 / job 146848818914 | `5ac534a72ef20ae40f955cb0417bfd3f440d8eb8` | completed / success |

For the corrected PR-head job, the release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory steps all completed/succeeded. The decoded log contains 225 passed / 0 failed across workspace test binaries. cargo-deny reports advisories, bans, licenses and sources all `ok`. The prior PR-head run #47882683160 was for the superseded SHA `07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be` and is not used as evidence for the corrected head.

## 4. Independent audit and retained follow-up

The independent Auditor report remains `audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-5ac534a.md`, blob SHA `34db97115b3cd2a571c250a3ea034460622413c0`. It audited code SHA `5ac534a72ef20ae40f955cb0417bfd3f440d8eb8` and reported P0=0, P1=0, P2=1. The correction is only a parity-matrix restoration; the audited code SHA and its implementation/tests are unchanged, so no new code audit is requested.

Retain the accepted-but-not-fixed P2 follow-up:
- ID: `AUD-M6-007`
- Owner: Rotator DEVELOPER in the M8 core-runtime compatibility/audit work item
- Target: M8, before M8 final acceptance
- Verification: case-insensitive matching of only `ttreq`, `store-region`, and `store-region-src`; ignore empty, oversized, control-character and semicolon-containing values without clearing prior values or failing a valid response; add synthetic mixed-case/invalid/preservation/non-allowlisted regressions; run `parity-cli verify-m8` and full required CI on the exact M8 SHA; independent Auditor and Reviewer must explicitly close it.

Retained KEEPs: `PM-CLIENT-001`, `PM-CLIENT-002`, `PM-CATALOG-017`.
Still-open gates: `PM-FIXTURE-029` global fixture audit and `AUD-M0-002` pre-public-release source-rights gate.

## 5. Reviewer action

The next role is independent REVIEWER. Re-fetch current main and rotator-state HEADs, PR #6 metadata, complete diff/file list, acceptance ledger, the current exact PR-head CI and the exact code-SHA CI; confirm the matrix file is absent, the accepted P2 has an owner/target/verification, and all KEEPs/open gates remain. Then independently decide whether all M6 acceptance gates are met and whether merge is authorized. No merge, tag, Release, ref deletion, or force update has been performed by this Developer handoff.

Local `cargo`, `rustc`, and `rustfmt` remain unavailable in the execution environment; no local build/test/format/clippy result is claimed. CI evidence is synthetic/offline only and does not establish live-upstream or physical-device behavior.
