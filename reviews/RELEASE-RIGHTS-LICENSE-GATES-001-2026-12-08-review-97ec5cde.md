# Independent Reviewer Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: independent REVIEWER
- Review timestamp (UTC): 2026-12-08T21:07:00Z
- Reviewed code SHA: `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`
- Main/base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: #9, OPEN / DRAFT / unmerged
- Decision: **TECHNICAL_REVIEW_ACCEPTED_WITH_P2_FOLLOW_UP; MERGE_BLOCKED_BY_EXTERNAL_RIGHTS_GATES**

## 1. Decision

The exact candidate's technical remediation is accepted for this review stage. The independent Auditor reported P0=0 and P1=0 candidate-code findings and one P2, RGL-017. RGL-014, RGL-015 and RGL-016 are closed on the exact candidate SHA. The applicable Rust, Android, iOS, release verification and immutable bundle-freeze jobs are all completed successfully on this exact SHA.

I explicitly accept RGL-017 as a tracked P2 follow-up under the policy's P2 disposition rule. It is not silently waived or marked fixed. Owner: DEVELOPER. Target: complete on the existing `rotator/release-pipeline-gates-20261208` branch and PR #9 before the release pipeline remediation is considered technically complete for a future publishable build. Required closure evidence is listed below.

**PR #9 is not approved for merge and must remain DRAFT.** This is not because old branch refs remain or because of RGL-017. It is because the retained external P1 source-rights and fixture-rights findings remain unresolved, all four canonical rights/license gates remain OPEN, the required authorization/disposition records are absent, and main branch-protection settings could not be verified. The PR-run artifact is also non-publishing evidence, not an authorized release bundle. No merge, tag, publication or DONE authorization is granted by this review.

## 2. Live refs, PR and scope recheck

Live GitHub reads at review time confirmed:

| Item | Verified value |
|---|---|
| `main` | `8e713ab94963be450059e11098081e382c3ea08a` |
| `rotator-state` before this checkpoint | `5a436fc677c588ee63257fe93d6f5d2256ffa5b2` |
| Active candidate branch | `rotator/release-pipeline-gates-20261208` |
| Candidate branch HEAD | `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd` |
| PR #9 | OPEN / DRAFT / unmerged; base `main`; head exactly `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd` |
| PR diff vs main | 28 commits ahead, 0 behind; 8 files; +3,812 / -29 |
| Other open PRs | None found |
| PR reviews / review threads / issue comments | None returned |

The eight current candidate files were re-fetched at the exact head and their blob IDs match the Auditor's report:

| Path | Blob SHA |
|---|---|
| `.github/workflows/release.yml` | `6daced485023a0609a4dd11f136376f533b6b15e` |
| `bindings/scripts/collect-gradle-license-inventory.py` | `e7f7f13522d1de6cfe525af2efd9ec4a986b476f` |
| `bindings/scripts/package-headers-docs.sh` | `ec51bd3dc35360edf4c7276d2796b911736183c5` |
| `bindings/scripts/test-gradle-license-inventory.py` | `dbc546b687347ce7efe84303bcc63807e79bda3b` |
| `bindings/scripts/test-package-headers-docs.sh` | `960f3ff35459b370586f12b377d1dc28a089853c` |
| `bindings/scripts/test-release-authorization.py` | `2d78c83169a80b1662ec026e46b7e7ea0493efdd` |
| `bindings/scripts/validate-release-authorization.py` | `5e98606b19b2c3eb730678c704dce121331a9b8a` |
| `docs/RELEASE_RIGHTS_INVENTORY.md` | `8f18290c4c5e4b52f0c6f27839a5d04f21cc1580` |

The governing main baselines were re-read: policy `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`, AGENTS `6c92e2aff221f6f142d807a58de44d1833a7491f`, ROADMAP `f253016efb6e9f028188d860b87def78e515cfff`, PARITY_MATRIX `27354bd84ee3c1fc9a62dee9c90d01c86593638d`, and PARITY_ACCEPTANCE `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`.

The retained M6/M7/M8 branch refs correspond to already-merged PRs #6, #7 and #8. They are historical/retired and do not count as active Milestone work. Their cleanup remains deferred and is not a gate. No second active Milestone branch or stacked PR was found.

## 3. Finding disposition

### Candidate-code findings

- **RGL-014 — CLOSED.** The Cargo NOTICE packager validates each complete relative path, including ancestor components, and validates the final ZIP member path. The synthetic POSIX backslash-bearing ancestor fixture asserts that the unsafe package/file is omitted and remains unresolved.
- **RGL-015 — CLOSED.** The Gradle collector and release validator share the four-field review identity `sha256(component_type\0coordinate\0version\0scope)`. A real producer-to-validator test and evidence-hash tamper test exercise the integration. The candidate artifact contains 185 unique review keys matching the producer algorithm.
- **RGL-016 — CLOSED.** Per-file, file-count and aggregate-byte omissions are counted; at most 16 path samples plus one summary are retained; partial/omitted statuses remain unresolved. Synthetic tests exercise all three output caps.
- **RGL-017 — ACCEPTED AS TRACKED P2 FOLLOW-UP; NOT FIXED.** In `collect-gradle-license-inventory.py`, the collector materializes and sorts the complete `archive.infolist()` (around lines 209–212) and continues iterating after the 24-file copy cap (around lines 234–240). The 16-sample cap bounds diagnostics, not archive size, member enumeration or scan work. A very large or hostile dependency ZIP can consume excessive runner memory/CPU or time. No traversal in the downloaded candidate artifact was observed; the concern is availability/resource bounding.

