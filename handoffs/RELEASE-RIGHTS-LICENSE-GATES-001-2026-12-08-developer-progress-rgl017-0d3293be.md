# Developer progress handoff — RGL-017 — candidate 0d3293be

## Current role and disposition

- Work item: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: `DEVELOPER`
- Next role: `DEVELOPER` (continue validating this exact SHA; not ready for Auditor handoff yet)
- Main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Active branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT / unmerged
- PR base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Current branch and PR head SHA: `0d3293be122bae6d8369cc3aa294f97ee35ea8a1`
- Branch compare against main: 31 commits ahead, 0 behind; 8 files; +4,065 / -29.
- The final candidate SHA is the only SHA that may be used for the next CI and audit decisions. Runs on `d2b9b4f` and `3d59fb9` are superseded by this SHA and are not evidence for it.

## RGL-017 implementation

Implemented on the existing branch and PR; no new work branch or PR was created.

Changed files:
- `bindings/scripts/collect-gradle-license-inventory.py` — blob `d243e5e6a63ac35a7cd4d34634bd77f986d3a8e1`
- `bindings/scripts/test-gradle-license-inventory.py` — blob `57bd2da291a86f0d65f058d205a9f2470260d89e`

The collector now:
- rejects a compressed archive larger than 128 MiB before opening it;
- enforces a 512 MiB aggregate compressed-archive budget per component;
- applies a 4,096-member budget per component;
- checks ZIP central-directory records incrementally from the bounded EOCD/ZIP64 metadata region, stopping after the remaining budget plus one record rather than trusting the EOCD count alone;
- does not call `ZipFile.infolist()` or sort member metadata until the independent central-directory preflight has confirmed the archive fits the remaining member budget;
- stops scanning the affected archive and later archives when the component member/aggregate-byte budget is reached;
- emits an explicit archive-scan-truncated status and unresolved message that says the exact number of uninspected LICENSE/NOTICE files is unknown. It does not report an invented omission count for uninspected entries.

The existing limits remain unchanged:
- 512 KiB per license/NOTICE file;
- 24 copied license files per component;
- 2 MiB total copied license bytes per component;
- 16 bounded path samples for existing omission diagnostics.

Synthetic regression coverage added:
- oversize compressed archive is skipped and remains unresolved;
- irrelevant ZIP members exhausting the scan budget while LICENSE and NOTICE entries occur beyond the cap;
- forged-low EOCD member count does not bypass the raw central-directory scan cap.

Existing unsafe-path, review-key, per-file, file-count, aggregate-byte, scope and missing-metadata tests remain in place. No test was deleted or weakened. A local Python spot-check of a six-member ZIP verified ordinary ZIP member counts and the forged-low EOCD early-stop result; this is supplementary, not a substitute for GitHub CI.

## Exact-SHA CI — still running

All run records below bind to `0d3293be122bae6d8369cc3aa294f97ee35ea8a1`.

| Workflow | Run | Job | Current evidence |
|---|---:|---:|---|
| Rust Fast CI (PR) | 48172629356 | 147854288377 | completed / success; unsafe-policy, Format, Clippy, Build, Test, fixture/package contract and dependency checks succeeded |
| Release Core SDK (PR) | 48172629169 | 147854287312 | verification job completed / success; Format, Clippy, locked build/test, M1–M8, dependencies, header/ABI, package generator, Gradle license collector tests, release authorization tests, docs/SBOM succeeded |
| Release Core SDK (PR) | 48172629169 | 147855915053 | Android AAR build still in progress |
| Release Core SDK (PR) | 48172629169 | 147855915036 | iOS 15 XCFramework job queued |
| Release Core SDK (push) | 48172612466 | 147854225729 | verification job completed / success; same Format/Clippy/build/test, M1–M8 and collector/verifier checks succeeded |
| Release Core SDK (push) | 48172612466 | 147855793938 | Android AAR build still in progress |
| Release Core SDK (push) | 48172612466 | 147855794045 | iOS 15 XCFramework build still in progress |
| Mobile Bindings CI (PR) | 48172629310 | 147854477637 | Android AAR build/smoke job still in progress |
| Mobile Bindings CI (PR) | 48172629310 | 147854476992 | iOS 15 XCFramework/simulator smoke job still in progress |

The publish-only jobs were skipped by the PR/non-tag guards as expected; this is not a failure or authorization to publish. At this checkpoint no failed job/step was observed on the current SHA. The exact-SHA workflow set is not yet complete, so the candidate has not been handed to AUDITOR.

## Rights, review and branch boundaries

All four gates remain OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Retained external findings RGL-001 (source/reuse rights), RGL-002 (fixture provenance/rights), and RGL-004 (build-tool license / NOTICE disposition) remain unresolved. No rights approval or license disposition was created. PR #9 must remain DRAFT. No merge, tag, publication, gate closure or DONE transition is authorized.

The prior Auditor report `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-97ec5cde.md` (blob `51f3243d6b84c14b4bc85f875a63307bcd9df678`) and Reviewer report `reviews/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-review-97ec5cde.md` (blob `4b7f42bc66fb961e44f549e30c91a7bd6f385540`) apply to SHA `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`, not this new candidate. A fresh independent audit of `0d3293be...` is required after its CI completes successfully.

M6/M7/M8 refs are historical/retired: PR #6 merged at `cc506ea971d3c4599c87c7f04a8f02de94a52d37`, PR #7 at `5bf7a6325001b95307760f2cfc32022947fa1570`, and PR #8 at `8b1805a2a188476d87bc29cfab76491b77c0c921`. Their ref cleanup remains deferred and is not a gate. The only active work is PR #9.

Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this execution environment; no local cargo or platform build result is claimed. Failure counters are preserved: root_attempt_count=217, strategy_switch_count=35, infra_failure_count=3, same_root_failure_streak=0. No CI failure or infrastructure failure is added at this checkpoint.

## Next action

Continue checking the live workflow runs/jobs/steps for the exact SHA above. When all required Rust Fast CI, Release Core SDK PR/push verification and platform build jobs, and Mobile Bindings PR Android/iOS checks are completed successfully, write a final Developer handoff with those exact run/job/step conclusions and hand this SHA to an independent AUDITOR. If any current-SHA job fails, retrieve every failed job/step/log, classify the root cause and remediate in one batch on this same branch/PR; rerun CI on the resulting exact new SHA. Do not self-audit, approve, merge, publish or close any rights/license gate.
