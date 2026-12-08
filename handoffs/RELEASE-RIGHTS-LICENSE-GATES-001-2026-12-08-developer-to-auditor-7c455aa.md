# Final Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001 — 7c455aa

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role transition: DEVELOPER → independent AUDITOR
- Recorded at: 2026-12-08T22:59:30Z
- Main/base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Active branch: `rotator/release-pipeline-gates-20261208`
- PR #9: OPEN / DRAFT / unmerged; base `main`; mergeable reported true but not authorized to merge
- Exact candidate code SHA: `7c455aa750d55b6a0a2a3015892d30716c5a45d6`
- Compare against main: 37 commits ahead, 0 behind, 8 changed paths. No second active release branch or PR was created.
- Current branch head, PR head and every recorded current-head workflow `head_sha` match the exact candidate above.

## Developer remediation batch

The single candidate retains the RGL-017 limits and implements the RGL-018/019/020 remediation batch in:
- `bindings/scripts/collect-gradle-license-inventory.py` blob `c13a1aa56df47d9570aabcc0bc92dae38f35fb7d`
- `bindings/scripts/test-gradle-license-inventory.py` blob `99ccafe08eac0c40ec72e456ac6b70e4050d8b63`

Implemented behavior:
- RGL-017 retained: 128 MiB compressed bytes/archive, 512 MiB/component, bounded ZIP central-directory preflight and 4,096 ZIP members/component.
- RGL-018: candidate ZIP members are opened as streams and read in chunks no larger than 64 KiB; actual decompressed bytes are capped at 512 KiB + 1, checked against declared size after EOF, and EOF read verifies CRC. A forged zero-size member is still streamed and bounded.
- RGL-019: candidate LICENSE/NOTICE read failures produce bounded omission diagnostics and incomplete scan status; encrypted, malformed, and codec failures include `zlib.error` and `lzma.LZMAError`. A failed member stops further candidate-member scanning in that archive.
- RGL-020: unbounded recursive global archive-path list was removed. The deterministic depth-first cache traversal bounds total directory entries at 16,384 and archive paths at 256/component; each directory listing is bounded before sort. Enumeration/cap errors fail closed.
- Retained limits: 512 KiB/file, 2 MiB aggregate copied license text/component, 24 copied files/component, 16 diagnostic samples. The new and retained tests were not removed or weakened.
- Regression coverage includes forged ZIP size metadata with an 8 MiB expansion payload, an encrypted NOTICE after a readable LICENSE, corrupt DEFLATE LICENSE, and archive-path count overflow. The exact-head Release verifier reports 16 collector tests passed.

## Exact-head CI — all required jobs completed successfully

Every run below was re-fetched from GitHub and has `head_sha=7c455aa750d55b6a0a2a3015892d30716c5a45d6`.

| Workflow | Run / job | Result |
|---|---|---|
| Rust Fast CI (PR) | `48180736801` / `147882680264` | completed / success |
| Release Core SDK (PR) verify | `48180736837` / `147882680418` | completed / success |
| Release Core SDK (PR) iOS | `48180736837` / `147884094965` | completed / success; iOS 15 device + simulator XCFramework build and Apple toolchain inventory |
| Release Core SDK (PR) Android | `48180736837` / `147884095057` | completed / success; AAR build/inspection and Gradle dependency/license evidence |
| Release Core SDK (PR) freeze | `48180736837` / `147886328366` | completed / success; immutable candidate bundle bound to source/build run and hash-validated |
| Mobile Bindings CI (PR) iOS | `48180736866` / `147883206514` | completed / success; iOS 15 XCFramework, C header, native/M8 fixture tests and simulator ABI/client-lifecycle smoke |
| Mobile Bindings CI (PR) Android | `48180736866` / `147883207647` | completed / success; AAR and emulator library + minified Release AAR consumer smoke |
| Release Core SDK (branch push) verify | `48180728513` / `147882653410` | completed / success |
| Release Core SDK (branch push) iOS | `48180728513` / `147884041753` | completed / success |
| Release Core SDK (branch push) Android | `48180728513` / `147884041795` | completed / success; AAR and Gradle evidence |
| Release Core SDK (branch push) freeze | `48180728513` / `147886179824` | completed / success |

