# Auditor-to-Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: RELEASE-RIGHTS-LICENSE-GATES-001
- From role: AUDITOR
- To role: DEVELOPER
- Handoff timestamp (UTC): 2026-12-08T20:19:06.499Z
- Base main SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Existing candidate branch: rotator/release-pipeline-gates-20261208
- Existing PR: #9, OPEN / DRAFT
- Exact reviewed code SHA: 9977ed38736cd5e0aa8b56167c6317fc0f6204bc
- Audit report: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-9977ed.md
- Decision: RETURN_TO_DEVELOPER
- New finding totals: P0=0, P1=2, P2=1

## Required single remediation batch

Keep the existing release branch and PR #9. Do not create a new work branch, slice branch, audit branch or second PR.

1. **RGL-014 P1 — Cargo notices ZIP path traversal:** validate every relative path component, including ancestor directory names, for backslashes and other non-portable forms; validate final ZIP member names after joining. Add a synthetic POSIX directory-name fixture containing backslash dot-dot segments and a NOTICE leaf. Assert the member is omitted and recorded unresolved and that no traversal member appears in the emitted ZIP.
2. **RGL-015 P1 — collector/validator review-key disagreement:** align both producer and consumer on the same four-field identity (component_type, coordinate, version, scope). Keep source_evidence separate. Add a cross-tool test that actually generates an inventory with collect-gradle-license-inventory.py and passes it through validate-release-authorization.py parse_inventory and disposition validation. The current fixture uses the validator's own record_key and therefore does not test this boundary.
3. **RGL-016 P2 — Gradle evidence caps falsely look complete:** every eligible member omitted because of the 512 KiB per-file, 24-file per-component or 2 MiB aggregate cap must mark collection incomplete, produce an unresolved reason/path, and force its review key into unresolved_review_keys. Add a test for each limit including prior successful copy followed by omission. Retain all current bounds.

## Audit evidence and constraints

- Exact-head CI was green: Rust Fast CI PR run 48145351936; Mobile Bindings PR run 48145351825; Release Core SDK PR run 48145351745 attempt 2; Release Core SDK branch-push run 48145337598. Job/step details are recorded in the audit report.
- PR artifact 16211210696 is structurally valid and SHA-verified but built from a pull_request event, not workflow_dispatch from main. It is not publishable.
- Current generated bundle contains 40 unresolved Cargo scan items; libc 0.2.191 has license_files=NOT_FOUND. The existing publish validator rejects an external Cargo row without license text. Do not relax this fail-closed check; resolve evidence or leave publication blocked.
- Android inventory: 185 rows, 171 resolved coordinates, 18 NOASSERTION rows, 111 resolved modules without copied license/NOTICE text. All rows remain OPEN_PENDING_INDEPENDENT_REVIEW.
- All four rights/license gates remain OPEN. Retained external findings RGL-001 (source rights), RGL-002 (fixture provenance/rights) and RGL-004 (toolchain license/NOTICE) remain unresolved.
- Main approval and license-disposition files are absent on main. Branch protection cannot be verified by this connector (branch listing shows protected=false and the dedicated endpoint returned 403); the real publish job must fail closed unless its protected-main check obtains a valid response.
- PR #9 has no review submissions and remains DRAFT. Do not merge, tag, publish or mark DONE.
- The previous audit findings RGL-005 through RGL-010 were rechecked and remain technically remediated. RGL-011 Gradle ZIP member validation and RGL-012 arbitrary subtree depth visibility are fixed. RGL-013's producer-side stable identity is implemented, but consumer alignment is the RGL-015 issue.

After the single batch is complete:
- Review the entire diff and source provenance.
- Run cargo fmt, clippy, build, test, all applicable parity verifiers, dependency/license checks, header/ABI tests, package tests, Gradle collector tests, fail-closed authorization tests and complete platform CI.
- Verify jobs/steps and artifacts against the exact new head SHA. A PR-run bundle is not a publishable workflow_dispatch-from-main artifact.
- Update handoff/state with actual evidence and a fresh next role; send that exact SHA to a new independent Auditor.

Keep counters unchanged: root_attempt_count=216, strategy_switch_count=35, infra_failure_count=3, same_root_failure_streak=0. Do not reset or relabel technical failures as infrastructure failures.
