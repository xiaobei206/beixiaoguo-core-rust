# AUDITOR → REVIEWER Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded UTC: 2026-12-09T04:08:00Z
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9 OPEN / DRAFT / UNMERGED
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact reviewed code SHA: `775f70598db88c1ca869bd033ac11e129fdd1a13`
- Independent audit report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-775f705.md`
- Audit report blob SHA: `62612350efeccb7fb0ed6de2658b518a94f4e226`
- Decision: P0=0, P1=0, P2=2; technical P0/P1 pass, Reviewer disposition required

## Closed on this candidate

- RGL-026 and RGL-027 retained closed.
- RGL-028 P1: explicit Cargo license_file portable path checks and final ZIP path validation verified.
- RGL-029 P2: Gradle cache symlink archive/directory omissions are explicit and fail incomplete.
- RGL-030 P2: group/artifact/version coordinate ancestor symlink and parent-POM symlink cases fail closed through descriptor-anchored no-follow opens.
- Historical RGL-011 through RGL-025 controls rechecked against the later audit record and present candidate source/tests; no regression found.

## P2 items for Reviewer disposition

**RGL-031 — Gradle POM resource boundary.** `collect-gradle-license-inventory.py:35-46, 228-279, 296-403`. POM count/depth/entry caps exist but no POM byte limit exists before full hashing and `ET.parse`. `open_regular_file_beneath` also opens `O_RDONLY|O_NOFOLLOW` without `O_NONBLOCK`, leaving a regular-to-FIFO replacement race before `fstat`. Decide whether to accept with explicit owner/target/validation or return to Developer. Closure requires a per-POM size bound, fail-closed incomplete status, nonblocking open, regular-file verification and oversized/special-file regressions.

**RGL-032 — Cargo source validation/copy TOCTOU.** `package-headers-docs.sh:198-224, 277-360, 426-435`. Source `Path` objects are validated/resolved and sized, then reopened by `shutil.copyfile`; a concurrent symlink or oversized-file replacement can change the object after containment/size checks. Closure requires root/child descriptors, no-follow leaf open, `fstat` on the exact handle, streamed byte-limited copying and deterministic replacement regressions.

## Reviewer action

Refresh live refs, full PR diff, exact candidate CI steps, previous audit/Reviewer disposition and both candidate bundles independently. Do not rely on this handoff in place of a fresh read. Explicitly decide each P2. If returned, DEVELOPER must remediate both in one batch on the existing PR #9 branch and the resulting new SHA must pass fresh exact-head CI and a new independent AUDITOR review.

All four external rights/license gates remain OPEN. Main currently reports unprotected; rights-approval and license-disposition files are absent. No merge, tag, Release, publication, approval creation or DONE transition is authorized. Retired branch cleanup remains deferred and is not a gate.

Preserved counters: root_attempt_count=222; strategy_switch_count=36; infra_failure_count=3; same_root_failure_streak=0. Background worker: NONE.