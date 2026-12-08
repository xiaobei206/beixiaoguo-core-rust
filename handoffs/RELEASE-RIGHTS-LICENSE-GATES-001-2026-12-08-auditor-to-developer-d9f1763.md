# AUDITOR → DEVELOPER handoff — release authorization remediation required

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role transition: **AUDITOR → DEVELOPER**
- Recorded UTC: `2026-12-08T16:58:00Z`
- Main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Existing branch: `rotator/release-pipeline-gates-20261208`
- Existing PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT
- Audited exact candidate SHA: `d9f176334dffa7699ccf828e258d785097301e71`
- Audit report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-d9f1763.md`
- Disposition: **RETURN_TO_DEVELOPER_FOR_ONE_CONSOLIDATED_REMEDIATION_BATCH**
- Findings on this candidate: P0=0, P1=2, P2=1.

## Required remediation in the existing PR

1. **RGL-005 (P1), `.github/workflows/release.yml:471-509`:** the publish-only path accepts any successful `workflow_dispatch` run on `main` with the expected source SHA and an artifact named `release-candidate-bundle`; it never verifies the selected run belongs to `.github/workflows/release.yml`. Bind the run to the designated workflow path/immutable workflow identity and add a regression test that rejects a matching artifact created by another workflow.
2. **RGL-006 (P1), `bindings/scripts/validate-release-authorization.py:420-428`:** `check_rights_inventory()` searches the whole Markdown document for any matching CLOSED line and does not reject a duplicate/conflicting OPEN + CLOSED status. Parse an authoritative block, require exactly one value per gate, reject duplicates, and add tests proving a second CLOSED line cannot override OPEN. Also reject duplicate keys in the maintainer approval flat parser.
3. **RGL-007 (P2), `bindings/scripts/package-headers-docs.sh:29-43`:** arbitrary `OUT_DIR` values can cause recursive deletion of unrelated `docs/`, `licenses/`, or `meta/` children. Restrict packaging to a dedicated safe output leaf and test preservation of unrelated sibling sentinel files.

Keep the work as one remediation batch, one branch, one PR and one atomic candidate update. Do not alter Rust business crates or weaken any existing KEEP/test/acceptance condition.

## Verified evidence that remains valid only for old SHA

- Exact-head Rust Fast PR CI run 48107785425 — success.
- Mobile Bindings PR run 48107785228 — Android and iOS jobs success.
- Release Core SDK PR run 48107785233 — verify, Android, iOS and 20-file bundle assembly success; publish skipped by PR guard.
- Release Core SDK branch-push run 48107772965 — verify, Android, iOS and bundle assembly success; publish skipped for non-tag push.
- PR artifact 16190563266: 36,591,365 bytes; SHA-256 `49942e93e855c65c407c4125440c17c9503e650afb88f4e88d514effd3c90219`; 20/20 manifest hashes passed.
- Push artifact 16190970447: 36,591,371 bytes; SHA-256 `dd412219b458b366e64aa846e62b217c0b0383b906f79ea1ab70b0d634723bf5`; 20/20 manifest hashes passed.
- Android license inventory: 185 rows / 171 Gradle coordinates / 18 NOASSERTION / 111 rows without copied license text / 5 of 5 SDK package records present.
- 8 payload assets equal across the two runs; 12 differ due to run-scoped evidence/metadata. XCFramework ZIP contains 12 entries (5 directories + 7 files); all seven file payloads are byte-identical.

All of this evidence is tied to SHA `d9f176334dffa7699ccf828e258d785097301e71`; after any code or test fix, the new exact head needs fresh CI and bundle validation. No local toolchain execution is claimed.

## Gates and counters to preserve

Keep these four gates OPEN / NOT APPROVED:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Preserve historical counters: `root_attempt_count=214`, `strategy_switch_count=35`, `infra_failure_count=2`, `same_root_failure_streak=1`. Do not create approval/disposition documents, close gates, merge, tag, publish or mark DONE. After fixes, update the PR with exact new-head evidence and hand off to a fresh independent AUDITOR.
