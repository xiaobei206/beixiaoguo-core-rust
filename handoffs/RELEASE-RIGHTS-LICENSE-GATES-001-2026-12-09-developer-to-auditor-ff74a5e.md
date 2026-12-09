# DEVELOPER → AUDITOR Handoff — Release Rights/License Gate Remediation

- Recorded UTC: 2026-12-09T08:58:28.023Z
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Candidate SHA: `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`
- Base / main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Branch / PR: `rotator/release-pipeline-gates-20261208` / #9
- Live PR: OPEN / DRAFT / UNMERGED; sole open PR and sole active post-M8 remediation branch
- Developer disposition: implementation batch complete; exact-head CI and both non-publishing bundles verified; handoff to independent AUDITOR. No self-audit or approval.

## Live GitHub facts

- `main` HEAD: `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state` HEAD before this handoff commit: `a43aeceeaa6a3671a4fc70b4dc2d61bec2028671`.
- PR #9 remains OPEN / DRAFT / UNMERGED, mergeable, base `main`, head `rotator/release-pipeline-gates-20261208`, exact head `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`.
- Compare: 67 commits ahead, 0 behind; 15 changed paths (+6,900/-48). It is the only open PR and only active post-M8 remediation branch. M6/M7/M8 refs are historical merged refs; cleanup deferred and not a gate.
- PR changed paths are limited to release workflow, release/license scanner/packaging tooling and synthetic tests, release-rights inventory and Rotator policy. No Go baseline, Rust production crate, KEEP, fixture corpus, `PARITY_MATRIX.md` or `PARITY_ACCEPTANCE.md` path changed in this remediation PR.

## Remediation batch — implementation claims pending your independent audit

The prior Reviewer returned candidate `c299bd7f91aedbfe5b50f992cb1ba84b638a0037` with P0=0, P1=2, P2=3. Review report: `reviews/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-review-c299bd7.md` (blob `5dce49307455b0421dbbb0d51233177b9d6bf611`); Reviewer→Developer handoff: `handoffs/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-reviewer-to-developer-c299bd7.md` (blob `970e489eedd5cc999cbdbfce6e393e4aadb83127`).

- **RGL-038 — Cargo `NONE`:** `validate-release-authorization.py` now treats `NONE` like blank/`NOASSERTION` unresolved metadata for independent approval. Synthetic tests cover NONE with and without a LICENSE path, rejection by independent APPROVED even where LICENSE bytes are copied, and preservation of OWNER_ACCEPTED_UNVERIFIED / UNVERIFIED.
- **RGL-039 — Unix ZIP symlink/special LICENSE/NOTICE entries:** Gradle ZIP scanner checks `ZipInfo.create_system` and Unix file-type bits before reading candidate members. Non-regular Unix entries are omitted and mark the archive scan incomplete. Separate synthetic symlink LICENSE and NOTICE regressions prove link-target strings are not copied while regular-file behavior is retained.
- **RGL-040 — Gradle cache ambiguity:** `find_pom()` refuses competing expected POMs / ambiguous fallback POMs across cache hash directories. The collector detects differing LICENSE/NOTICE bytes mapping to the same evidence path, records an unresolved diagnostic and marks the row `_WITH_CACHE_COLLISION`. Synthetic tests cover competing POMs and conflicting license bytes from a second cache hash.

Review the complete exact-head diff and current source line numbers. These remain Developer implementation claims until your report. Preserve all existing tests/assertions, scan bounds, prior RGL-031–035 history and KEEPs.

## Exact-head GitHub Actions — all runs bind to candidate SHA

| Workflow / event | Run | Required jobs | Final result |
|---|---:|---|---|
| Rust Fast CI / PR | `48262470650` | `148159534356` | SUCCESS |
| Mobile Bindings CI / PR | `48262470741` | Android `148159535103`; iOS `148159535614` | both SUCCESS |
| Release Core SDK / PR | `48262470701` | Verify `148166301332`; Android retry `148166300713`; iOS `148166303409`; freeze `148168057436` | all SUCCESS |
| Release Core SDK / branch push | `48262459714` | Verify `148159494808`; Android `148160998220`; iOS `148160998036`; freeze `148163303352` | all SUCCESS |

