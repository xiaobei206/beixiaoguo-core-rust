# AUDITOR → DEVELOPER Handoff — Release Rights/License Gate Remediation — d9d2ac8

- Created at (UTC): 2026-12-09T06:53:26.091Z
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Current reviewed candidate: `d9d2ac8f8dc2adbd613a14e794304d2671817c7b`
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Existing branch / PR: `rotator/release-pipeline-gates-20261208` / PR #9
- PR remains OPEN / DRAFT / UNMERGED; do not create a replacement branch or PR.
- Audit report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-d9d2ac8.md`
- Decision: **one remediation batch required** — P1 RGL-033 and P2 RGL-034. P0 = 0.
- Prior findings RGL-031 and RGL-032 are considered remediated on d9d2ac8.

## Required batch

1. **RGL-033 / P1:** Make Cargo license inventory unresolved rows enforceable according to the disposition type. An independent `APPROVED` disposition must not authorize a candidate with unresolved Cargo license declarations or absent registry/Git LICENSE/NOTICE text unless each unresolved package has an explicit independent, exact-row review/exception record. Preserve the owner's explicit `OWNER_ACCEPTED_UNVERIFIED` path and exact bundle hashes; do not claim independent review or reopen the owner's four closed-as-unverified gates. Add end-to-end regression coverage for both disposition modes and align `docs/RELEASE_RIGHTS_INVENTORY.md` with the actual mode-specific behavior.
2. **RGL-034 / P2:** Pass an explicit archive limit to the archive caller of `open_regular_file_beneath()`; it currently inherits the 1 MiB POM cap and omits valid multi-megabyte JARs before ZIP parsing. Keep the POM cap, no-follow/nonblocking descriptor safety, per-archive and aggregate archive caps, and bounded ZIP/license-member processing. Add a >1 MiB-under-cap archive regression and over-cap case.

Treat the two findings as a single remediation batch on the existing branch/PR. Do not relax tests, suppress unresolved evidence, or mislabel incomplete license data as verified.

## Revalidation requirements

- Review the complete resulting diff and keep the allowed change scope to the release validation/collector/tests/docs needed for these findings.
- Run all available script tests and existing required checks; be explicit about any local toolchain unavailability.
- Push one complete candidate update to the existing PR, then verify the exact new SHA across applicable PR and push workflows/jobs/steps.
- Recheck that owner-accepted gates remain CLOSED / OWNER-ACCEPTED UNVERIFIED, the generated inventory stays OPEN_PENDING_INDEPENDENT_REVIEW, and no approval/tag/release is fabricated.
- Update `rotator-state/docs/ROTATOR_STATE.md` with the new exact candidate, CI evidence, counters (do not reset `root_attempt_count=227`, `strategy_switch_count=36`, `infra_failure_count=3`), report/handoff SHA and next role AUDITOR. Re-read to verify.
- Return the complete candidate to an independent AUDITOR after CI. No merge or publication in this remediation batch.
