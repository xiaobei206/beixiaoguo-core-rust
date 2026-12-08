# Auditor → Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

**Decision:** RETURN_TO_DEVELOPER_P1_REMEDIATION  
**Finding:** RGL-025 (P1), one batch  
**Candidate reviewed:** 2119ab5657eaee968cb2a77b18b4b11a568069c4  
**Current branch/PR:** rotator/release-pipeline-gates-20261208, PR #9 (OPEN / DRAFT / unmerged)  
**Base:** 8e713ab94963be450059e11098081e382c3ea08a  
**Audit report:** audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-2119ab5.md

## Required remediation

The custom validator in bindings/scripts/spdx_sbom.py is not fully standards-conformant:

- In the parenthesized branch of _ExpressionParser._parse_with, the parsed child kind is discarded and then classified only as grouped. This masks NONE/NOASSERTION and permits combinations such as (NOASSERTION) OR MIT and (NONE) AND MIT.
- The token regex accepts arbitrary bare identifiers; there is no pinned SPDX License List or Exception List membership check and no correct LicenseRef / DocumentRef form validation for arbitrary IDs.
- validate_spdx_document enforces a subset of document invariants but does not run a complete SPDX 2.3 schema validator.

Use a maintained pinned SPDX parser or implement the full normative grammar with a pinned identifier/exception list; preserve node type across parentheses; validate the generated document against a pinned official SPDX 2.3 schema or equivalent. Add tests for each rejection case above, unknown WITH exceptions, valid/malformed LicenseRefs, invalid parenthesization and still-valid real expressions.

## Confirmed status and restrictions

The previous RGL-021 alias normalization and RGL-022/023/024 selector/POM/Cargo-scan remediations passed this audit’s current-candidate review. Exact candidate CI is green on 2119ab5657eaee968cb2a77b18b4b11a568069c4; the PR artifact was independently downloaded and its 20-payload manifest and SHA-256 values verified. This does not waive RGL-025.

Keep the work on the same branch and PR. Do not create a new branch, internal slice/PR, or make any production-scope change outside the authorized release-pipeline paths. After the full remediation batch, run all applicable workflow CI, inspect all failures and the rebuilt frozen bundle, then hand off the new exact SHA for a fresh independent AUDITOR review.

All four external gates remain OPEN: AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE, PM-FIXTURE-029_GLOBAL_AUDIT, resolved_build_tool_license_gate, and NOTICE_ATTRIBUTION_GATE. The main source-rights approval and independent license disposition files are absent. Preserve root_attempt_count=219, strategy_switch_count=36, infra_failure_count=3, and the existing failure group; do not claim local Rust/Cargo/Gradle/Xcode tests. Main protection API is 403 to this integration and remains NOT VERIFIED. No merge, tag, release, public asset, gate closure or DONE is authorized. Historical merged branch cleanup stays deferred and is not a gate.
