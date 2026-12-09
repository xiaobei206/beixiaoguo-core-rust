# Independent AUDITOR Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Recorded UTC: 2026-12-09T04:08:00Z
- Role: independent AUDITOR
- Base: `main` at `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate: `rotator/release-pipeline-gates-20261208` at `775f70598db88c1ca869bd033ac11e129fdd1a13`
- PR: #9, OPEN / DRAFT / UNMERGED; base SHA matches `main`; head SHA matches the candidate
- Prior reviewed candidate: `101fe89845d910382e44676607468da5964fe60e` (the independent Reviewer returned RGL-030)

## 1. Executive decision

- P0: **0**
- P1: **0**
- P2: **2** (RGL-031, RGL-032)
- Decision: **TECHNICAL P0/P1 PASS; send to independent REVIEWER for P2 disposition.**
- RGL-028, RGL-029 and RGL-030 are closed for the previously reported attack cases on this exact candidate. RGL-026 and RGL-027 remain closed.
- This is not Release approval. Keep PR #9 OPEN / DRAFT and all external rights/license gates OPEN. No merge, tag, publication, approval creation or DONE transition is authorized.

The live branch inventory contains only the permanent `main` and `rotator-state` refs plus one current release-remediation branch. The M6, M7 and M8 merged refs are historical/retired; cleanup remains deferred and is not a gate. PR #9 is the only open PR. No new branch or PR was created.

## 2. Scope and baselines

The full PR diff was re-fetched against the live base. It contains 12 paths, 5,675 additions and 29 deletions:

- `.github/workflows/release.yml`
- `bindings/scripts/bounded_scan.py`
- `bindings/scripts/collect-gradle-license-inventory.py`
- `bindings/scripts/package-headers-docs.sh`
- `bindings/scripts/requirements-spdx-validation.txt`
- `bindings/scripts/spdx_sbom.py`
- `bindings/scripts/test-gradle-license-inventory.py`
- `bindings/scripts/test-package-headers-docs.sh`
- `bindings/scripts/test-release-authorization.py`
- `bindings/scripts/test-spdx-sbom.py`
- `bindings/scripts/validate-release-authorization.py`
- `docs/RELEASE_RIGHTS_INVENTORY.md`

No Rust production crate, Go source, KEEP entry, fixture, `docs/PARITY_MATRIX.md` or `docs/PARITY_ACCEPTANCE.md` is changed by this PR. The current `main` baseline blobs re-read for this audit are:

- `docs/ROTATOR_AUTOMATION_POLICY.md`: `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`
- `AGENTS.md`: `6c92e2aff221f6f142d807a58de44d1833a7491f`
- `docs/ROADMAP.md`: `f253016efb6e9f028188d860b87def78e515cfff`
- `docs/PARITY_MATRIX.md`: `27354bd84ee3c1fc9a62dee9c0d01c86593638d`
- `docs/PARITY_ACCEPTANCE.md`: `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`
- `docs/RELEASE_RIGHTS_INVENTORY.md` on the candidate: `edbed85a8a539a0e261c89db2c049d3b5f0bbbc8`

The historical audit chain for RGL-011 through RGL-025 was re-read. The later exact-candidate audits record the relevant fixes: RGL-011–013, RGL-014–016, RGL-017–020, and RGL-021–025. The 7a140e1 audit explicitly rechecked RGL-011 through RGL-025 on its candidate. The present diff was checked for regressions to the portable path validator, streamed ZIP reads, archive/entry/byte limits, incomplete-evidence accounting, stable four-field Gradle review identity, POM entry/depth/count limits, SPDX parsing/identifier validation, fail-closed authorization and exact artifact binding. No prior RGL-011–025 control was observed to be removed or weakened in the current candidate.

## 3. Prior finding disposition on 775f705

### RGL-026 — CLOSED

The shared portable-path validator rejects Windows trailing dots/spaces, invalid Win32 characters, DOS device aliases and normalized empty/dot/dot-dot components. The final joined outer ZIP member name is validated after prefix composition. The earlier RGL-026 Gradle joined-path attack is covered by the retained synthetic tests.

### RGL-027 — CLOSED

The Cargo nested scan checks symlink entries before directory descent, marks evidence incomplete and records capped omission details. The earlier external NOTICE-under-symlink regression remains in the test suite.

### RGL-028 — CLOSED

The explicit Cargo `license_file` path is now passed through the same portable component validator as nested archive paths. The resolved candidate, output-relative destination and final joined ZIP name are checked. Unsafe explicit paths are omitted from copied evidence and remain unresolved. Synthetic tests cover repeated `.. ` components, nested Win32 alias directories and unsafe joined destination names. No Windows-host extraction run was independently performed; the current evidence is the path-normalization regression suite and exact CI.

### RGL-029 — CLOSED

`iter_cached_archive_paths` now exposes symlink archive/directory omissions; the collector marks the result incomplete, retains a bounded count/sample and emits an explicit unknown-uninspected-evidence diagnostic. The test includes ordinary archive evidence and distinct evidence behind symlinked files/directories.

### RGL-030 — CLOSED for the reported coordinate-ancestor cases

`open_coordinate_cache_directory` opens the canonical cache root and each Maven group/artifact/version component with directory descriptors and `O_NOFOLLOW`; symlinked group, artifact or version ancestors fail closed. POM and cached archive file content is opened relative to the verified version descriptor via `open_regular_file_beneath`, with no-follow component checks and `fstat` regular-file validation. The current tests cover all three coordinate ancestor positions and a parent-POM lookup behind a symlinked group ancestor. They assert external POM parsing and archive opening do not occur and external license/NOTICE bytes are not copied. RGL-030 is therefore closed for the static ancestor-symlink and parent-inheritance reproduction previously returned by the Reviewer.

## 4. Current findings

### RGL-031 — P2 — Gradle POM ingestion has no per-file byte ceiling and can block on a raced special file

**Locations**

- `bindings/scripts/collect-gradle-license-inventory.py:35-46` — POM scan limits
- `bindings/scripts/collect-gradle-license-inventory.py:228-279` — `open_regular_file_beneath`
- `bindings/scripts/collect-gradle-license-inventory.py:296-377` — POM discovery
- `bindings/scripts/collect-gradle-license-inventory.py:380-403` — POM hashing and XML parsing

**Evidence**

The collector limits POM scan depth, entry count and POM count, but defines no maximum POM file size or total POM bytes. `open_regular_file_beneath` verifies the leaf is a regular file before opening it, then calls `fstat`, but its `file_flags` are `O_RDONLY | O_NOFOLLOW | O_CLOEXEC` and omit `O_NONBLOCK`. A concurrent replacement between the no-follow `stat` and `os.open` can substitute a FIFO; a read-only FIFO open can block before the later `fstat` rejects the non-regular file. `pom_license_metadata` hashes the full file and passes the same handle to `ET.parse` without a byte ceiling.

**Impact**

A single oversized POM can consume unbounded read/parse time and memory despite the directory-entry/depth/count caps. A raced regular-file-to-FIFO replacement can stall the Release inventory job. The candidate's resource-bound claim is incomplete for POM inputs.

**Reproduction**

Place one very large regular `*.pom` file in an otherwise valid coordinate cache; it remains under the POM count/depth/entry limits and is hashed and parsed without a byte limit. For the race case, replace the leaf with a FIFO after the `follow_symlinks=False` stat but before `os.open`; because the open is blocking, the subsequent `fstat` is never reached until a writer appears.

**Required closure**

Add an explicit maximum POM byte size and check `fstat` on the opened descriptor before hashing or parsing; on overflow return `NOASSERTION` with `POM_SCAN_INCOMPLETE` and a bounded omission. Add `O_NONBLOCK` to the leaf open flags, retain the post-open regular-file check, and ensure the descriptor is closed on every error path. Add regressions for an oversized/sparse POM and a deterministic special-file replacement race. Preserve current parent-POM inheritance and RGL-030 no-follow tests.

### RGL-032 — P2 — Cargo license path validation is not bound to the later file copy

**Locations**

- `bindings/scripts/package-headers-docs.sh:198-224` — `safe_declared_license_path`
- `bindings/scripts/package-headers-docs.sh:277-360` — nested candidate discovery and path resolution
- `bindings/scripts/package-headers-docs.sh:426-435` — later size check and `shutil.copyfile`

**Evidence**

The explicit manifest `license_file` and nested scan paths are checked for symlinks, resolved and checked for containment, then stored as `Path` objects for later copying. The copy loop performs a separate `source_path.stat()` and subsequently calls `shutil.copyfile(source_path, target)`. Neither the containment validation nor the size check is tied to the file descriptor used by the actual copy. A concurrent mutation after validation can replace the source leaf or an ancestor with a symlink to a path outside the package root; a replacement with a larger file can also invalidate the earlier size/copy-budget calculation.

**Impact**

A cache-mutating build process can race the scan/copy window and cause external bytes to be placed in the third-party license/NOTICE evidence ZIP, or bypass the copy byte cap. This is a TOCTOU gap in the Cargo evidence boundary; static symlink fixtures do not exercise it.

**Reproduction**

Use a deterministic test hook or monkeypatch immediately after the path has passed `resolve(strict=True)`/containment and the size check but before `shutil.copyfile`. Replace the candidate with a symlink to an external sentinel file (and in a second case a larger file). The path-based copy reopens the path, so the replacement can be read and copied despite the earlier validation.

**Required closure**

Anchor the package root with a directory descriptor; walk each relative component with no-follow descriptor operations; open the leaf once with no-follow/nonblocking flags; `fstat` that same handle; and stream bytes from that handle into the destination while enforcing per-file and aggregate byte caps on bytes actually copied. Do not use a previously validated `Path` for the untrusted source read. Add deterministic replacement tests proving outside bytes are never copied and byte limits cannot be raced. Preserve the current static symlink, depth, portable-path and output ZIP tests.

**Finding counts:** P0=0, P1=0, P2=2. No production code or tests were modified by the AUDITOR.

## 5. Exact-head CI

Live Actions runs were queried by exact `head_sha=775f70598db88c1ca869bd033ac11e129fdd1a13`. Four runs were present and completed successfully:

| Workflow | Run | Key jobs and conclusion |
|---|---:|---|
| Rust Fast CI (PR) | `48220775107` | `148020079346` success; panic/unsafe policy, Format, Clippy, Build, Test, M8 verifier, dependency license/advisory steps success |
| Release Core SDK (PR) | `48220775104` | verify `148020078862`, Android `148021325291`, iOS `148021325287`, freeze `148023283293` all success; publish guard `148020081272` skipped as expected for a PR |
| Mobile Bindings CI (PR) | `48220775164` | Android `148020200539`, iOS `148020201038` all success; native/fixture contracts, AAR build/emulator smoke, XCFramework/iOS simulator smoke and upload steps success |
| Release Core SDK (branch push) | `48220766957` | verify `148020048398`, Android `148021042047`, iOS `148021042142`, freeze `148022929056` all success; publish guard `148020050265` skipped as expected for a non-tag push |

All 11 relevant workflow jobs had their step summaries fetched; no failed or cancelled step was found. The expected non-publish skips are not failures. The exact candidate's required checks are therefore green. The local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this execution environment; no local build/test command is claimed.

## 6. Independent candidate bundle verification

Both non-publishing workflow artifacts were downloaded afresh and inspected locally:

| Artifact | ID | Bytes | Recomputed outer SHA-256 |
|---|---:|---:|---|
| PR candidate | `16245652037` | `36,569,856` | `519638f0305f4ea9fa39faf923486d576d2067f4591d61a09e0dc95103755c7e` |
| Branch-push candidate | `16245985697` | `36,569,841` | `f61691b74074370ec6237a13d7979eaa04b5553d362cb6285cbbd951b2efecb8` |

Each outer archive has 21 entries, no duplicate names, one `SHA256SUMS.txt` manifest listing exactly 20 payloads, 20/20 independently recomputed payload hashes pass, and ZIP CRC/integrity checks pass. Nested archive integrity/count checks pass: Android AAR 12 entries; XCFramework archive 12; SDK docs 8; Cargo NOTICE archive 76; Android/Gradle license archive 74. AAR JNI libraries include `arm64-v8a` and `x86_64`; the XCFramework metadata declares iOS device `arm64` and simulator `arm64`/`x86_64` slices.

Both provenance files bind `source_sha=775f70598db88c1ca869bd033ac11e129fdd1a13` to the corresponding PR or branch-push run and explicitly remain `BUILD_COMPLETE_AWAITING_INDEPENDENT_REVIEW`; neither artifact is publishable. The SPDX document is SPDX-2.3 with 44 packages. The generated inventory remains explicitly unresolved: Cargo reports 40 unresolved items; Gradle records 168 coordinates, 182 rows, 73 copied license/NOTICE texts, 15 NOASSERTION rows, 112 resolved modules without copied license text, and 128 unresolved items; Android SDK package evidence is 5/5. These are inventory facts, not legal dispositions or permission to redistribute.

## 7. External rights, branch protection and publication gates

The current `main` ref still reports `protected=false` and `protection.enabled=false`; the separate protection detail endpoint returns 403 to this integration. `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json` remain absent on `main` (404). All four gates remain OPEN:

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Retained external findings RGL-001 (upstream source/reuse rights), RGL-002 (fixture origin/authorship/redistribution rights) and RGL-004 (build-tool license/NOTICE disposition) remain open. The technical audit cannot create grants, approvals or legal dispositions. No merge, tag, Release, publication, approval-file creation, branch protection change or DONE transition is authorized.

## 8. Handoff

Next role: **independent REVIEWER**. The Reviewer must independently refresh `main`, `rotator-state`, PR #9 full diff/head/base, exact-SHA Actions and artifact evidence; re-read this report and all KEEP/external gates; then explicitly accept or return RGL-031/RGL-032 with owners, target and validation criteria. If either P2 requires remediation, return one batch to DEVELOPER on this same branch/PR. Even a technical Reviewer PASS cannot merge while the four external gates remain OPEN and branch protection remains disabled.

Monotonic counters were preserved: `root_attempt_count=222`, `strategy_switch_count=36`, `infra_failure_count=3`, `same_root_failure_streak=0`, `failure_group_id=RELEASE-RIGHTS-LICENSE-GATES-001`. No infrastructure failure was counted. No background worker was started.