PR verify job `148166301332` passed Format, Clippy, workspace Build/Test, parity M1–M8, cargo-deny advisories/bans/licenses/sources, C header/ABI, SPDX, release package generator, Gradle inventory, fail-closed authorization tests, SDK docs and SBOM generation. Mobile Android CI includes emulator/minified Release AAR smoke; iOS includes XCFramework build and simulator ABI/client-lifecycle smoke. Release Core SDK PR Android retry, iOS and freeze all passed.

Historical first PR Android job `148161095719` failed because Maven Central returned HTTP 429 fetching `jsr305-3.0.2.pom`. A job-only retry on unchanged source succeeded as `148166300713`. Count this as one verified infrastructure failure: `root_attempt_count=228`, `strategy_switch_count=36`, `infra_failure_count=4`, `same_root_failure_streak=0`. Do not call it an engineering failure. No required verification step remains failed. Expected publish guards: PR publish-only `148166302490` skipped by PR guard; branch-push publish `148159497556` skipped by non-tag guard. Neither is release authorization.

## Both non-publishing candidate bundles downloaded and independently inspected

| Event | Run / artifact | Bytes | GitHub digest = recomputed outer SHA-256 |
|---|---|---:|---|
| Branch push | `48262459714` / `16263996303` | 36,569,824 | `6e79a70d7e2ea430ee7ea26f5ef501ac5c75cb14b052818764ff29aa9843e374` |
| PR | `48262470701` / `16265021076` | 36,569,850 | `37167301124431a9ee21249fc0e69fa8e155d82d0fe6c7d7984a0dbd5481b563` |

Both ZIPs have 21 unique outer entries; `SHA256SUMS.txt` lists exactly 20 payload paths matching the 20 non-manifest entries; all 20 payload hashes pass. Nested archive integrity passes in both: Android AAR (12 entries), XCFramework (12), SDK docs (8), Cargo notices (76), Android component-license archive (74). Provenance for both reports `BUILD_COMPLETE_AWAITING_OWNER_DISPOSITION` and binds `source_sha=ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3` to its corresponding run. Push bundle uses event `push` and branch ref; PR bundle uses event `pull_request`, ref `refs/pull/9/merge`, synthetic merge build SHA `34be559b814a8bb5df38a1056d501ad6cb6433c2`, and exact candidate `source_sha`. These are non-publishing artifacts only.

## Rights / license / external gates remain unresolved

- Four fields remain `CLOSED_OWNER_ACCEPTED_UNVERIFIED`: `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, `NOTICE_ATTRIBUTION_GATE`.
- No independent rights/license verification is claimed. `RGL-001`, `RGL-002`, `RGL-004` remain UNVERIFIED.
- Cargo inventory: 44 packages, 40 unresolved diagnostics. Android: 168 resolved coordinates, 182 rows, 73 copied texts, 15 NOASSERTION rows, 112 modules without copied text, 128 unresolved items; status remains `OPEN_PENDING_INDEPENDENT_REVIEW`.
- Main branches API reports `protected=false`; detailed protection endpoint returned 403 to this integration. Publish-only must remain fail-closed.
- PR live-status preamble was refreshed after exact-head CI and bundle checks (PR updated 2026-12-09T08:55:32Z). RGL-036 is developer-remediated pending confirmation. RGL-037 remains an external main-branch-protection prerequisite.

## Required independent Auditor actions

1. Re-fetch live main/state/branch refs/PR #9, full 15-path diff, base/head and exact-SHA CI jobs/steps; confirm no movement.
2. Independently review RGL-038/039/040, tests and all retained KEEPs, source/provenance, MIT-only dependency, error/resource/safety boundaries and release workflow guards; reassess RGL-031–037 without erasing history.
3. Independently validate both artifact bundles and provenance or clearly separate repeated independent checks from Developer evidence.
4. Produce a fresh report with P0/P1/P2 IDs, paths/lines, evidence, impact, reproduction and closure standards. Return to DEVELOPER if any P0/P1 remains. Transfer to independent REVIEWER only if P0/P1 are zero.

**Restrictions:** Keep PR #9 DRAFT / UNMERGED. No merge, tag, publish-only dispatch, public Release, SDK distribution, DONE, new branch or new PR. Do not reinterpret OWNER_ACCEPTED_UNVERIFIED as verified rights. Skipped publish guards are not publication evidence.

## Execution boundary

Local Cargo/Rust/Rustfmt/Gradle/Xcode toolchains were unavailable on this Rotator node; no local command execution is claimed. The reported build/test evidence is from the exact-head GitHub Actions jobs above. No physical-device, live-upstream or production distribution claim is made.
