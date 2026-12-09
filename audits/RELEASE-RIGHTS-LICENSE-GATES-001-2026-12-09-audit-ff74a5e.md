# Independent AUDITOR Report — Release Rights/License Gate Remediation — ff74a5e

- Recorded UTC: 2026-12-09T09:05:01.933Z
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: independent AUDITOR
- Candidate branch / PR: `rotator/release-pipeline-gates-20261208` / PR #9
- Base / main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact candidate SHA: `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`
- PR state at audit: OPEN / DRAFT / UNMERGED; 67 commits ahead, 0 behind; 15 paths; +6,900 / -48.
- Decision: **AUDIT_PASS_TO_REVIEWER_WITH_P2_FOLLOW_UP — P0=0, P1=0, P2=1.**
- No production code, tests, workflow, branch ref, PR state, tag, release or authorization was modified by the Auditor.

## 1. Independent live refresh

Fresh GitHub reads at audit time confirm:

- `main` HEAD: `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state` HEAD before this audit checkpoint: `03fcc3f6dce9fb8cf76f05b42edc43d48b2e05b8`.
- Candidate branch HEAD: `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`.
- PR #9 is OPEN / DRAFT / UNMERGED, base `main@8e713ab...`, head `rotator/release-pipeline-gates-20261208@ff74a5e...`; it remains the sole open PR and the sole active post-M8 remediation branch.
- The remote branch refs for M6, M7 and M8 still exist, but PRs #6, #7 and #8 are merged. These refs are historical `RETIRED_MERGED`; cleanup is deferred and is not a gate.
- No other active Milestone branch exists. No reason exists to create another branch or PR.

The currently effective governance/baseline files on `main` were re-read:
- `docs/ROTATOR_AUTOMATION_POLICY.md` blob `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`
- `AGENTS.md` blob `6c92e2aff221f6f142d807a58de44d1833a7491f`
- `docs/ROADMAP.md` blob `f253016efb6e9f028188d860b87def78e515cfff`
- `docs/PARITY_MATRIX.md` blob `27354bd84ee3c1fc9a62dee9c0d01c86593638d`
- `docs/PARITY_ACCEPTANCE.md` blob `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`

## 2. Diff and scope

The current complete PR diff contains these 15 paths:

1. `.github/workflows/release.yml`
2. `bindings/scripts/bounded_scan.py`
3. `bindings/scripts/collect-gradle-license-inventory.py`
4. `bindings/scripts/package-headers-docs.sh`
5. `bindings/scripts/release_license_copy.py`
6. `bindings/scripts/requirements-spdx-validation.txt`
7. `bindings/scripts/spdx_sbom.py`
8. `bindings/scripts/test-gradle-license-inventory.py`
9. `bindings/scripts/test-package-headers-docs.sh`
10. `bindings/scripts/test-release-authorization.py`
11. `bindings/scripts/test-release-license-copy.py`
12. `bindings/scripts/test-spdx-sbom.py`
13. `bindings/scripts/validate-release-authorization.py`
14. `docs/RELEASE_RIGHTS_INVENTORY.md`
15. `docs/ROTATOR_AUTOMATION_POLICY.md`

The previous independent Reviewer had reviewed candidate `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`. The current candidate is one commit ahead of that exact SHA (0 behind); the code delta is limited to four paths: the Gradle license collector, its synthetic tests, the release authorization validator and its synthetic tests. The other candidate paths are unchanged from the prior review. The PR's leading description was refreshed and now reports the live ff74a5e head, exact diff, current CI and current artifacts; earlier checkpoints remain labeled historical.

No Rust production crate, Go baseline, fixture corpus, KEEP entry, `PARITY_MATRIX.md` or `PARITY_ACCEPTANCE.md` path is changed by this remediation PR. The parity matrix and acceptance baseline hashes above are unchanged. The review did not identify a deleted, weakened or relabeled KEEP.

## 3. Returned findings — fresh verification

### RGL-038 — CLOSED / FIX VERIFIED — Cargo `NONE` must remain unresolved for independent APPROVED

**Location:** `bindings/scripts/validate-release-authorization.py:553-566`; `bindings/scripts/test-release-authorization.py:727-813`.

