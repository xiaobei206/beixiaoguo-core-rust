# Independent AUDITOR Report — Release Rights and License Gates

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Audit role: independent AUDITOR
- Recorded UTC: `2026-12-08T16:58:00Z`
- Main SHA checked: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT
- Base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact candidate branch / PR head / code+docs SHA: `d9f176334dffa7699ccf828e258d785097301e71`
- Candidate diff: 8 files, +2,815 / -29; no deleted files.
- Disposition: **RETURN_TO_DEVELOPER_FOR_ONE_CONSOLIDATED_REMEDIATION_BATCH**
- Current-candidate findings: **P0 = 0; P1 = 2; P2 = 1**.
- Prior external rights blockers RGL-001/RGL-002 remain open and are not deemed remedied by this technical PR. The four release gates remain OPEN. No merge, tag, public Release, asset publication, approval, or DONE is authorized.

## Independent live facts and scope

The live `main`, `rotator-state`, candidate branch and PR were re-read. `main` remains `8e713ab94963be450059e11098081e382c3ea08a`; candidate branch and PR #9 both point to `d9f176334dffa7699ccf828e258d785097301e71`; `rotator-state` was `95c0c545369bf19ede17f34db9a25bbfae106609` before this audit write. PR #9 is the sole open PR and remains draft. PR #8 (M8), #7 (M7) and #6 (M6) are merged; their extant branch refs are retired historical refs, not additional active Milestone work. Cleanup remains deferred and is not a gate.

The candidate changes only release pipeline, packaging, license-evidence collection/tests and the release-rights inventory. It does not change Rust business crates, the parity matrix or the acceptance ledger. Baseline blobs re-read:
- `docs/ROTATOR_AUTOMATION_POLICY.md`: `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`
- `AGENTS.md`: `6c92e2aff221f6f142d807a58de44d1833a7491f`
- `docs/ROADMAP.md`: `f253016efb6e9f028188d860b87def78e515cfff`
- `PARITY_MATRIX.md`: `27354bd84ee3c1fc9a62dee9c90d01c86593638d`
- `PARITY_ACCEPTANCE.md`: `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`

The candidate's eight paths are:
1. `.github/workflows/release.yml` — blob `b6908167efc1a80c1338c25aec9ac1915694c24d`
2. `bindings/scripts/collect-gradle-license-inventory.py` — blob `cc9f7c51b5ac4e52ed147194753f590a47229ff3`
3. `bindings/scripts/package-headers-docs.sh` — blob `e6d8648b436fe181e948a5490e05b0bf21deebd8`
4. `bindings/scripts/test-gradle-license-inventory.py` — blob `2d12ffeadaebea8f69fe2ad507ff2c26c3f87047`
5. `bindings/scripts/test-package-headers-docs.sh` — blob `98922b7fa155902688e4e996539ee412b633257e`
6. `bindings/scripts/test-release-authorization.py` — blob `f633a29998bce34e3997b4bcc48c18eb439d4d7f`
7. `bindings/scripts/validate-release-authorization.py` — blob `fca4306b39fc67147b69c843b4ae6d5eb8edb381`
8. `docs/RELEASE_RIGHTS_INVENTORY.md` — blob `365f5c9da0b940b414e0df3c1a56087a91c6c73f`

No candidate diff alters existing KEEP implementation or weakens the parity matrix. Existing technical M8 acceptance is not re-opened by this release-only diff.

## Exact-head CI re-fetched from GitHub

Every listed run's `head_sha` equals `d9f176334dffa7699ccf828e258d785097301e71`. I re-fetched run metadata, job records and step conclusions:

| Workflow | Run | Required job IDs | Result |
|---|---:|---|---|
| Rust Fast CI PR | 48107785425 | 147624166471 | completed / success |
| Mobile Bindings CI PR | 48107785228 | Android 147624345957; iOS 147624346294 | both completed / success |
| Release Core SDK PR | 48107785233 | verify 147624151983; Android 147625669590; iOS 147625669665; bundle 147635288430 | all required jobs completed / success |
| Release Core SDK branch push | 48107772965 | verify 147624111977; Android 147625851962; iOS 147625852210; bundle 147631895436 | all required jobs completed / success |

