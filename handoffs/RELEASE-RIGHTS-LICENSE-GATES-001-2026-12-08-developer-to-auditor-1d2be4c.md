# Developer-to-Auditor handoff — exact release candidate ready for independent audit

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role transition: **DEVELOPER → independent AUDITOR**
- Handoff recorded UTC: `2026-12-08T15:58:09.052Z`
- Current `main` SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT
- PR base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact candidate code / docs / PR head SHA: `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`
- Current branch ref independently re-read and matches the PR head.
- Candidate diff: **8 files, +2,432 / -26; no removed files**.
- `docs/PARITY_MATRIX.md` is unchanged at blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`; `docs/PARITY_ACCEPTANCE.md` remains the current main baseline blob `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`.

## Candidate paths

| Path | Change |
|---|---|
| `.github/workflows/release.yml` | modified |
| `bindings/scripts/collect-gradle-license-inventory.py` | added |
| `bindings/scripts/package-headers-docs.sh` | added |
| `bindings/scripts/test-gradle-license-inventory.py` | added |
| `bindings/scripts/test-package-headers-docs.sh` | added |
| `bindings/scripts/test-release-authorization.py` | added |
| `bindings/scripts/validate-release-authorization.py` | added |
| `docs/RELEASE_RIGHTS_INVENTORY.md` | modified |

## Prior independent audit and scope of this handoff

The prior Auditor report is `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-8e713ab.md`, blob `9d6df3a7721c07c4a12434ed0ca6225d10a9c0dd`, based on the earlier pre-remediation source. Its decision was P0=0, P1=3, P2=1:
- RGL-001 P1: no maintainer/source-rights authorization for upstream Go reuse/public distribution.
- RGL-002 P1: global 120-file fixture-origin / rights audit lacks independent per-file origin evidence.
- RGL-003 P1: Release pipeline did not support a complete no-publish validation/build flow.
- RGL-004 P2: dependency/toolchain license and NOTICE/attribution evidence was incomplete.

This candidate is the consolidated engineering remediation for RGL-003 and the evidence-generation portion of RGL-004. The prior audit is **not** an audit of `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`; a fresh audit is required. RGL-001 and RGL-002 were intentionally not claimed fixed.

## Developer implementation summary

- Replaced the invalid/partial release workflow with one no-publish candidate pipeline that validates all M1–M8 verifiers, runs Rust format/Clippy/build/test/license checks, verifies C header/ABI generation, tests package generation, tests the synthetic authorization validator, and builds Android AAR plus iOS 15 device/simulator XCFramework assets.
- Added the package generator for C header, SDK docs, Cargo license inventory, SPDX SBOM and third-party license/NOTICE material.
- Added Gradle/Maven/Android SDK/toolchain inventory generation from the actual release runner. Unknown or missing metadata is surfaced, not guessed.
- Added a fail-closed exact-tag authorization validator. It does not make rights decisions and does not create approval files.
- All four actual gate fields in `docs/RELEASE_RIGHTS_INVENTORY.md` remain OPEN.
- All 15 synthetic release-authorization tests pass on the exact candidate SHA.
- No production approval, legal grant, fixture provenance acceptance, license disposition or public-release authorization was created.

## Exact-head CI evidence

All current runs are linked to the same exact candidate SHA `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`:

| Workflow | Run | Job(s) | Result |
|---|---:|---|---|
| Release Core SDK — PR | `48095020618` | verify `147578659131`; Android `147580572823`; iOS `147580572731`; bundle validation `147589899065` | completed / success |
| Release Core SDK — branch push | `48095000781` | verify `147578590959`; Android `147580336690`; iOS `147580337034`; bundle validation `147582902167` | completed / success |
| Rust Fast CI — PR | `48095020479` | `147578755879` | completed / success |
| Mobile Bindings CI — PR | `48095020502` | Android `147578882939`; iOS `147578882402` | completed / success |

The Release verifier job recorded Format, Clippy, Build, Test, `parity-cli verify-m1` through `verify-m8`, cargo-deny checks, header/ABI validation, package-generator tests, Gradle inventory tests and the 15 fail-closed authorization tests as successful. Android AAR and iOS 15 device/simulator builds succeeded. The PR and push candidate bundle assembly jobs both succeeded.

The tag-only branch-protection and source-rights/license authorization steps were skipped on these PR/non-tag branch runs by their event guards. They are **not** being claimed as passed. The release publish job was skipped on both non-publishing candidate runs as expected.

## Independent candidate-bundle verification

The two full candidate bundles were downloaded and inspected locally:

| Evidence | PR run | Push run |
|---|---:|---:|
| Artifact ID | `16182514508` | `16182373362` |
| ZIP bytes | 36,591,059 | 36,591,071 |
| Downloaded archive SHA-256 | `8a33f21099faa1b5943e298311521a3362222056c19b69a822ab24ae16ee7da2` | `f0ce188a50b96e48d1cc07cdf6fece6f8c3139e08793d4c52ab9d70a9aada4dc` |
| ZIP integrity | PASS | PASS |
| Manifest entries / actual payload files | 20 / 20 | 20 / 20 |
| Manifest set equals actual file set | yes | yes |
| Recomputed SHA-256 entries | 20/20 PASS | 20/20 PASS |
| Metadata source SHA / package version | exact candidate SHA | exact candidate SHA |

**Important reproducibility caveat:** the PR and push bundles have the same 20 payload paths but are not byte-identical across all payload files. Eight assets are identical and 12 payload assets have run-scoped differences; `SHA256SUMS.txt` necessarily differs as a result. This was checked rather than assumed.

- Byte-identical between runs: Android AAR, C header, SDK docs ZIP, Cargo license inventory, Android component-license archive/report, iOS toolchain inventory and the non-approval provenance placeholder.
- `BeixiaoguoCore.xcframework.zip` outer ZIP hash differs, but all 12 files extracted from the two XCFramework archives are byte-identical.
- `THIRD_PARTY_LICENSES_AND_NOTICES.md` and its ZIP differ only because the generated UTC timestamp differs.
- The Android/Gradle component inventory has 185 rows; only `source_evidence` and derived `review_key` differ across the runs for 171 rows because the full input-report hashes are run-specific. The summary's derived review-key/hash fields consequently differ.
- Gradle build/environment/runtime/test report outputs differ in elapsed-time lines; Android toolchain inventory differs in the runner kernel image version.
- SPDX SBOM creation time and package metadata generation time differ.
- Rust toolchain inventory records the actual per-event `workflow_ref` / `workflow_sha` (PR merge ref versus branch push); both still name the same `source_sha` and package version.

Both bundle manifests are internally complete and valid. No claim is made that the two full bundles, all 20 asset hashes, or a future published Release asset set are byte-identical. The Auditor should decide whether the observed run-specific differences are acceptable provenance variability or require further normalization. Do not combine inventories from different workflow runs as if they formed one attested bundle.

The PR-side Android inventory records 185 rows, 18 rows with `NOASSERTION` license metadata, and 111 resolved modules without copied license/NOTICE text. The generated summary is evidence only; it leaves review OPEN.

## Rights, authorization and publication gates — remain OPEN

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION.
- `PM-FIXTURE-029_GLOBAL_AUDIT`: OPEN; 120 files still require independent item-level source/authorship/rights evidence.
- `resolved_build_tool_license_gate`: OPEN; exact component/toolchain license disposition remains pending.
- `NOTICE_ATTRIBUTION_GATE`: OPEN.
- `main` branch-protection status: NOT CONFIGURED OR NOT VERIFIED; no successful authorized Administration-scope read is recorded.
- `RELEASE_POLICY_TOKEN`: required by tag path; secret/permission not verified.
- Exact maintainer rights approval: NOT CREATED.
- Independent license disposition: NOT CREATED.
- No tag or GitHub Release was created; no public asset is claimed.
- No `docs/RELEASE_RIGHTS_APPROVAL.md` or fabricated `status: APPROVED` record was created.

## Auditor task

Independently re-read the current main, rotator-state, the complete PR #9 diff and the exact candidate SHA. Audit all eight changed files against the current policy, AGENTS, Release contract, MIT-only and source-rights boundaries, exact candidate CI, all 20 bundle entries, generated SBOM/license inventories and all KEEP constraints. Review the 12 run-scoped cross-bundle differences above and explicitly decide whether they are P2 or require a developer remediation batch. Re-evaluate RGL-003 and the mechanically addressed portion of RGL-004 on this exact SHA. Preserve RGL-001, RGL-002 and all four external gates unless independent evidence actually closes them.

Return a report with finding IDs, P0/P1/P2, path/line, evidence, impact, reproduction and fix/closure criteria. Do not modify production code/tests, approve rights, merge PR #9, create a tag, publish, or mark DONE. On completion, write the audit report and the next-role handoff to `rotator-state`, then let an independent REVIEWER decide.

## Developer execution limits and retained state

- Local Rust/Cargo/Gradle/Xcode toolchains were unavailable; no local toolchain commands are claimed. Exact-head GitHub Actions are the machine evidence.
- Historical counters are preserved: `root_attempt_count=214`, `strategy_switch_count=35`, `infra_failure_count=2`, `same_root_failure_streak=1`. This turn introduced no new CI/test failure and did not increment counters.
- M6/M7/M8 merged branch refs remain RETIRED_MERGED; cleanup is `CLEANUP_DEFERRED_NOT_A_GATE`.
- PR #9 remains OPEN / DRAFT. Do not merge, tag, publish, or mark DONE.
- No background worker exists.
