# Auditor-to-Developer handoff — release pipeline remediation, exact candidate 8a2b

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Audit report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-8a2b4a7.md`
- Exact candidate: `8a2b4a7e133c7e45d4f84c28cff5e4162ec706bf`
- Base / live main: `8e713ab94963be450059e11098081e382c3ea08a`
- Branch / PR: `rotator/release-pipeline-gates-20261208` / PR #9 (OPEN / DRAFT)
- Next role: **DEVELOPER**
- Audit decision: **RETURN_TO_DEVELOPER; P0=0, P1=4, P2=4**

## Verified current evidence

All exact-head jobs passed:
- Release push run `48078955547`: verify `147521427647`, Android `147522610331`, iOS `147522610386`, bundle `147527942432` all success; publish job skipped on branch push.
- Release PR run `48078971894`: verify `147521484560`, iOS `147523055443`, Android `147523055754`, bundle `147525979671` all success; publish job skipped on PR.
- Rust Fast PR run `48078971949`, job `147521485632`: success.
- Mobile Bindings PR run `48078971872`, Android `147522238644`, iOS `147522239234`: success.

Downloaded PR bundle artifact `16176308063` is bound to the exact candidate SHA. Its archive SHA-256 is `b39f18bc95b68ff3913c08a357ba447f31a4c86309410764b1997606c26396d8`; 20/20 manifest checks pass and manifest set equals the 20 actual non-manifest files. Android AAR contains arm64-v8a and x86_64 native libraries; XCFramework contains iOS device and simulator slices. The prior publication-set P1 `REL-PUBLISH-001` is fixed.

## One consolidated developer batch

1. **RGL-003 / trust root:** The release workflow claims it fetches approval from protected `main`, but the live GitHub API currently reports `main.protected=false`, protection disabled and required status checks off. Do not assume the approval document is protected. Add clear fail-closed documentation/validation as appropriate and coordinate actual branch protection/review rules. The repository settings must be re-read after any settings change; editing YAML/Markdown alone cannot enable protection.
2. **RGL-004 / license evidence:** The exact candidate Gradle summary has 283 unresolved items, 185 rows with `NOASSERTION`, 109 resolved modules without copied license/NOTICE text, and status `OPEN_PENDING_INDEPENDENT_REVIEW`. The current assembler accepts this as an inventory artifact, while tag publication only checks the static inventory gate values and Cargo license TSV. Bind the final tag/publish decision to an independent, exact-SHA review disposition of the generated Android/toolchain evidence, or fail closed unless every applicable item is resolved or explicitly accepted as a documented exception. Keep `resolved_build_tool_license_gate` OPEN until review actually supports closure.
3. **RGL-005 / supply chain:** Pin release-critical third-party Actions to reviewed full commit SHAs, especially the action running in the `contents: write` publish job.
4. **RGL-006 / tests:** Add isolated tests for the tag-only gate logic: absent/invalid approval, wrong SHA/tag, placeholder evidence, each OPEN gate, unresolved Cargo license metadata/text. Never create a real tag or publish while testing.
5. **RGL-007 / artifact metadata:** Set `PACKAGE_VERSION` from the checked-out `git rev-parse HEAD`, not the synthetic PR merge `github.sha`; PR artifact currently identifies candidate version `3778d074...` while its source SHA is `8a2b4a7...`.
6. **RGL-008 / PR evidence:** Refresh PR #9 body; it still records superseded head `334cfdf...` and old in-progress run status.

## Rights and fixture gates — do not fabricate

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: OPEN.
- `PM-FIXTURE-029_GLOBAL_AUDIT`: OPEN. The 120-file manifest and blob identities do not establish item-by-item authorship or redistribution rights.
- `resolved_build_tool_license_gate`: OPEN.
- `NOTICE_ATTRIBUTION_GATE`: OPEN.
- Do not create `docs/RELEASE_RIGHTS_APPROVAL.md`, do not populate any gate as CLOSED, and do not claim the current inventory output grants rights.
- No merge, tag, public Release, public SDK asset, or DONE is authorized.
- Retained M6/M7/M8 refs are merged/historical; their deletion is not a gate.

Complete one remediation batch on the existing PR #9 branch, run all applicable exact-head CI and bundle checks, and return the new exact SHA to an independent AUDITOR. After fresh audit, a separate REVIEWER may decide on merge. Preserve counters: `root_attempt_count=211`, `strategy_switch_count=34`, `infra_failure_count=2`, `same_root_failure_streak=1`. No background worker exists.
