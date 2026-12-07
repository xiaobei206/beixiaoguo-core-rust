# M5 AUDITOR → REVIEWER handoff — fdabe177

Date: 2026-12-07  
Work item / failure group: M5-MEDIA-CENC-RANGE-001  
Audit decision: AUDIT_PASS_WITH_EXTERNAL_RU001_ACCEPTANCE_GATE (P0=0, P1=0, P2=0)  
Base main: e5c99a51d8f09bd0754a489dc82150191d47773b  
Code SHA: fdabe1771221a6404d69f6b14a2b04a84c2f4559  
PR #5 HEAD: 3f0a32926214f9afa0ddb3310c61d029544416bb  
Branch: rotator/m5-media-cenc-range-20261207  
PR: OPEN / DRAFT / unmerged

## Exact evidence

- Code SHA Rust Fast CI #47806518079 / job 146585737144: exact head match, completed/success; panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory all completed/success; 198 passed / 0 failed.
- PR-head Rust Fast CI #47806894750 / job 146587030697: exact head match to 3f0a32926214f9afa0ddb3310c61d029544416bb, completed/success; all required steps completed/success.
- Live branch inventory: exactly main, rotator-state and the single active M5 branch. No other open PR.
- M4 PR #4 was already closed/merged at 128ba6b04a6b4670dd7f1124cc34d68a74ac9e06; accepted M4 code SHA is 36acb166f3c40148f941440d512a6366c7cdbd56. Do not reopen or replace PR #4.

## Audit result

The complete 11-path PR #5 diff is within the current M5 allowed paths/shared allowlist. The current candidate closes AUD-M5-004: required range arrays are present and exact, full/non-aligned/AES-block-crossing coverage is enforced, all seven 8-byte-IV points remain, and negative tests reject empty/missing/undersized arrays. Sample/source/MP4 fixture and parser structure assertions are non-empty and validated. Prior AUD-M5-001/002/003 fixes remain present. No P0/P1/P2 implementation finding remains.

Full independent review evidence is in `audits/M5-MEDIA-CENC-RANGE-001-2026-12-07-reaudit-fdabe177.md`.

## Hard gate — do not merge

Live main `docs/PARITY_MATRIX.md` still marks RU-001 as `PLANNED`. That path is not authorized in this M5 work item. The Auditor did not edit it or expand scope. Until a maintainer-authorized matrix update or explicitly approved equivalent governance disposition is recorded, M5 is not fully accepted and PR #5 must remain Draft/unmerged.

Preserve PM-CATALOG-017 as an M6 KEEP, PM-FIXTURE-029 as pending global fixture audit, and AUD-M0-002 as mandatory before public Release. No live-upstream, production DRM, physical-device or actual playback claim is made.

## Reviewer task

Independently re-fetch main, rotator-state, PR #5 head, changed paths, exact-SHA CI runs and the report. Confirm the RU-001 gate and record a HOLD / RETURN disposition unless an authorized resolution is present. Do not merge on the strength of code CI or this technical audit alone.