RGL-017 closure requirements for the Developer follow-up:

1. Add a justified maximum compressed archive size and maximum number of ZIP members inspected. Check archive size before opening it; enforce the member budget without materializing/sorting an unbounded complete member list.
2. Stop scanning an input archive as soon as either scan budget is reached. Record a specific truncated/incomplete status with bounded diagnostics, and keep the corresponding component unresolved. Do not claim an exact omitted-member count for uninspected members.
3. Preserve the existing 512 KiB per-file, 24-file output, 2 MiB aggregate copied-byte and 16-path-sample limits.
4. Add synthetic oversized-archive and member-count-cap tests. Cover irrelevant entries and LICENSE/NOTICE entries beyond the cap; assert the scanner stops, the component remains unresolved and diagnostics remain bounded.
5. Run applicable exact-SHA CI after the batch and hand the new SHA to an independent Auditor for re-review. Reuse the current branch and PR; do not create another branch/PR.

### Retained external findings

- **RGL-001 — P1 OPEN:** upstream Go/source reuse and redistribution rights have not been established.
- **RGL-002 — P1 OPEN:** fixture-by-fixture origin, authorship and redistribution rights have not been established.
- **RGL-004 — P2 OPEN:** build/test tooling license terms and NOTICE/attribution disposition remain unresolved.

These are separate from the candidate-code finding counts. They are not closed by CI, synthetic tests, repository MIT declaration, Git object IDs, or the technical audit. The source-rights and fixture-rights P1 findings prevent merge authorization under the current state/policy evidence.

## 4. Exact-SHA CI recheck

Fresh workflow-run records and every reported job/step summary were fetched. All applicable required jobs are completed successfully on exact head `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`:

| Workflow | Run | Job(s) | Result |
|---|---:|---|---|
| Rust Fast CI (PR) | 48155480481 | 147793532027 | success |
| Mobile Bindings CI (PR) | 48155480460 | Android 147793713214; iOS 147793712695 | both success |
| Release Core SDK (PR) | 48155480504 | verify 147793532756; Android 147794918255; iOS 147794918239; freeze 147800070453 | all success |
| Release Core SDK (push) | 48155466073 | verify 147793486081; Android 147794867130; iOS 147794867170; freeze 147800293228 | all success |

The exact-head checks include Format, Clippy, workspace build/test, parity verification M1–M8, dependency advisory/ban/license/source checks, C header/ABI validation, package generator and Gradle inventory tests, fail-closed authorization tests, SDK docs/SBOM generation, Android AAR build and emulator/minified Release smoke, iOS 15 XCFramework build and simulator ABI/client-lifecycle smoke, and immutable bundle freeze/hash verification.

The Release PR publish job 147793535491 was skipped by the PR non-publishing guard. The branch-push publish job 147793489461 was skipped by the non-tag guard. These are expected, not failures and not publication authorization. No failed step was observed on the current candidate SHA.

## 5. Candidate artifact and authorization boundary

The Auditor's independent download/byte inspection of PR artifact 16213212204 was rechecked against the live PR and freeze run records:

- 36,591,519 bytes; GitHub digest and recomputed outer SHA-256: `4096fdfa8e7c058f6cd5f1fb1274aa4f986150222768092bd055b464d25cfec0`.
- 21 ZIP entries: 20 payloads plus `SHA256SUMS.txt`; all 20 manifest hashes passed and the manifest path set equals the payload set.
- Nested AAR, XCFramework, SDK docs, Cargo notices and Android component-license evidence archives passed ZIP integrity checks.
- SPDX-2.3 contains 44 package records.
- Provenance identifies `build_event=pull_request` and `build_ref=refs/pull/9/merge`; it is non-publishing review evidence, not the required main-branch workflow-dispatch build artifact.

Outstanding evidence remains materially incomplete: 40 Cargo license scan items (libc@0.2.191) remain unresolved; Android inventory contains 185 rows, 125 unresolved review keys, 18 NOASSERTION rows and 111 resolved modules without copied license text. The Android inventory remains OPEN_PENDING_INDEPENDENT_REVIEW. These are not auto-approved by the generated bundle.

All four canonical external gates remain OPEN:

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

On `main`, `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json` are absent (404). The branch-protection endpoint returned 403 `RESOURCE_NOT_ACCESSIBLE_BY_INTEGRATION`; therefore branch protection is NOT_VERIFIED. Do not infer compliance from that failed read.

## 6. Reviewer disposition and handoff

- Candidate code review: accepted with one explicitly tracked P2 follow-up (RGL-017); candidate-code P0=0, P1=0, P2=1.
- External gate status: still `BLOCKED_ON_RIGHTS`; RGL-001/RGL-002 P1 and RGL-004 P2 remain open.
- PR #9: keep OPEN / DRAFT. No APPROVE review, merge, tag, public Release, approval record, gate closure or DONE transition is authorized.
- Next role: DEVELOPER, to implement the accepted RGL-017 follow-up on the existing branch/PR; after exact-SHA CI, hand the new candidate to an independent AUDITOR.
- Failure counters remain root_attempt_count=216, strategy_switch_count=35, infra_failure_count=3, same_root_failure_streak=0. No counter was reset or incremented.
- Local Rust/Cargo/Gradle/Xcode execution was not performed or claimed; the verification evidence cited here is GitHub Actions plus the Auditor's artifact-byte inspection.
- Retired M6/M7/M8 branch cleanup remains `CLEANUP_DEFERRED`, not a prerequisite. No background worker or persistent loop was started.