The Rust Fast job passed Format, Clippy, Build, Test, M8 verifier, unsafe/panic policy and cargo-deny. Release verification passed workspace Format/Clippy/Build/Test, `parity-cli verify-m1` through `verify-m8`, cargo-deny, generated header/ABI verification, package-generator tests, Gradle inventory tests and fail-closed authorization tests. The Android job built/inspected AAR and completed emulator/minified Release consumer smoke; iOS built/inspected iOS 15 XCFramework and completed simulator ABI/client-lifecycle smoke. Release PR and push bundle assembly succeeded.

The PR publish job `147624155427` was skipped by the PR non-publishing guard; branch-push publish job `147624114378` was skipped because this was not a tag/manual publish run. These are expected skips, not failures. The main-branch `workflow_dispatch` build-candidate path and the publish-only path were not exercised on this candidate; no tag path, live branch-protection check or public publication is claimed. Local Cargo/Rust/Gradle/Xcode toolchains were unavailable; no local command results are claimed.

## Independently fetched exact-head candidate bundles

GitHub's Actions artifact API and downloaded bytes agree:

| Evidence | PR bundle | Branch-push bundle |
|---|---:|---:|
| Run | 48107785233 | 48107772965 |
| Artifact ID | 16190563266 | 16190970447 |
| Artifact state | live, not expired | live, not expired |
| Size | 36,591,365 bytes | 36,591,371 bytes |
| API SHA-256 digest | `sha256:49942e93e855c65c407c4125440c17c9503e650afb88f4e88d514effd3c90219` | `sha256:dd412219b458b366e64aa846e62b217c0b0383b906f79ea1ab70b0d634723bf5` |
| Recomputed archive SHA-256 | exact match | exact match |
| ZIP entries | 21 | 21 |
| Payload / manifest entries | 20 / 20 | 20 / 20 |
| ZIP integrity, exact payload set and recomputed payload hashes | PASS | PASS |

Both bundles have the exact source SHA `d9f176334dffa7699ccf828e258d785097301e71` and package version `candidate-d9f176334dffa7699ccf828e258d785097301e71`. Each contains the 20 required payload assets plus `SHA256SUMS.txt`; all 20 manifest hashes recompute correctly.

Cross-run comparison:
- 8 payloads are byte-identical: Android AAR, C header, SDK docs ZIP, Cargo license inventory, Android component-license archive, Android component-license report, Android toolchain inventory and iOS toolchain inventory.
- 12 payloads differ: XCFramework outer ZIP, NOTICE/attribution Markdown and ZIP, Android component-license TSV and summary JSON, three Gradle dependency reports, SPDX SBOM, build provenance, package metadata and Rust toolchain inventory.
- The XCFramework ZIPs have the same 12 ZIP entries (5 directory entries and **7 regular-file entries**); all 7 regular-file payloads are byte-identical. The prior Developer handoff called these “12 extracted files”; the corrected interpretation is 12 entries including 5 directories, not 12 regular files.
- Android inventory: 185 rows, including 171 resolved Gradle coordinates; 18 rows have `NOASSERTION` license metadata; 111 resolved modules lack copied license/NOTICE text; all 5 expected Android SDK package records were found. Generated review status remains `OPEN_PENDING_INDEPENDENT_REVIEW`.

The 12 run-scoped payload differences are explained by timestamps, event/run provenance, runner/toolchain report values and report-hash-bound Android evidence keys. The 171 changed Android rows differ in `source_evidence` and dependent `review_key`; their component coordinates and versions are stable. The two outer XCFramework ZIPs differ, while all contained file bytes are equal. This variance is acceptable for a review that is explicitly bound to one immutable artifact digest and manifest; it is not bit-for-bit reproducible across distinct workflow runs. Do not compare the two bundle hashes as though they should be equal.

