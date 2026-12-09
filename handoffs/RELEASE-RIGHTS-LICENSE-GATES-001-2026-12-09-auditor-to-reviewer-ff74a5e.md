# AUDITOR → REVIEWER Handoff — Release Rights/License Gate Remediation

- Recorded UTC: 2026-12-09T09:05:01.933Z
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Candidate branch / PR: `rotator/release-pipeline-gates-20261208` / #9
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact reviewed candidate SHA: `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`
- Auditor report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-ff74a5e.md`
- Auditor report blob SHA: `47b712a1b5ea195706132a2dd0c79cf71407e4f1`
- Auditor checkpoint commit on `rotator-state`: `8c8f4e751f3a8c67c29b57fd8b0a797093ae8be1`
- Decision: **AUDIT_PASS_TO_REVIEWER_WITH_P2_FOLLOW_UP** — P0=0, P1=0, P2=1.

## Live facts rechecked

- `main` HEAD remains `8e713ab94963be450059e11098081e382c3ea08a`.
- Candidate branch HEAD remains `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`.
- PR #9 remains OPEN / DRAFT / UNMERGED; 67 ahead, 0 behind; 15 paths (+6,900 / -48); sole open PR.
- M6/M7/M8 PRs are merged. Their retained refs are historical and cleanup is deferred, not a gate.
- The candidate is one commit beyond the prior Reviewer-reviewed SHA `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`. The current code delta is the four-file RGL-038/039/040 remediation batch, and the PR leading live-status section has been refreshed.

## Auditor findings

- **RGL-038 CLOSED / FIX VERIFIED (former P1):** Cargo declaration `NONE` is now unresolved for independent APPROVED even when LICENSE text is copied. Synthetic tests cover with/without path, reject independent approval and preserve the owner-accepted `UNVERIFIED` path.
- **RGL-039 CLOSED / FIX VERIFIED (former P1):** Unix ZIP symlink and other non-regular LICENSE/NOTICE entries are rejected before read, marked incomplete and routed to unresolved disposition. Separate LICENSE and NOTICE regressions verify target bytes are never copied.
- **RGL-040 CLOSED / FIX VERIFIED (former P2):** Multiple competing expected/fallback POMs fail closed; differing evidence bytes from cache hash variants generate an unresolved collision diagnostic. Regressions cover both.
- **RGL-036 CLOSED:** PR #9 leading live-status section now reflects the exact current SHA, diff, CI and bundle digests.
- **RGL-031 through RGL-035 remain CLOSED** on the previously audited code; the current one-commit remediation delta does not weaken those controls.
- **RGL-037 remains OPEN / P2:** main branch protection is absent/unverified. Branch listing says `protected=false`; detailed protection API returned 403. The validator still requires approval review count, stale-review dismissal, latest-push approval and admin enforcement. Required per-release approval/disposition files are absent on main. This remains an external hard prerequisite for any publish-only operation, but does not create a P0/P1 defect in this remediation candidate.

## Exact-head validation

All workflow run API records were independently matched to candidate head `ff74a5e...`:
- Rust Fast PR run 48262470650 / job 148159534356: SUCCESS.
- Mobile Bindings PR run 48262470741: Android job 148159535103 SUCCESS; iOS job 148159535614 SUCCESS.
- Release Core SDK PR run 48262470701: Verify 148166301332 SUCCESS; Android retry 148166300713 SUCCESS; iOS 148166303409 SUCCESS; freeze 148168057436 SUCCESS.
- Release Core SDK push run 48262459714: Verify 148159494808 SUCCESS; Android 148160998220 SUCCESS; iOS 148160998036 SUCCESS; freeze 148163303352 SUCCESS.
- The first PR Android attempt 148161095719 failed only because Maven Central returned HTTP 429; unchanged-source job-only retry passed. Counters remain `root_attempt_count=228`, `strategy_switch_count=36`, `infra_failure_count=4`, `same_root_failure_streak=0`.

Both frozen non-publishing bundles were downloaded and independently verified:
- PR artifact 16265021076, 36,569,850 bytes, SHA-256 `37167301124431a9ee21249fc0e69fa8e155d82d0fe6c7d7984a0dbd5481b563`.
- Push artifact 16263996303, 36,569,824 bytes, SHA-256 `6e79a70d7e2ea430ee7ea26f5ef501ac5c75cb14b052818764ff29aa9843e374`.
- Both have 21 unique outer ZIP entries, exact 20-payload manifest path sets, 20/20 payload hashes, and nested AAR/XCFramework/SDK-docs/Cargo-notice/Android-license archives passing integrity (12/12/8/76/74 entries).
- Provenance in both binds exact source SHA `ff74a5e...` and respective build run. Both status values are `BUILD_COMPLETE_AWAITING_OWNER_DISPOSITION`; neither artifact is public or publishing evidence.

## Retained rights/evidence limitations

The four rights/license fields are `CLOSED_OWNER_ACCEPTED_UNVERIFIED`, not independently verified:
`AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, `NOTICE_ATTRIBUTION_GATE`.
RGL-001/RGL-002/RGL-004 remain UNVERIFIED. Cargo inventory remains 44 rows / 40 unresolved diagnostics. Android inventory remains `OPEN_PENDING_INDEPENDENT_REVIEW`, 182 rows / 128 unresolved items. No independent legal, source-rights, fixture provenance, dependency license or NOTICE clearance is claimed.

No local Rust/Cargo/Gradle/Xcode execution is claimed; CI/synthetic/emulator/simulator evidence is not physical-device or live-upstream evidence.

## Required independent REVIEWER action

1. Independently refresh `main`, `rotator-state`, remote refs, PR #9 metadata/body, the exact 15-path diff, base/head SHA and the exact-SHA workflow jobs/steps.
2. Read this Auditor report and independently assess closure of RGL-038/039/040, retained closures RGL-031–036, and continuing P2 RGL-037. Confirm the current owner-accepted-unverified disposition has not been misrepresented as legal verification.
3. Recheck the two immutable artifact records/provenance and ensure non-publishing workflow skips are not treated as release authorization.
4. Review `PARITY_MATRIX.md`, `PARITY_ACCEPTANCE.md`, KEEP scope, current diff and acceptance conditions. Decide MERGE or RETURN based on your independent findings. Any merge must be followed by live main/merge-SHA verification and state persistence.
5. Keep all publication gates fail-closed. RGL-037 (main protection) and the absence of exact per-release approval/disposition on main prevent public publish-only authorization. No tag, public Release, SDK distribution or DONE is authorized by this handoff.

**No code was changed by the Auditor. PR #9 is still OPEN / DRAFT / UNMERGED. Do not create another branch or PR.**
