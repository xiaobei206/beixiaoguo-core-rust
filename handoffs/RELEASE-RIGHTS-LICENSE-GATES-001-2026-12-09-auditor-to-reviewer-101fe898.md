# Auditor-to-Reviewer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-09
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure_group_id: RELEASE-RIGHTS-LICENSE-GATES-001
- From role: independent AUDITOR
- Next role: independent REVIEWER
- Candidate branch: rotator/release-pipeline-gates-20261208
- PR: #9 — OPEN / DRAFT / UNMERGED
- Base SHA: 8e713ab94963be450059e11098081e382c3ea08a
- Exact reviewed code SHA: 101fe89845d910382e44676607468da5964fe60e
- Main HEAD: 8e713ab94963be450059e11098081e382c3ea08a
- rotator-state parent HEAD: 0b1cba4c59cc5c45bf99c0a52e9d24b3b6365a02
- Audit report: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-101fe898.md
- Audit disposition: P0=0, P1=0, P2=1 (RGL-030); RGL-026/027/028/029 closed at their reported attack surfaces.

## 1. Verified candidate and evidence

Live GitHub shows PR #9 is the only open PR and remains Draft/unmerged. The candidate branch and PR head both equal 101fe89845d910382e44676607468da5964fe60e; the base equals main at 8e713ab94963be450059e11098081e382c3ea08a. Retired M6/M7/M8 refs remain in place but do not block this work.

Exact-head successful CI:
- Rust Fast CI PR run 48215717805; job 147981431019.
- Mobile Bindings PR run 48215717779; Android 148002998840; iOS 148002999394.
- Release Core SDK PR run 48215717953; verify 148002874064; Android 148004110074; iOS 148004110156; freeze 148005905280; expected PR publish guard 148002876371 skipped.
- Release Core SDK branch-push run 48215709683; verify 148002846305; Android 148003656147; iOS 148003656248; freeze 148005513619; expected non-tag guard 148002847652 skipped.
All workflow heads equal the candidate SHA; required steps passed.

Both artifacts were independently downloaded and verified:
- PR artifact 16243995554; 36,570,055 bytes; SHA-256 1d58591d22513459ff245b5adf7d8c328447169d844bc99e422668b3dec14bc7.
- Push artifact 16242847522; 36,570,023 bytes; SHA-256 6486b073d7dd2aace07b26c20e29e3bee6e362354a032b40ab4406d4dc8bd2d3.
Both contain exactly 20 payloads plus SHA256SUMS.txt; all payload hashes and nested ZIP integrity checks pass. Provenance binds each artifact to source SHA 101fe89845d910382e44676607468da5964fe60e and the correct run/event/ref. They are non-publishing CI artifacts, not the required manual main build.

## 2. Finding disposition

Closed and rechecked:
- RGL-026: shared Win32-safe archive member validation and final joined path validation remain.
- RGL-027: Cargo direct symlink directories/files remain skipped with explicit incomplete diagnostics.
- RGL-028 P1: Cargo explicit manifest license_file Win32 parent aliases and unsafe final destination paths are rejected before copying/ZIP emission; synthetic regressions present.
- RGL-029 P2: symlink archive files/directories directly under a Gradle coordinate version directory now create bounded omissions and an incomplete result; synthetic regression present.

New residual P2:
- RGL-030 — Gradle coordinate-ancestor symlink bypass. The collector checks only whether the final version_dir is a symlink and checks children below that directory. It does not inspect each group/artifact ancestor. A symlink at cache_root/group or cache_root/group/artifact makes version_dir.is_symlink() false while is_dir() is true; traversal through version_dir follows the ancestor and reads the target tree without an omission diagnostic. find_pom has the same unchecked coordinate path.
- Reproduction shape: cache_root/com.example -> external-cache; external-cache/demo-lib/1.2.3/hash-a contains an ordinary JAR with LICENSE and a POM. The version path traverses the external target as a normal directory and the symlink ancestor is not reported.
- Required fix: resolve the trusted cache root, lstat/no-follow every coordinate suffix component (group/artifact/version) for both POM and archive scans, reject/report symlinked components, and add synthetic group-ancestor and artifact-ancestor tests showing external POM/LICENSE/NOTICE bytes are neither read nor copied and unresolved state is retained.

## 3. Reviewer decision requested

Please independently re-read live main/rotator-state, PR #9 base/head/full diff, this exact-SHA audit report, exact-head CI, both bundle provenance/hash evidence, and the four external gates.

The only new technical finding is P2. The Reviewer may:
1. Return RGL-030 to DEVELOPER for one focused remediation batch on the existing branch/PR; or
2. Accept it as a tracked P2 follow-up only with an explicit owner, target (before the next release-gate closure/public release), and validation condition.

The latest Developer handoff explicitly requires PR #9 remain DRAFT and all four external rights/license gates remain OPEN. Therefore, regardless of P2 disposition, do not merge PR #9, create legal approval/disposition records, change branch protection, create a tag, publish assets or mark DONE in this handoff.

## 4. External gates and retained limits

The four gates remain OPEN:
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

RGL-001 P1 (upstream source rights), RGL-002 P1 (fixture rights/provenance) and RGL-004 P2 (build-tool licensing/NOTICE) remain external blockers. Main is currently reported protected=false; the protection-detail read is denied to this integration. Generated inventories and successful CI do not grant rights or legal approval.

Preserve counters: root_attempt_count=222, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0. failure_group_id remains RELEASE-RIGHTS-LICENSE-GATES-001. Local Cargo/Rust/Gradle/Xcode toolchains were unavailable and no local toolchain runs are claimed. background_worker=NONE. Branch cleanup for retired M6/M7/M8 refs remains deferred and is not a gate.
