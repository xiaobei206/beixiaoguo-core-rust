# M8 Reviewer → Developer Handoff

- Decision: **RETURN_TO_DEVELOPER_FOR_P2_DOCUMENTATION_REMEDIATION**.
- Work item / failure group: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Main/base SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Active branch: `rotator/m8-full-audit-release-gates-20261208`
- PR #8: OPEN, base `main`, reviewed head `ce07b83ea9eb59d271527229a5d1999ba1322518`
- Code SHA: `97ca3a392391449e572501e9412d7d97128b3a43`
- Reviewer report: `audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-reviewer-ce07b83.md`
- Reviewer report blob SHA: `27e4817a9039be7866d65ae24595f5f849e54c7b`
- Independent Auditor report blob SHA: `743dfc23cb5d079dde17009b577d1d60b3f86970`

## Current proof
- Code SHA Rust Fast run `48059799106` / job `147454621810`: success.
- Code SHA Mobile Bindings run `48059799145`: Android `147454776557` and iOS `147454777313` succeeded.
- Docs-head Rust Fast run `48061740183` / job `147461292157`: success.
- Docs-head Mobile Bindings run `48061740198`: Android `147461292738` and iOS `147461293378` succeeded.
- The exact run artifact digests and package limitations are recorded in the Reviewer report. ZIP hashes are not published-asset hashes.

## Single required Developer batch
Edit only `docs/RELEASE_RIGHTS_INVENTORY.md` on the current M8 branch/PR:
1. Replace the stale `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED` status with wording accurately reflecting Reviewer acceptance of technical remediation.
2. Update the `AUD-M7-018` status to reflect Reviewer acceptance of the documented API-24 package alternative.
3. Preserve `PM-FIXTURE-029_GLOBAL_AUDIT` and `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` as OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION.
4. Do not alter implementation, tests, fixtures, provenance manifest, KEEP rows or CI gates. Record new docs SHA separately from code SHA `97ca3a392391449e572501e9412d7d97128b3a43`; do not claim a new-head CI run unless it exists.

After committing the one documentation-only batch, hand off to **REVIEWER** for focused verification. Do not merge, tag, publish, mark DONE, create a new Milestone branch or perform branch cleanup as a gate. No background worker exists.
