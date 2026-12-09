# Independent Reviewer Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Recorded (UTC): 2026-12-09T03:08:04.403Z
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Role: independent REVIEWER
- Work item / failure_group_id: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9 — OPEN / DRAFT / UNMERGED
- Base SHA / live main: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact reviewed candidate SHA: `101fe89845d910382e44676607468da5964fe60e`
- rotator-state parent HEAD: `8285d6472d5e17a13212325d0f5c0ec8955a80ac`
- Decision: **RETURN TO DEVELOPER — remediate RGL-030 on the same branch and PR**
- Finding count: P0=0, P1=0, P2=1

## 1. Independent live-state reconciliation

Immediately before this checkpoint, GitHub returned:

- `main`: `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state`: `8285d6472d5e17a13212325d0f5c0ec8955a80ac`.
- Candidate branch `rotator/release-pipeline-gates-20261208`: `101fe89845d910382e44676607468da5964fe60e`.
- PR #9: OPEN, DRAFT, unmerged; base `main` at `8e713ab94963be450059e11098081e382c3ea08a`; head `rotator/release-pipeline-gates-20261208` at `101fe89845d910382e44676607468da5964fe60e`.
- PR #9 is the only open PR returned by the repository query.
- Remote branch refs: `main`, `rotator-state`, `rotator/m6-runtime-rpc-20261207`, `rotator/m7-ffi-mobile-bindings-20261207`, `rotator/m8-full-audit-release-gates-20261208`, and `rotator/release-pipeline-gates-20261208`. The M6/M7/M8 refs are historical/retired according to the latest valid state checkpoint; they are not active Milestone work and do not block this review. The release-pipeline branch is the sole active candidate branch.

The current `main` baseline blobs were independently fetched and match the latest state checkpoint:

- `docs/ROTATOR_AUTOMATION_POLICY.md`: `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`.
- `AGENTS.md`: `6c92e2aff221f6f142d807a58de44d1833a7491f`.
- `docs/ROADMAP.md`: `f253016efb6e9f028188d860b87def78e515cfff`.
- `docs/PARITY_MATRIX.md`: `27354bd84ee3c1fc9a62dee9c0d01c86593638d`.
- `docs/PARITY_ACCEPTANCE.md`: `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`.

The complete PR diff and all 12 per-file patches were fetched. The change set is 12 files, 46 commits, +5,294 / -29. Its scope is the release workflow, bounded scan/path helpers, Cargo/Gradle license and SPDX evidence collectors, release authorization validator, synthetic tests, and `docs/RELEASE_RIGHTS_INVENTORY.md`. It does not modify Rust production crates, Go sources, fixture corpus, KEEP rows, `PARITY_MATRIX.md`, or `PARITY_ACCEPTANCE.md`.

## 2. Exact candidate CI and bundle evidence

Live workflow-run records show every listed run is completed/successful and has exact `head_sha=101fe89845d910382e44676607468da5964fe60e`:

| Workflow/event | Run | Result and jobs |
|---|---:|---|
| Rust Fast CI / pull_request | 48215717805 | SUCCESS; Format/Clippy/Build/Test/License job 148002873603 SUCCESS |
| Mobile Bindings CI / pull_request | 48215717779 | SUCCESS; Android job 148002998840 SUCCESS; iOS job 148002999394 SUCCESS |
| Release Core SDK / pull_request | 48215717953 | SUCCESS; verify 148002874064, Android 148004110074, iOS 148004110156, freeze 148005905280 all SUCCESS |
| Release Core SDK / push | 48215709683 | SUCCESS; verify 148002846305, Android 148003656147, iOS 148003656248, freeze 148005513619 all SUCCESS |

I fetched step summaries for every required job. All required steps completed successfully, including Format, Clippy, Build, Test, M1–M8 parity verifiers, dependency/license checks, C header/ABI validation, SPDX and package tests, Gradle inventory tests, authorization-gate tests, Android AAR builds, iOS XCFramework builds, and candidate freeze/manifest checks. The PR publish-only guard was SKIPPED as expected for a pull request; the branch-push publish guard was SKIPPED as expected for a non-tag push. No current candidate CI failure is present.

GitHub's artifact metadata matches the independent AUDITOR's recorded candidate-bundle evidence:

- PR bundle: artifact `16243995554`, 36,570,055 bytes, digest `sha256:1d58591d22513459ff245b5adf7d8c328447169d844bc99e422668b3dec14bc7`.
- Branch-push bundle: artifact `16242847522`, 36,570,023 bytes, digest `sha256:6486b073d7dd2aace07b26c20e29e3bee6e362354a032b40ab4406d4dc8bd2d3`.

I rechecked the live artifact IDs, names, sizes, digests and non-expired status. The AUDITOR report records independently recomputed outer hashes, per-payload SHA-256 checks, 20 payloads plus manifest, nested archive integrity and source/run provenance. I treat those byte-level checks as AUDITOR evidence, not as work independently repeated by this Reviewer.

No local Rust/Cargo/Gradle/Xcode command is claimed; the environment has no local toolchains. The exact-head GitHub CI is the available machine evidence.

## 3. Independent code review — RGL-030 remains open

### RGL-030 — P2 — Gradle cache coordinate-ancestor symlinks can bypass the no-follow boundary

**Affected paths and lines**