## Findings

### RGL-005 — P1 — Publish path does not bind the selected build run to the Release workflow identity

**Path/lines:** `.github/workflows/release.yml:471-509`, especially 492-505.

**Evidence:** The publish-only job retrieves the selected run and verifies `id`, `event == workflow_dispatch`, completed/success, `head_branch == main`, `head_sha == source_sha`, and an unexpired artifact with name `release-candidate-bundle` plus a correctly shaped GitHub artifact digest. It never validates the run's `path` or workflow identity. GitHub's run record exposes the workflow path (the currently inspected Release run reports `.github/workflows/release.yml`), but this field is not checked. The later `release-build-provenance.txt` check is not a substitute: the provenance file is an artifact payload and its workflow/validator blob IDs are only checked for equality/shape, not cryptographically tied to the selected run's executing workflow.

**Impact:** A successful manual run from another workflow on the same `main` SHA could supply an artifact named `release-candidate-bundle` with a self-authored provenance file. If a maintainer/reviewer then approves that bundle's digest and evidence, publish-only would accept it without proving that the designated Release workflow built it. That weakens the “exact successful build run” and “publish only the previously built Release bundle” boundary.

**Reproduction:** In a test repository or synthetic workflow fixture, create a second `workflow_dispatch` workflow on `main` that uploads an artifact named `release-candidate-bundle`. Supply its successful run ID and artifact ID with the matching source SHA. The current checks only examine event/status/branch/SHA/name/expiry/digest; there is no rejection based on the selected run's `path`/workflow ID.

**Closure standard:** Require the GitHub run record to identify the exact designated workflow (at minimum `run.path == ".github/workflows/release.yml"`, preferably also the immutable workflow ID expected by the repository), and bind the artifact to that run. Add a regression test proving an otherwise matching workflow_dispatch run from any other workflow is rejected. Re-run exact-head CI and regenerate/review the candidate bundle for the new SHA.

### RGL-006 — P1 — Rights-inventory gate parser is fail-open on duplicate/conflicting status lines

**Path/lines:** `bindings/scripts/validate-release-authorization.py:420-428`; current status lines in `docs/RELEASE_RIGHTS_INVENTORY.md:4-7`; current negative-test coverage in `bindings/scripts/test-release-authorization.py:372-383`.

**Evidence:** `check_rights_inventory()` reads the entire Markdown file and for each required gate only checks whether `re.search("^<gate>:\\s*CLOSED$", MULTILINE)` finds any matching line. It does not parse one authoritative status field, require exactly one occurrence, or reject conflicting duplicate statuses. The live candidate inventory correctly records all four top-level gates as OPEN at lines 4-7, but appending a second exact `<gate>: CLOSED` line anywhere in that same document makes the check for that gate succeed while the current top-level status remains OPEN. Existing tests check that a single OPEN value is rejected, but do not test a conflicting duplicate.

**Impact:** Any stale, accidental or deliberately appended `CLOSED` line can satisfy a mandatory public-release blocker even while the current authoritative status is OPEN. This defeats the fail-closed intent of the four-gate release authorization boundary.

**Reproduction:** For one gate, use a document containing both:
```text
AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE: OPEN
...
AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE: CLOSED
```
The current implementation finds the second line and returns success for that gate. Repeat for the other gates to satisfy the loop despite contradictory current status fields.

**Closure standard:** Parse a schema-defined authoritative top-level block; require each of the four keys exactly once and require its value exactly `CLOSED`. Reject duplicate keys and conflicting/historical status declarations rather than searching the entire document. Add a regression test with OPEN + appended CLOSED for every gate and prove it fails. Also reject duplicate keys in the maintainer approval's flat parser rather than silently letting the last occurrence win. Preserve the same-main snapshot hashes and independent approval/disposition checks.

### RGL-007 — P2 — Packaging script can recursively delete unrelated paths selected as OUT_DIR

