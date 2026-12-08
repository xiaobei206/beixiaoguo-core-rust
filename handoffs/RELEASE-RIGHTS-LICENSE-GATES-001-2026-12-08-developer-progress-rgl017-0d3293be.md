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


## CI progress update — exact candidate 0d3293be — 2026-12-08T22:13Z

This addendum supersedes the earlier "still running" status for the Release Core SDK push platform jobs and the earlier running status for the Release Core SDK PR Android job. The exact head remains `0d3293be122bae6d8369cc3aa294f97ee35ea8a1`; the branch and PR did not move.

Completed on the exact SHA:
- Rust Fast CI PR run `48172629356`, job `147854288377`: SUCCESS.
- Release Core SDK PR run `48172629169`, verification job `147854287312`: SUCCESS; Android AAR job `147855915053`: SUCCESS; iOS XCFramework job `147855915036`: QUEUED at last check.
- Release Core SDK push run `48172612466`: workflow SUCCESS. Verification job `147854225729`, Android AAR job `147855793938`, iOS XCFramework job `147855794045`, and non-publishing bundle freeze job `147858137229`: all SUCCESS.
- Mobile Bindings CI PR run `48172629310`, Android AAR / minified Release smoke job `147854477637`: SUCCESS. iOS XCFramework / simulator job `147854476992`: still IN_PROGRESS at `Run iOS simulator ABI and client lifecycle smoke`; no failure step observed.

The successful Release Core SDK push run produced, without public publication:
- `release-candidate-bundle`, artifact ID `16221949665`, 36,570,373 bytes, digest `sha256:c75b02143407ec34209342589b38f67d54f646bad00afc8eeb6f658c531a9d8b`, expiry `2027-03-08T22:06:05Z`.
- `release-android-assets`, artifact ID `16223302966`, digest `sha256:e7c1f732329663c885ce34b01ecc14a04ac1ac82e8f71db7e172d9eff7081636`.
- `release-ios-assets`, artifact ID `16222943063`, digest `sha256:a24c21a2a78937bb0583ac8f2f75c7e11e56d5e7a4d622867d30f5c5f126dde1`.
- `release-metadata`, artifact ID `16223951001`, digest `sha256:86be7a65493dd5ce450e7aa169ba5a2371d3e0ed1a46d96ab83a8f9a1853ef5f`.

The release-candidate bundle is a non-publishing Actions artifact, not a GitHub Release. The publish-only job was skipped by the expected non-tag guard. The independent Auditor should download and inspect artifact `16221949665` from run `48172612466` and bind findings to its digest along with the exact source SHA. It is not legal approval or publication.

Remaining exact-SHA gates before Auditor handoff: finish Mobile Bindings CI iOS job `147854476992` and Release Core SDK PR iOS job `147855915036`; confirm the parent PR workflow reaches a terminal success and no failures emerge. Prior Audit/Review does not cover this candidate. All four external rights/license gates stay OPEN, PR #9 stays DRAFT, and no merge/tag/public release/DONE is authorized.

## CI progress update — exact candidate 0d3293be — 2026-12-08T22:21Z

The branch and PR are unchanged: rotator/release-pipeline-gates-20261208 / PR #9 OPEN-DRAFT, base main@8e713ab94963be450059e11098081e382c3ea08a, exact head 0d3293be122bae6d8369cc3aa294f97ee35ea8a1.

Newly verified on that exact SHA:
- Mobile Bindings CI PR run 48172629310 completed SUCCESS. Android job 147854477637 and iOS job 147854476992 both completed SUCCESS; all job steps succeeded, including Android emulator/minified Release AAR smoke and iOS simulator ABI/client-lifecycle smoke.
- Release Core SDK PR run 48172629169: exact-source verification job 147854287312 SUCCESS, Android job 147855915053 SUCCESS, publish-only job 147854290133 skipped by the PR guard, and iOS job 147855915036 remains IN_PROGRESS at “Build and validate iOS 15 device/simulator XCFramework”. Parent workflow remains IN_PROGRESS.
- Rust Fast CI PR run 48172629356 is SUCCESS; its Format, Clippy, Build, Test, M8/Android contract verifier, and dependency check steps all succeeded.
- Release Core SDK push run 48172612466 is SUCCESS; verification, Android, iOS, and bundle-freeze jobs all completed SUCCESS. Its non-tag publish-only job was skipped by the expected guard.
- The non-publishing release-candidate-bundle artifact 16221949665 remains available (36,570,373 bytes; digest sha256:c75b02143407ec34209342589b38f67d54f646bad00afc8eeb6f658c531a9d8b; expiry 2027-03-08T22:06:05Z). It is CI evidence, not publication or authorization.

No current-head failure was observed. The independent audit must wait until the remaining Release PR iOS job and parent workflow are terminal-success. The previous audit/review of 97ec5cde... does not cover this head. All four external rights/license gates remain OPEN; no merge, tag, release, publication or DONE authorization exists. Local Rust/Cargo/Gradle/Xcode toolchains remain unavailable in this execution environment; no local command result is claimed.