- `bindings/scripts/collect-gradle-license-inventory.py:123-134`: `coordinate_cache_dir` builds `cache_root / group / artifact / version`; `find_pom` checks only `version_dir.is_dir()` before scanning.
- `bindings/scripts/collect-gradle-license-inventory.py:180-200`: `pom_license_metadata` calls `find_pom` and parses/hashes the returned POM.
- `bindings/scripts/collect-gradle-license-inventory.py:377-389`: `iter_cached_archive_paths` checks only `version_dir.is_symlink()`; a symlink in an ancestor component is not detected.
- `bindings/scripts/collect-gradle-license-inventory.py:455-460`: `collect_license_texts` checks `version_dir.is_dir()` and proceeds into that iterator.
- `bindings/scripts/test-gradle-license-inventory.py:628-672`: current regression covers a symlinked archive and a symlinked directory *inside* the version directory, but not a symlinked group or artifact ancestor.

**Evidence and reproduction**

With a layout such as `cache_root/com.example -> /tmp/outside-cache`, and external files under `/tmp/outside-cache/demo-lib/1.2.3/`, the final `version_dir` path is not itself a symlink. Consequently `Path.is_symlink()` on the final path returns false while `Path.is_dir()` follows the ancestor and returns true. `os.scandir(version_dir)` then traverses the external target. The same coordinate path is used by POM lookup and archive/license collection. This is consistent with the AUDITOR's reproduced filesystem shape and is independently visible from the candidate implementation; no local collector execution is claimed.

**Impact**

The collector's advertised “Symlinks are never followed” boundary is incomplete. A symlinked group/artifact ancestor can cause the Gradle collector to inspect a POM and JAR/AAR/ZIP contents outside the configured cache root without recording an omission. That can contaminate provenance/license evidence, omit the required incomplete/NOASSERTION signal, or copy external LICENSE/NOTICE bytes into the evidence ZIP. This is a meaningful integrity gap in a release-evidence collector, so I do not accept it as a deferred P2 in this candidate.

**Required closure criteria**

1. Establish the trusted cache root and validate every coordinate suffix component (group, artifact, version) using no-follow/lstat semantics before any POM lookup or archive traversal. Confirm the path remains contained beneath the trusted root.
2. Apply the same safe path resolution to both `find_pom` and `collect_license_texts`, including parent-POM lookup. Prefer race-resistant descriptor-based/no-follow traversal rather than relying only on a final-path `is_symlink()` check.
3. Add separate synthetic tests for a symlinked group ancestor and a symlinked artifact ancestor. Put an external POM and JAR/AAR/ZIP containing distinct LICENSE/NOTICE bytes outside the cache root; prove those files are neither read nor copied.
4. Assert an explicit bounded omission plus incomplete/NOASSERTION disposition for affected POM/license evidence; preserve all existing scan/file/depth/archive/member/byte/sample caps.
5. Retain all existing direct-child symlink tests and all RGL-026/RGL-027/RGL-028/RGL-029 regressions; do not relax assertions.

The candidate test suite currently covers direct symlinks below a valid version directory, not the ancestor case. The P2 therefore remains OPEN and is returned as one remediation batch.

## 4. Auditor findings and reviewer disposition

The independent AUDITOR reviewed exact SHA `101fe89845d910382e44676607468da5964fe60e` and reported P0=0, P1=0, P2=1. RGL-026, RGL-027, RGL-028 and RGL-029 were reported closed at their original attack surfaces; RGL-030 is the single residual finding. The Reviewer agrees with the auditor's P0/P1 technical disposition but independently confirms RGL-030 from current source paths and returns it to DEVELOPER.

The release-source inventory on the candidate keeps all four external gates OPEN:

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: OPEN.
- `PM-FIXTURE-029_GLOBAL_AUDIT`: OPEN.
- `resolved_build_tool_license_gate`: OPEN.
- `NOTICE_ATTRIBUTION_GATE`: OPEN.

Live `main` does not contain `docs/RELEASE_RIGHTS_APPROVAL.md` or `docs/RELEASE_LICENSE_DISPOSITION.json` (both content reads return 404). Existing external blockers RGL-001 P1 (upstream source/reuse rights), RGL-002 P1 (fixture provenance/rights), and RGL-004 P2 (build-tool license/NOTICE disposition) remain unresolved. Repository metadata currently reports `protected=false`; the detailed protection endpoint is unavailable to this integration (403). No approval, branch-protection change or rights disposition is inferred.

## 5. Reviewer decision and next steps

**RETURN TO DEVELOPER. Do not merge, approve, publish, tag, or mark DONE.**

- Keep PR #9 OPEN and DRAFT on `rotator/release-pipeline-gates-20261208`; do not create another branch or PR.
- Fix RGL-030 as one remediation batch on this same branch/PR.
- Re-run the applicable exact-head CI after the new candidate SHA.
- Hand the new exact SHA, full diff, synthetic regression evidence and CI step evidence to an independent AUDITOR for re-audit.
- After the independent AUDITOR clears P0/P1, hand the candidate to an independent REVIEWER again.
- Keep all four rights/license gates OPEN until genuine independent evidence and authorized decisions close them. Technical CI or this review does not provide rights approval.
- M6/M7/M8 retired branch refs remain `CLEANUP_DEFERRED`; their deletion is not a gate.

Preserve historical counters unchanged: `root_attempt_count=222`, `strategy_switch_count=36`, `infra_failure_count=3`, `same_root_failure_streak=0`; `failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001`. No counter was reset or incremented by this review. `background_worker=NONE`.

## 6. Reviewer conclusion

P0=0 and P1=0; exact candidate CI and candidate-bundle metadata are healthy; scope and KEEP boundaries are acceptable; external legal/right gates remain OPEN. **RGL-030 P2 is not accepted for deferral.** Return the same candidate branch/PR to DEVELOPER for remediation. No merge/release authorization is granted.
