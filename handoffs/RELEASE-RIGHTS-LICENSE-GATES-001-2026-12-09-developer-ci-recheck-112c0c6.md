# Developer CI recheck handoff — RGL-030

Recorded at: 2026-12-09T03:18:33Z

## Candidate identity
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Existing branch: `rotator/release-pipeline-gates-20261208`
- Existing PR: #9 — OPEN / DRAFT / UNMERGED
- Base: `main` at `8e713ab94963be450059e11098081e382c3ea08a`
- Remediation commit: `112c0c6338efe698f0ebc02c5aec544f0418abe2`
- Commit parent: `101fe89845d910382e44676607468da5964fe60e`
- Commit stats: 797 changes (+577 / -220); paths: bindings/scripts/bounded_scan.py, bindings/scripts/collect-gradle-license-inventory.py, bindings/scripts/test-gradle-license-inventory.py.

## RGL-030 implementation
1. Added descriptor-anchored Gradle coordinate opening. The configured cache root is canonicalized, then group, artifact and version are each inspected with no-follow metadata and opened relative to a live directory descriptor using `O_NOFOLLOW | O_DIRECTORY`. Missing/unsafe paths fail closed.
2. `find_pom` and inherited parent-POM resolution use the same coordinate guard. POM files are opened relative to the verified coordinate descriptor, with every inner path component rechecked no-follow. A symlinked parent coordinate remains `NOASSERTION` and propagates an explicit `POM_SCAN_INCOMPLETE` diagnostic.
3. `collect_license_texts` uses the same coordinate guard. Candidate archives are opened as regular files beneath the verified coordinate descriptor; ZIP central-directory inspection and ZIP reads consume that opened file handle, not the unchecked cache path.
4. Shared bounded directory enumeration now obtains entry types with `follow_symlinks=False`.
5. Added synthetic group-, artifact- and version-ancestor symlink regressions. The external fixtures contain a POM and JAR/AAR/ZIP files with unique LICENSE/NOTICE text. The tests assert the POM parser and ZIP reader are never invoked, no bytes are copied, and POM/archive results stay incomplete/NOASSERTION. A separate inheritance test proves parent-POM lookup rejects a symlinked group ancestor.
6. Existing RGL-026/027/028/029 tests, path checks and scan/resource caps were retained. No production Rust, Go, KEEP, fixture corpus, M8 baseline or parity acceptance files were changed.

## Exact SHA CI observed at checkpoint
All runs below reported head SHA `112c0c6338efe698f0ebc02c5aec544f0418abe2`.
- undefined — Release Core SDK: run `48219896905`, status `in_progress`, conclusion `PENDING`.
- undefined — Mobile Bindings CI: run `48219896976`, status `in_progress`, conclusion `PENDING`.
- undefined — Rust Fast CI: run `48219896982`, status `completed`, conclusion `success`.
- undefined — Release Core SDK: run `48219888801`, status `in_progress`, conclusion `PENDING`.
- Rust Fast CI PR run `48219896982`: completed SUCCESS.
- Release Core SDK PR run `48219896905`: IN_PROGRESS; verification job `148017088478`; publish-only guard job `148017090945` skipped as expected.
- Mobile Bindings CI PR run `48219896976`: IN_PROGRESS; Android job `148017089035`; iOS job `148017088499`.
- Release Core SDK branch-push run `48219888801`: IN_PROGRESS; verification job `148017061751`; publish-only guard job `148017063722` skipped as expected.
- No required CI failure was present at this observation. The Release verification had reached the M1 verifier; the Mobile Bindings Android/iOS jobs were in platform setup.
- Local Rust/Cargo/Gradle/Xcode validation was not run. Do not represent CI-in-progress as success. Re-read jobs and every step on the exact SHA. On failure, fetch all failing logs and remediate in one batch. When all required jobs finish successfully, create the independent AUDITOR handoff for this exact SHA.

## Preserved release controls
- PR #9 must remain DRAFT. No merge, tag, publication, rights approval, license disposition, branch-protection change or DONE transition.
- All four gates stay OPEN: `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, `NOTICE_ATTRIBUTION_GATE`.
- Retained findings: RGL-001 OPEN P1, RGL-002 OPEN P1, RGL-004 OPEN P2.
- Counters unchanged: `root_attempt_count=222`, `strategy_switch_count=36`, `infra_failure_count=3`, `same_root_failure_streak=0`; `failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001`.
- Retired M6/M7/M8 refs remain retained; `CLEANUP_DEFERRED` is not a gate.
- `background_worker=NONE`.

## Next action
Continue DEVELOPER exact-head CI recheck for `112c0c6338efe698f0ebc02c5aec544f0418abe2`. Only after exact PR/push Release and PR Mobile Bindings CI succeed may this precise SHA be handed to an independent AUDITOR. Do not audit or accept the candidate within the Developer role.