**Path/lines:** `bindings/scripts/package-headers-docs.sh:29-43`; current test only uses an isolated `mktemp` output directory in `bindings/scripts/test-package-headers-docs.sh:5-8`.

**Evidence:** The script accepts an arbitrary second-argument `OUT_DIR`, creates it, canonicalizes it, and rejects only `/` and the repository root. It then executes `rm -rf` on common child names including `headers`, `docs`, `licenses`, `meta`, plus generated filenames directly under that directory. A caller passing an existing parent such as a shared temporary/work directory can have unrelated `docs/`, `licenses/`, or `meta/` directories recursively removed. The test suite does not cover a pre-populated output parent or enforce that the output path is a fresh dedicated leaf.

**Impact:** A packaging invocation with a mistaken or externally supplied output path can delete unrelated working files. This is avoidable destructive behavior in a release helper.

**Reproduction:** Create a temporary parent with a sentinel file under `$PARENT/docs/` or `$PARENT/licenses/`; invoke the packaging script with `$PARENT` as OUT_DIR; the initial `rm -rf` removes that unrelated content before packaging.

**Closure standard:** Restrict output to a dedicated child directory under an explicitly safe root (or require/verify a fresh empty leaf with an ownership marker); never recursively clear common directories under an arbitrary caller-provided parent. Add a test proving pre-existing unrelated sibling content remains intact and unsafe parent paths are rejected.

## Retained external release gates and previous findings

- **RGL-001 P1 remains OPEN:** source/reuse and redistribution rights are still not established by this candidate. The PR creates no maintainer rights approval and no upstream rights grant.
- **RGL-002 P1 remains OPEN:** the 120-file fixture corpus still lacks complete independently verified per-file origin/authorship/redistribution evidence. The candidate does not change fixture provenance.
- **RGL-003:** the earlier structural defects (unsupported verifier command, missing package script, no complete candidate asset assembly) are substantially remediated: the current branch has the packaging script, separate non-publishing candidate assembly, Android/iOS build jobs, 20-file manifest and publish-only path. However, RGL-005 is a new P1 in the replacement workflow's artifact-run trust check; therefore the release-pipeline family is not yet accepted.
- **RGL-004 P2 remains OPEN_PENDING_INDEPENDENT_REVIEW:** the new Cargo/Gradle/Android/iOS/toolchain evidence materially improves coverage, but it is generated evidence, not licensing approval. The 18 `NOASSERTION` rows and 111 resolved modules without copied license/NOTICE text must each receive an independent evidence-based disposition/exception; Apple/Java/Gradle/SDK/NDK/CMake and NOTICE obligations still require actual review. Do not close this gate from the collector's successful tests.
- All four current gate fields in `docs/RELEASE_RIGHTS_INVENTORY.md:4-7` remain OPEN:
  - `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
  - `PM-FIXTURE-029_GLOBAL_AUDIT`
  - `resolved_build_tool_license_gate`
  - `NOTICE_ATTRIBUTION_GATE`

External configuration remains unresolved: the branch-protection API read returned 403 `Resource not accessible by integration` (this does not prove protection is absent); `RELEASE_POLICY_TOKEN` cannot be inspected through this connector; maintainer exact-tag approval and independent license disposition do not exist; repository Releases API is empty. These block any eventual publish path but do not prevent the current audit/engineering work.

## Required next action

Return to DEVELOPER for one consolidated remediation batch on the existing branch and PR #9: fix RGL-005 and RGL-006 fail-closed authorization defects; fix RGL-007 output-directory safety; add targeted synthetic regressions; preserve all four OPEN external gates and all prior counters; run every available exact-head Rust/Mobile/Release check; independently fetch all resulting job/step conclusions and rebuild/checksum the exact candidate bundle. Then submit a fresh exact-SHA handoff to AUDITOR. Do not split this into extra branches, PRs or independent work items. No self-approval, merge, tag, publication or DONE.