Next action: keep monitoring job 147855915036; if green, write the final Developer checkpoint and hand exact SHA 0d3293be... to independent AUDITOR. If it fails, fetch every failed step/log and fix in one batch on the same branch/PR, then rerun exact-SHA CI.

## Final Developer CI evidence — exact candidate 0d3293be — 2026-12-08T22:23Z

### Current GitHub state
- Main remains 8e713ab94963be450059e11098081e382c3ea08a.
- Only open PR is #9, OPEN / DRAFT / unmerged, base main@8e713ab94963be450059e11098081e382c3ea08a, head rotator/release-pipeline-gates-20261208@0d3293be122bae6d8369cc3aa294f97ee35ea8a1.
- Current candidate compare: 31 commits ahead, 0 behind; 8 files, +4,065 / -29. Exact paths: .github/workflows/release.yml; bindings/scripts/collect-gradle-license-inventory.py; bindings/scripts/package-headers-docs.sh; bindings/scripts/test-gradle-license-inventory.py; bindings/scripts/test-package-headers-docs.sh; bindings/scripts/test-release-authorization.py; bindings/scripts/validate-release-authorization.py; docs/RELEASE_RIGHTS_INVENTORY.md.
- Candidate document blob: docs/RELEASE_RIGHTS_INVENTORY.md = 8f18290c4c5e4b52f0c6f27839a5d04f21cc1580. RGL-017 source/test blobs remain d243e5e6a63ac35a7cd4d34634bd77f986d3a8e1 and 57bd2da291a86f0d65f058d205a9f2470260d89e.

### Exact-SHA workflow results
All parent runs below report the exact head SHA 0d3293be122bae6d8369cc3aa294f97ee35ea8a1 and are terminal SUCCESS:
- Rust Fast CI PR run 48172629356: job 147854288377 SUCCESS. Release unsafe/panic policy, Format, Clippy, Build, Test, M8/Android package contract verifier and dependency checks passed. The M0 seed-state report step was intentionally skipped as not applicable.
- Mobile Bindings CI PR run 48172629310: Android job 147854477637 and iOS job 147854476992 both SUCCESS, with all steps SUCCESS, including Android emulator/minified Release consumer smoke and iOS simulator ABI/client-lifecycle smoke.
- Release Core SDK PR run 48172629169: verify job 147854287312 SUCCESS; Android job 147855915053 SUCCESS; iOS 15 device/simulator XCFramework job 147855915036 SUCCESS; complete bundle-freeze job 147864429547 SUCCESS. Publish-only job 147854290133 was skipped by the expected PR guard, not a release failure or authorization.
- Release Core SDK push run 48172612466: verify job 147854225729, Android job 147855793938, iOS job 147855794045 and bundle-freeze job 147858137229 all SUCCESS. Publish-only job 147854228709 was skipped by the expected non-tag guard, not release authorization.

For verification, the exact job-step lists were fetched for Rust Fast; Mobile Android/iOS; Release PR verification, Android, iOS and bundle freeze; and Release push verification, Android, iOS and bundle freeze. All required steps completed SUCCESS. No failure occurred on this candidate SHA. This Rotator environment did not have Rust/Cargo/Gradle/Xcode toolchains; no local cargo or platform command result is claimed.

### Non-publishing artifacts
Primary artifact for independent inspection:
- Run 48172629169; artifact 16224097076; release-candidate-bundle; 36,570,400 bytes; digest sha256:c5909ab6164f46349f16b3df319ee16d81c1d351babd856ef2dabe6bd3f6f92c; unexpired; expiry 2027-03-08T22:06:11Z.

Same-code-SHA push-run cross-check artifact:
- Run 48172612466; artifact 16221949665; release-candidate-bundle; 36,570,373 bytes; digest sha256:c75b02143407ec34209342589b38f67d54f646bad00afc8eeb6f658c531a9d8b; unexpired; expiry 2027-03-08T22:06:05Z.

Both are non-publishing workflow artifacts, not GitHub Releases or public authorization.

### Release restrictions and role transfer
All four external rights/license gates remain OPEN: AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE, PM-FIXTURE-029_GLOBAL_AUDIT, resolved_build_tool_license_gate and NOTICE_ATTRIBUTION_GATE. No main-branch docs/RELEASE_RIGHTS_APPROVAL.md or docs/RELEASE_LICENSE_DISPOSITION.json exists. PR #9 must remain DRAFT. No merge, tag, public release, publication, gate closure or DONE is authorized. The previous Auditor/Reviewer SHA 97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd does not apply to this candidate.

Developer role is complete for this exact candidate and is handed to an independent AUDITOR. Required scope: inspect the full 8-file diff, RGL-017 collector and tests, all KEEP/resource/security boundaries, source/fixture rights, exact CI, release inventory and primary artifact 16224097076. The Auditor must create its own report in rotator-state and return any P0/P1 as one remediation batch; Developer must not self-audit or approve.
