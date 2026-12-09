# AUDITOR → DEVELOPER handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Created (UTC): 2026-12-09T07:30:54.926Z
- Reviewed SHA: `d2a8ee292ccc33953f4e56f4ef08f35dffde681d`
- Branch / PR: `rotator/release-pipeline-gates-20261208` / #9 (OPEN, DRAFT, UNMERGED)
- Base: `main@8e713ab94963be450059e11098081e382c3ea08a`
- Decision: **RETURN TO DEVELOPER — one remediation batch**
- Finding: **RGL-035 / P1**
- Audit report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-d2a8ee2.md`

## Required remediation

Fix RGL-035 on the existing branch and PR #9. A non-empty invalid Cargo SPDX expression can be written raw to the Cargo TSV while the SBOM generator correctly normalizes it to NOASSERTION and records a parse-error diagnostic. If a LICENSE path was copied, the current independent Cargo validator may treat the row as resolved.

The independent APPROVED path must:
1. Parse every Cargo license declaration with the same pinned SPDX parser/normalizer as SBOM generation and reject invalid/unknown expressions even when LICENSE text exists.
2. Bind Cargo inventory rows to the corresponding SPDX package/declaration or equivalent per-package validation output.
3. Reject relevant unresolved SPDX-normalization diagnostics in `release-package-metadata.json`.
4. Preserve OWNER_ACCEPTED_UNVERIFIED: no fabricated review, keep UNVERIFIED semantics and exact evidence hashes.
5. Add an end-to-end negative fixture using an invalid non-empty SPDX expression plus a non-empty copied LICENSE path; independent APPROVED must fail. Preserve valid-expression positive and owner-accepted regression tests.

## Verified closures

RGL-031 and RGL-032 remain closed after checking descriptor-safe traversal and bounded copying. RGL-033 is closed: missing/NOASSERTION Cargo declarations and missing registry/Git license text are rejected for independent APPROVED; the owner-risk path remains unverified. RGL-034 is closed: archive reads have a separate 128 MiB open bound, while POM keeps its 1 MiB bound, with tests on both sides of the archive limit.

## Required handback evidence

The current SHA has exact-head Rust Fast, Release Core SDK PR/push, and Mobile Bindings CI success; both non-publishing candidate bundles pass outer hash, 20-payload manifest and nested archive checks. This does not transfer to the new SHA. After the consolidated remediation, rerun all applicable exact-head workflows and inspect every job/step. Download both new bundles and recheck their archive SHA and all payload hashes. Do not claim unavailable local Rust/Cargo/Gradle/Xcode execution.

Do not change main, merge PR #9, create another branch/PR, tag, publish or mark DONE. Preserve the owner gate statuses, Android OPEN_PENDING_INDEPENDENT_REVIEW status, branch cleanup deferral and all historical failure counters. Return the new exact SHA to an independent AUDITOR after CI and bundles pass.

## Disposition

P0=0, P1=1, P2=0. Next role: **DEVELOPER**.