The PR and branch-push verify jobs passed Format, Clippy, locked workspace build/test, M1–M8 parity verifiers, dependency advisories/bans/licenses/sources, generated C header/ABI, package-generator tests, Gradle collector tests, fail-closed release authorization tests, SDK docs, Cargo license inventory and SPDX SBOM. No current-candidate failed job or step was observed.

Publish-only jobs `147882682975` (PR) and `147882655771` (non-tag branch push) were skipped by their explicit non-publishing guards. These are expected skips, not release authorization or publication evidence.

## Frozen PR-run candidate bundle

- Artifact: `release-candidate-bundle`, artifact ID `16227361082`
- Run: Release Core SDK PR run `48180736837`
- Size: 36,570,416 bytes
- GitHub digest: `sha256:9cbd95463b2236dda98300e58c5cd2a87dc0e2a18c33fe5f9a25a84ef7086237`
- Downloaded bytes independently re-hashed in this node: same SHA-256.
- Outer ZIP integrity: PASS; 21 unique entries = 20 payload files + `SHA256SUMS.txt`.
- Manifest: 20 unique payload paths; exact path-set match; all 20 payload SHA-256 values pass.
- Nested ZIP integrity: XCFramework archive (12 entries), third-party licenses/notices (76), Android component license evidence (74), AAR (12), SDK docs (8) all pass.
- Provenance binds `source_sha=7c455aa750d55b6a0a2a3015892d30716c5a45d6`, build run `48180736837`, and event `pull_request` / ref `refs/pull/9/merge`. This is non-publishing PR evidence, not a main-branch build-candidate authorization.
- Package metadata: 44 Cargo packages; 73 copied Cargo license files; 40 unresolved Cargo scan items; source rights status `OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`. The unresolved items remain independent-review obligations.

## Independent audit instructions

Audit this exact SHA and complete eight-file PR diff, not a superseded checkpoint. Review RGL-018/019/020 and verify prior retained RGL controls, RGL-017 bounds, ZIP central-directory preflight, bounded traversal, error classification, archive CRC/declared-vs-streamed size semantics, failure-path completeness, resource ceilings, deterministic inventory identity, evidence omissions, generated asset provenance and complete publication authorization boundary. Re-check the exact-head run/job/step evidence and the frozen PR artifact above. Inspect all KEEP obligations and relevant baseline/acceptance files.

Produce an independent report with P0/P1/P2 IDs, severity, path/line, evidence, impact, reproduction and closure criteria. Do not modify production code/tests and do not merge. Any P0/P1 returns as one remediation batch to DEVELOPER; after fix, new SHA requires fresh exact-head CI and re-audit.

## Rights, release and environment constraints

All four external gates remain OPEN / NOT APPROVED:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

RGL-001 upstream redistribution/source rights, RGL-002 fixture provenance and RGL-004 build-tool licensing/NOTICE disposition remain unresolved. `main` still has no `docs/RELEASE_RIGHTS_APPROVAL.md` or `docs/RELEASE_LICENSE_DISPOSITION.json`. Do not merge, create a tag, publish assets or mark DONE. Keep PR #9 DRAFT until independent technical audit and separate genuine rights/license authorization are satisfied.

Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this node; no local commands are claimed. All evidence above is GitHub Actions exact-SHA CI or downloaded artifact inspection. Historical merged M6/M7/M8 branch refs remain `CLEANUP_DEFERRED`, not a gate. No background worker was started.

## Counters and next role

Preserve counters unchanged: `root_attempt_count=218`, `strategy_switch_count=36`, `infra_failure_count=3`, `same_root_failure_streak=0`. The previous superseded-candidate fixture failure RCA remains one engineering root cause; no failure was observed on this final exact candidate.

- `next_role: AUDITOR`
- `next_task`: independently audit exact SHA `7c455aa750d55b6a0a2a3015892d30716c5a45d6` on PR #9 using this handoff, current live refs, complete diff, exact CI and PR-run artifact. Keep every rights/license gate OPEN and make no merge/tag/publication/DONE decision.