The Cargo validator now adds blank, `NOASSERTION` and `NONE` declarations to its unresolved set (line 561). Independent `APPROVED` disposition rejects any unresolved Cargo row before it can continue through the all-row Android/toolchain review ledger. A non-empty copied-license path does not convert `NONE` into a declared license.

The tests exercise `NONE` with both `NOT_FOUND` and a copied LICENSE path; separately they assert independent approval rejects `NONE` even when that path is present. The owner-accepted path remains available only with `verification_status=UNVERIFIED` and keeps the unresolved data; it is not relabeled as independent approval. This closes the returned P1 without weakening SPDX serialization or the owner-risk path.

### RGL-039 — CLOSED / FIX VERIFIED — Unix ZIP symlink and special LICENSE/NOTICE members

**Location:** `bindings/scripts/collect-gradle-license-inventory.py:908-927`; `bindings/scripts/test-gradle-license-inventory.py:333-371).

Before reading a candidate LICENSE/NOTICE member, the collector checks `ZipInfo.create_system` and Unix mode bits. For Unix-created entries, only unspecified type (0) and regular-file type are accepted. Symlinks and other special entries are not read; the archive is marked scan-truncated and the omission is recorded, which routes the component to unresolved/independent disposition rather than a fully-copied status.

Separate regression tests cover a symlink named `META-INF/LICENSE` and a symlink named `META-INF/NOTICE.txt` (including a regular LICENSE preceding the bad NOTICE). Both assert the target-string bytes are not emitted as copied license evidence and the result requires independent disposition. The regular-file positive fixture remains present. No archive scan cap or resource limit is removed. This closes the returned P1.

### RGL-040 — CLOSED / FIX VERIFIED — competing POMs and cross-cache evidence collisions fail closed

**Location:** `bindings/scripts/collect-gradle-license-inventory.py:316-435, 1158-1178`; `bindings/scripts/test-gradle-license-inventory.py:111-138, 482-577`.

POM lookup now rejects multiple competing expected POM files and ambiguous fallback POMs across cache hash variants with an explicit `POM_SCAN_INCOMPLETE` diagnostic. The conflicting expected-POM test creates separate hash-a/hash-b POMs with differing declared license metadata; the collector returns `NOASSERTION`, no POM hash, an incomplete/ambiguous source status and does not parse either POM.

License evidence aggregation detects a duplicate output evidence path whose payload bytes differ, records the conflicting path as unresolved and marks the row `_WITH_CACHE_COLLISION`. The collector regression builds two cache hash directories with different LICENSE bytes for the same mapped evidence path and verifies the unresolved item, collision status, deterministic evidence ZIP integrity and inventory review status still `OPEN_PENDING_INDEPENDENT_REVIEW`. Identical duplicate bytes do not create a false disagreement; differing payloads are no longer silently discarded. This closes the returned P2.

## 4. Previously accepted findings and retained P2

- **RGL-031 — remains CLOSED.** The shared portable-path policy rejects traversal, absolute/backslash paths, control characters, Win32 trailing-dot/space aliases, reserved device names and colon/ADS aliases. Directory enumeration is bounded and deterministic. The current code delta does not modify this logic.
- **RGL-032 — remains CLOSED.** Cargo license copying uses descriptor-rooted no-follow traversal, regular-file validation, nonblocking leaf opens, streamed per-file/aggregate byte caps, temporary-file cleanup and atomic replacement. Synthetic regressions cover symlink swaps, FIFO replacement, root symlink, opened-inode path replacement and source growth. The current code delta does not modify this logic.
- **RGL-033 — remains CLOSED.** Missing declarations, `NOASSERTION`, missing license text and invalid expressions remain unresolved for independent approval. The current validator still binds Cargo package identity to SPDX, PURLs, lock checksums, package metadata and generator diagnostics.
- **RGL-034 — remains CLOSED.** POM and archive limits are distinct; archive/member reads are bounded and scan incompleteness is surfaced. The current code retains the file-count, byte, archive-size and member-count caps.
- **RGL-035 — remains CLOSED for the reviewed invalid-expression cases.** The pinned SPDX normalizer, complete Cargo-to-SBOM identity checks and negative test with copied LICENSE for invalid `MIT/Unknown-License` remain. RGL-038 was a separate special-token gap and is now closed by the additional `NONE` handling.
- **RGL-036 — CLOSED / documentation fixed.** PR #9's leading live-status block now identifies `ff74a5e...`, the current 67-commit/15-path diff, exact-head CI and both current non-publishing bundle digests. Historical notes remain below and are labeled historical.
- **RGL-037 — OPEN / P2 / external publication prerequisite.** GitHub's branch listing reports `main.protected=false`; the detailed protection endpoint returned 403 to this integration, so rule settings could not be independently read. The required source-rights approval and license disposition files are absent from `main`. The current release validator still requires >=1 approving review, stale-review dismissal, latest-push approval and admin enforcement; the publish-only workflow fetches and validates protection and exact-source owner/reviewer records. No protection bypass or weakened check was found. This is a fail-closed external prerequisite for a future publish-only release, not a P0/P1 defect in this remediation candidate and not an Auditor authorization to publish.

## 5. Release rights, license and evidence disposition

The four top-level rights/license fields remain `CLOSED_OWNER_ACCEPTED_UNVERIFIED` by explicit owner risk acceptance:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

The owner-accepted disposition is not an independent legal, source-similarity, source-rights, fixture-origin, dependency-license or NOTICE verification. RGL-001 (upstream source rights), RGL-002 (fixture provenance/rights) and RGL-004 (build-tool license/NOTICE) remain UNVERIFIED. Android evidence remains review-only at `OPEN_PENDING_INDEPENDENT_REVIEW`: 168 resolved coordinates, 182 inventory rows, 73 copied license/NOTICE texts, 15 NOASSERTION rows, 112 modules without copied text and 128 unresolved items. Cargo inventory has 44 packages and 40 unresolved diagnostics. These unresolved rows are retained; no collector output self-approves them.

## 6. Exact-head CI verification

The workflow-run API was queried by candidate SHA and each run's returned `head_sha` was independently checked to equal `ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3`. All required runs below completed successfully.

| Workflow / event | Run | Job | Result / relevant step evidence |
|---|---:|---:|---|
| Rust Fast CI / pull_request | 48262470650 (attempt 1) | 148159534356 | SUCCESS — release panic/unsafe policy, Format, Clippy, Build, Test, M8 fixture/package verifier and dependency license/advisory checks all successful |
| Mobile Bindings CI / pull_request | 48262470741 (attempt 1) | Android 148159535103 | SUCCESS — header symbol verification, native/M8 tests, AAR build/inspection, emulator plus minified Release AAR smoke |
| Mobile Bindings CI / pull_request | 48262470741 (attempt 1) | iOS 148159535614 | SUCCESS — header verification, native/M8 tests, iOS 15 device/simulator XCFramework build, simulator ABI/client-lifecycle smoke |
| Release Core SDK / pull_request | 48262470701 (attempt 2) | Verify 148166301332 | SUCCESS — Format, Clippy, locked workspace Build/Test, M1–M8 verifiers, cargo-deny advisories/bans/licenses/sources, C header/ABI, SPDX validation, package generator, Gradle inventory tests, fail-closed authorization tests, SDK docs and SBOM |
| Release Core SDK / pull_request | 48262470701 (attempt 2) | Android 148166300713 | SUCCESS — AAR build/inspection, dependency/toolchain inventory and Gradle/Maven license evidence collection |
| Release Core SDK / pull_request | 48262470701 (attempt 2) | iOS 148166303409 | SUCCESS — iOS 15 XCFramework build/validation and tool inventory |
| Release Core SDK / pull_request | 48262470701 (attempt 2) | Freeze 148168057436 | SUCCESS — candidate bundle provenance binding, package validation and asset SHA-256 manifest |
| Release Core SDK / push | 48262459714 (attempt 1) | Verify 148159494808 | SUCCESS — Format, Clippy, workspace Build/Test, M1–M8 verifiers, cargo-deny, header/ABI, SPDX, package generator, Gradle inventory and authorization tests, docs/SBOM |
| Release Core SDK / push | 48262459714 (attempt 1) | Android 148160998220 | SUCCESS — AAR build/inspection, dependency/toolchain inventory and license evidence collection |
| Release Core SDK / push | 48262459714 (attempt 1) | iOS 148160998036 | SUCCESS — iOS 15 XCFramework build/validation and tool inventory |
| Release Core SDK / push | 48262459714 (attempt 1) | Freeze 148163303352 | SUCCESS — exact source/run binding and complete non-publishing bundle validation |

The PR Android first attempt job `148161095719` failed at its AAR build step because Maven Central returned HTTP 429 fetching `jsr305-3.0.2.pom`. A job-only retry on the unchanged exact source succeeded as `148166300713`. This is a verified external dependency rate-limit event, not a source/test defect. Historical counters remain unchanged: `root_attempt_count=228`, `strategy_switch_count=36`, `infra_failure_count=4`, `same_root_failure_streak=0`. Expected publish jobs were skipped by PR and non-tag guards; these skips are not publish authorization.

## 7. Both non-publishing candidate bundles independently inspected

Downloaded both GitHub Actions artifact ZIPs and recomputed whole-archive SHA-256 locally. In each case the recomputed digest matches GitHub's artifact digest.

| Event / run | Artifact ID | Bytes | SHA-256 |
|---|---:|---:|---|
| PR / 48262470701 | 16265021076 | 36,569,850 | `37167301124431a9ee21249fc0e69fa8e155d82d0fe6c7d7984a0dbd5481b563` |
| Branch push / 48262459714 | 16263996303 | 36,569,824 | `6e79a70d7e2ea430ee7ea26f5ef501ac5c75cb14b052818764ff29aa9843e374` |

For both bundles:
- Outer ZIP has 21 unique entries and passes ZIP integrity.
- `SHA256SUMS.txt` contains exactly 20 payload paths; its path set exactly matches the 20 non-manifest entries; all 20 payload hashes recompute correctly.
- Nested integrity passes: Android AAR (12 entries), iOS XCFramework archive (12), SDK docs archive (8), Cargo third-party notices archive (76), Android component license evidence archive (74).
- PR artifact provenance binds `source_sha=ff74a5e...`, run `48262470701`, event `pull_request`, ref `refs/pull/9/merge`, synthetic merge build SHA `34be559b814a8bb5df38a1056d501ad6cb6433c2`, workflow blob `1c294cbf992a37d56becc886c12f4ed27ad213ef` and validator blob `0b770b169cc548423f6fd458029fee0a2d8390a6`.
- Push artifact provenance binds `source_sha=ff74a5e...`, run `48262459714`, event `push`, ref `refs/heads/rotator/release-pipeline-gates-20261208`, build SHA `ff74a5e...` and the same workflow/validator blobs.
- Both provenance records say `BUILD_COMPLETE_AWAITING_OWNER_DISPOSITION`. These are immutable non-publishing workflow artifacts, not public release assets, owner authorization or proof of legal rights.

## 8. Verification limits

The Rotator execution node did not have local Cargo/Rust/Rustfmt/Gradle/Xcode toolchains; no local compile/test/Clippy execution is claimed. The exact-head GitHub CI, synthetic fixtures, emulator and simulator smoke do not establish live-upstream parity, physical-device operation, production credentials/signing, DRM behavior, production performance/RSS or redistribution rights. No public Release, tag, SDK distribution or DONE status is authorized.

## 9. Findings summary and decision

| ID | Severity | Disposition |
|---|---|---|
| RGL-038 Cargo `NONE` accepted as resolved | P1 (returned) | CLOSED / FIX VERIFIED |
| RGL-039 ZIP symlink LICENSE/NOTICE false copy | P1 (returned) | CLOSED / FIX VERIFIED |
| RGL-040 Gradle cache hash collision / competing POM ambiguity | P2 (returned) | CLOSED / FIX VERIFIED |
| RGL-036 stale PR description | P2 (retained) | CLOSED / current leading status refreshed |
| RGL-037 main branch protection absent/unverified | P2 (retained) | OPEN / external publish-only prerequisite |
| RGL-031 through RGL-035 | prior closed | Remain CLOSED on the reviewed controls |

**Final tally: P0=0, P1=0, P2=1 (RGL-037). Decision: AUDIT_PASS_TO_REVIEWER_WITH_P2_FOLLOW_UP.**

Hand off to an independent REVIEWER for a fresh decision on the exact candidate SHA, this report, exact-head CI and both non-publishing bundles. Keep PR #9 OPEN / DRAFT / UNMERGED pending that independent decision. Do not merge, tag, invoke publish-only, distribute SDK assets or mark DONE as part of this Auditor role.
