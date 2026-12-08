# AUDITOR → DEVELOPER handoff — RELEASE-RIGHTS-LICENSE-GATES-001

**Decision:** P1 remediation required; return to DEVELOPER  
**Repository:** `xiaobei206/beixiaoguo-core-rust`  
**Existing branch / PR:** `rotator/release-pipeline-gates-20261208` / PR #9 (OPEN / DRAFT)  
**Base SHA:** `8e713ab94963be450059e11098081e382c3ea08a`  
**Audited code SHA:** `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`  
**Audit:** `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-1d2be4c.md`  
**Audit counts:** P0 0 / P1 1 / P2 0  
**Next role:** DEVELOPER

## Required work

Fix **RGL-009 — exact-bundle disposition/provenance phase-order deadlock** in one batch on the existing release branch and PR #9. Do not create another branch, PR, internal slice, or Milestone.

The tag verify job reads the license disposition from `main` before evidence is built and captures both the main commit SHA and disposition-file hash. Later, publish validation checks the disposition against the exact hashes and all review keys of the newly built evidence, while also requiring the main SHA and file hash to remain unchanged. The same code SHA has already produced run-dependent outputs: 12/20 bundle assets differ between PR and push, and 171/185 Android inventory review keys change because Gradle report hashes enter `source_evidence` and then `review_key`.

Implement a supported lifecycle where an exact immutable final release bundle is generated first, independently reviewed, authorized on protected `main`, then published **without rebuilding or changing that bundle**. A deterministic normalized-evidence approach is acceptable only if the exact reviewed bundle and published bundle are proven byte-identical. Preserve exact source SHA/tag binding, per-asset/evidence hashes, all-row review/exception coverage, branch-protection enforcement and fail-closed authorization.

## Required tests and handback

1. Add an end-to-end authorization-flow test for build → exact bundle review → protected-main approval/disposition → publish-only validation using the same immutable artifact.
2. Prove asset/evidence mutation, wrong code SHA/tag, incomplete review/exception coverage, and authorization-source drift are rejected.
3. Prove the publisher consumes the reviewed artifact bytes and does not regenerate run-scoped Gradle reports, inventory keys, timestamps, SBOM or metadata after authorization.
4. Rerun all available exact-SHA gates: fmt, clippy, locked workspace build/test, M1–M8 parity, Cargo deny, header/ABI, package and Gradle inventory tests, authorization tests, Android AAR, iOS 15 XCFramework, consumer/simulator smoke, and exact bundle hash verification. Inspect failures/logs and repair the root cause in one batch.
5. Update the release handoff and `rotator-state` with exact branch/PR/base/code/document SHA, CI run/job conclusions, immutable artifact identity/digests, tests, and remaining external gates. Return the new exact code SHA to a fresh independent AUDITOR.

## Must remain unchanged

Do not create or fabricate `RELEASE_RIGHTS_APPROVAL.md` or `RELEASE_LICENSE_DISPOSITION.json`. Do not set any gate to CLOSED. Keep `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, and `NOTICE_ATTRIBUTION_GATE` OPEN until genuine independent evidence and maintainer authorization exist. No merge, tag, public Release, or DONE.

## Verified facts

- Exact candidate SHA: `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`; main base: `8e713ab94963be450059e11098081e382c3ea08a`.
- Release PR run 48095020618 and branch-push run 48095000781 passed; Rust Fast PR run 48095020479 and Mobile Bindings PR run 48095020502 passed, all at exact head SHA.
- Both 20-file bundles pass their own manifests. PR archive SHA-256 `8a33f21099faa1b5943e298311521a3362222056c19b69a822ab24ae16ee7da2`; push archive SHA-256 `f0ce188a50b96e48d1cc07cdf6fece6f8c3139e08793d4c52ab9d70a9aada4dc`.
- Android inventory: 185 rows; status OPEN_PENDING_INDEPENDENT_REVIEW; 18 NOASSERTION rows and 111 resolved modules without copied license/NOTICE text.
- No tag/publish job passed; no live external rights/branch-protection configuration was certified.

Historical counters are preserved: `root_attempt_count=214`, `strategy_switch_count=35`, `infra_failure_count=2`, `same_root_failure_streak=1`. Transient cache warnings did not fail CI and do not increment infrastructure counters.
