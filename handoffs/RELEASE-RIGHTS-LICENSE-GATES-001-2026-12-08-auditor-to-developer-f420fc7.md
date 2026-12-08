# Auditor-to-Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role transition: **AUDITOR → DEVELOPER**
- Handoff recorded UTC: `2026-12-08T18:01:55Z`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Audited candidate SHA: `f420fc73b3f79aedc832103e538c47f81a3cc67d`
- Audit report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-f420fc7.md`
- Audit disposition: **RETURN_TO_DEVELOPER**
- Findings: **P0=0, P1=1, P2=2**

## Mandatory remediation batch

1. **RGL-008 P1 — protected-main review freshness.** In `bindings/scripts/validate-release-authorization.py:216-229`, require stale approvals to be dismissed and the most recent reviewable push to be approved. Fail closed on missing/false protection fields. Add separate negative tests for missing/false `dismiss_stale_reviews` and `require_last_push_approval`, plus a positive protection fixture with both enabled. Do not treat the current HTTP 403 as proof of settings.
2. **RGL-009 P2 — rights inventory summary consistency.** In `check_rights_inventory`, interpret the unique top-level `Status:` value and reject an OPEN/NOT APPROVED summary if the four canonical gates are CLOSED. Add contradictory and positive tests.
3. **RGL-010 P2 — Cargo license/NOTICE evidence completeness.** Honor Cargo metadata's `license_file`; scan bounded nested conventional license/NOTICE paths safely and deterministically. Add a synthetic package containing a root LICENSE and nested NOTICE/custom license file and assert that those files are included in the inventory and archive. Keep size/count/resource limits and current unresolved accounting.

## Execution constraints

- Use the same candidate branch and existing PR #9; do not create a new branch, nested slice PR or replacement PR.
- Submit one complete remediation batch, not one commit/PR per finding. Preserve tests and assertions; do not weaken rights gates.
- Run local checks only where the toolchain exists. The current Rotator environment previously had no local Rust/Cargo/Gradle/Xcode toolchains; do not claim unavailable commands ran.
- Push the updated candidate once complete. Verify all relevant jobs/steps against the new exact head SHA, including Rust Fast CI, Release Core SDK, Mobile Bindings, bundle assembly, package generator, Gradle license collector and release authorization tests. Collect all failure evidence if anything fails.
- After CI passes, request a new independent audit of the new exact SHA. This report only covers `f420fc73b3f79aedc832103e538c47f81a3cc67d`; do not reuse it as an audit of a later SHA.
- Keep all four release-rights/license gates OPEN unless genuine independent evidence and authorized decisions close them. No tag, public Release, merge or DONE is permitted by this handoff.
- Preserve historical counters: `root_attempt_count=214`, `strategy_switch_count=35`, `infra_failure_count=2`, `same_root_failure_streak=1`.
- Correct the previous cross-run evidence statement: 23 Android inventory rows differ in `source_evidence` **and dependent `review_key`**, because the key hashes source evidence. Do not repeat the earlier assertion that `review_key` was identical.

## Preserved external blockers

- RGL-001 P1: source reuse/redistribution rights are not established.
- RGL-002 P1: fixture corpus per-file provenance/authorship/rights review is incomplete.
- RGL-004 P2: resolved build/toolchain licenses and NOTICE/attribution still require independent review.
- Branch-protection API read is still NOT VERIFIED (403); the integration cannot inspect `RELEASE_POLICY_TOKEN`.
- No branch cleanup is required to continue.
