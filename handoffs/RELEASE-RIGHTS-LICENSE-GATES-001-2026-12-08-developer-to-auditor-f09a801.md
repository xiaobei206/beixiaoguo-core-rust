# Developer-to-Auditor Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Transition: **DEVELOPER → independent AUDITOR**
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT
- Base / main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact candidate branch and PR head: `f09a80131b9778493b4859e40b8c0a3bc7662e51`
- Decision: **Developer remediation batch complete; exact-head CI and both non-publishing bundles verified; fresh independent audit required.**
- Current-SHA audit finding counts: **UNASSESSED**. Do not reuse an audit of an earlier SHA.
- Merge, tag, publication and DONE authorization: **false**.

## 1. Live GitHub facts and branch classification

The current main SHA is `8e713ab94963be450059e11098081e382c3ea08a`. PR #9 is open, draft, unmerged, base `main`, head `f09a80131b9778493b4859e40b8c0a3bc7662e51`, with 19 commits ahead, 0 behind, 8 changed files, +3,346 / -29. The only open PR is #9; the only active work branch is the Release remediation branch.

Permanent refs are `main` and `rotator-state`. These retained refs are historical/retired and do not block work:
- M6 `rotator/m6-runtime-rpc-20261207` @ `c47dcfcb69d797f5c500ba37d1742d05f85f89cf`
- M7 `rotator/m7-ffi-mobile-bindings-20261207` @ `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`
- M8 `rotator/m8-full-audit-release-gates-20261208` @ `6ff165347233b5b135d9977a50781e4444526770`

The current PR diff has exactly these eight paths:
`.github/workflows/release.yml`,
`bindings/scripts/collect-gradle-license-inventory.py`,
`bindings/scripts/package-headers-docs.sh`,
`bindings/scripts/test-gradle-license-inventory.py`,
`bindings/scripts/test-package-headers-docs.sh`,
`bindings/scripts/test-release-authorization.py`,
`bindings/scripts/validate-release-authorization.py`,
`docs/RELEASE_RIGHTS_INVENTORY.md`.

## 2. Re-read policy and baselines

| Live main path | Blob SHA |
|---|---|
| `docs/ROTATOR_AUTOMATION_POLICY.md` | `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea` |
| `AGENTS.md` | `6c92e2aff221f6f142d807a58de44d1833a7491f` |
| `docs/ROADMAP.md` | `f253016efb6e9f028188d860b87def78e515cfff` |
| `docs/PARITY_MATRIX.md` | `27354bd84ee3c1fc9a62dee9c90d01c86593638d` |
| `docs/PARITY_ACCEPTANCE.md` | `03223e3330557d4bd5f27db6c3ab5c0578b57f0f` |
| `docs/GO_API_INVENTORY.md` | `58e26b15fdb83646de5e5ec8e93308cdef5e3dfc` |

The parity matrix still labels itself a Developer draft awaiting independent freeze; do not treat it as frozen parity proof.

Relevant exact candidate blob SHAs:

| Path | Blob SHA |
|---|---|
| `bindings/scripts/validate-release-authorization.py` | `8d7fbd752dcf2b673af579ab160d757e48ee1466` |
| `bindings/scripts/test-release-authorization.py` | `0dab6272ee9fb0dc917e2d7fe48c947188e99311` |
| `bindings/scripts/package-headers-docs.sh` | `1f81b435edc0dbdc18953ad78db4915c58e71ae3` |
| `bindings/scripts/test-package-headers-docs.sh` | `ef8aa20ae119b4bfad31a39879a4258a94e75bf3` |
| `bindings/scripts/collect-gradle-license-inventory.py` | `cc9f7c51b5ac4e52ed147194753f590a47229ff3` |
| `bindings/scripts/test-gradle-license-inventory.py` | `2d12ffeadaebea8f69fe2ad507ff2c26c3f87047` |
| `.github/workflows/release.yml` | `6daced485023a0609a4dd11f136376f533b6b15e` |
| `docs/RELEASE_RIGHTS_INVENTORY.md` | `8f18290c4c5e4b52f0c6f27839a5d04f21cc1580` |

## 3. Prior audit and current remediation claims

The latest prior independent audit is only for superseded SHA `f420fc73b3f79aedc832103e538c47f81a3cc67d`: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-f420fc7.md` (blob `83fa8069f83bb35fed53d5de511557a52bd47c45`). It returned to Developer with P0=0, P1=1 and P2=2:
- RGL-008 P1: stale approvals / latest-push review freshness were not mandatory in the protected-main check.
- RGL-009 P2: top-level rights Status was counted but not compared with the four gate values.
- RGL-010 P2: Cargo `license_file` and nested license/NOTICE file collection were incomplete.

Developer reviewed these remediations in current candidate sources and tests. They remain **pending independent closure**:

### RGL-008
`check_main_protection` requires `required_approving_review_count >= 1`, `dismiss_stale_reviews is True`, `require_last_push_approval is True`, and `enforce_admins.enabled is True`. Tests reject each missing and false freshness value independently, with a valid positive protection fixture. Publish-only still requires `RELEASE_POLICY_TOKEN`, fetches current main branch protection, validates it, and rechecks live main SHA during authorization.

**External limitation:** the branch-protection API read through this integration returned HTTP 403. Actual repository rules remain NOT VERIFIED; the denial proves neither presence nor absence of the settings. The workflow secret cannot be inspected by this connector. Auditor must distinguish fail-closed validator logic from actual external configuration.

### RGL-009
The validator requires a single canonical top-level Status and exactly one canonical ordered declaration for each of the four gates. Top-level OPEN/CLOSED must agree with gate values; publish validation then additionally requires every gate CLOSED. Positive canonical-closed, contradictory OPEN-summary/all-closed rows, closed-summary/open-gate and duplicate-gate tests exist.

### RGL-010
The Cargo packager honors metadata `license_file` and deterministically scans nested conventional LICENSE/NOTICE paths. Limits are depth 4, 5,000 entries, 128 files/package, 1,000,000 bytes/file, and 8,000,000 bytes/package. Path traversal and symlinks are rejected; omitted/unsafe/limit-truncated scans remain unresolved.

The synthetic packaging test covers a root LICENSE, nested NOTICE, custom nested `license_file`, a traversal path and a symlink to an outside file. It asserts expected paths in both inventory and archive and confirms the outside target is not copied.

The prior audit said RGL-005, RGL-006 and RGL-007 were technically remediated on its SHA. Independently re-check them in the complete current diff as needed; there is no current-SHA audit yet.

## 4. Exact candidate SHA CI evidence

All current runs bind to `f09a80131b9778493b4859e40b8c0a3bc7662e51`:

| Workflow | Run / attempt | Jobs |
|---|---|---|
| Rust Fast CI PR | `48128453218` / 1 | `147697787415` completed / success (17 steps) |
| Mobile Bindings CI PR | `48128453211` / 1 | Android `147699701104` success; iOS `147699701671` success |
| Release Core SDK PR | `48128453238` / 3 | exact source `147721530124`, Android `147721531235`, iOS `147721528408`, bundle `147723757391` all success; publish `147721531364` skipped by PR guard |
| Release Core SDK branch push | `48128435831` / 4 | exact source `147724639851` (27 steps), Android `147724640435` (14 steps), iOS `147724637606`, bundle freeze `147733681243` all success; publish `147724641045` skipped for non-tag push |

Step evidence includes unsafe/panic policy, Format, Clippy, workspace Build/Test, `parity-cli verify-m1` through `verify-m8`, cargo-deny advisory/ban/license/source checks, generated C header and ABI checks, package generator tests, Gradle inventory collector tests, fail-closed release-authorization tests, SDK docs/license inventory, SPDX SBOM, Android AAR build/inspection and smoke, iOS 15 XCFramework and simulator ABI/client-lifecycle smoke. No relevant current-head failed job/step remains.

Local Cargo/Rust/rustfmt/Gradle/Xcode tools are unavailable in this Rotator environment; no local command result is claimed.

## 5. Downloaded candidate bundles

Both non-publishing candidate bundles were independently downloaded. For each: ZIP integrity passes; exactly 21 entries (20 payload files + `SHA256SUMS.txt`); exactly 20 unique manifest paths equal the payload path set; all 20 SHA-256 hashes recompute successfully.

| Event | Run | Artifact | Size | GitHub digest = recomputed archive SHA-256 |
|---|---|---:|---:|---|
| PR | `48128453238` | `16201713296` | 36,591,368 bytes | `d55bab985199764250ca89a52d02faacfbdab0d460ac5aa73a9250a666c8e8cd` |
| Push | `48128435831` | `16201039969` | 36,591,369 bytes | `bf8e7892b0a6f125f1e2dc5f7f40fb63cd9ff15cbbdbf610b6b5ee7295bb9f98` |

Both metadata files bind source SHA and package version to the exact candidate SHA, report 44 Cargo packages, and retain `source_rights_status=OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`. Push provenance binds the push run/ref, exact source/build SHA, release workflow blob `6daced485023a0609a4dd11f136376f533b6b15e` and validator blob `8d7fbd752dcf2b673af579ab160d757e48ee1466`. PR provenance correctly records PR merge ref `refs/pull/9/merge` and merge build SHA `7071fff2a7908e0c87ce500ad5456fec3906d94e`.

Nested checks:
- Push XCFramework ZIP SHA `2ca7e9b0a4e34812b937f88ead257dccbf3f792a922d2dda852523c959d47934`; valid, 12 entries (5 directories + 7 files), with iOS arm64 device and arm64/x86_64 simulator slices.
- PR XCFramework ZIP SHA `0249e31ceff015285ef70f566cba55a3cdeca456829726eca0e474616cb74279`; same path set. Only inner difference is Info.plist ordering of the same two library descriptors; the other six regular files are byte-identical.
- Android AAR SHA in both: `991d57a8b83147c6289755154d127a949889870756e336ae0e52747638a423a4`; valid ZIP, 12 entries.
- SDK docs archive SHA in both: `9ac547036f05c48ee65639933836ed0cf75b71d090105bbb5bfb42af2f4fa85c`; valid ZIP, 8 entries, no inner differences.
- The 76-entry nested license archive has the same path set; its only differing member is the generated `THIRD_PARTY_LICENSES_AND_NOTICES.md`.

## 6. Cross-run variance requiring explicit Auditor assessment

Both top-level bundles have the same 20 payload paths, but only these 7 are byte-identical:
`android-component-license-files.zip`, `android-component-license-report.md`, `beixiaoguo-core-android.aar`, `beixiaoguo-core-sdk-docs.zip`, `beixiaoguo_core.h`, `cargo-license-inventory.tsv`, `ios-toolchain-inventory.txt`.

The other 13 payloads differ:
`BeixiaoguoCore.xcframework.zip`, `THIRD_PARTY_LICENSES_AND_NOTICES.md`, `THIRD_PARTY_LICENSES_AND_NOTICES.zip`, `android-component-license-inventory.tsv`, `android-component-license-summary.json`, `android-gradle-build-environment.txt`, `android-runtime-dependencies.txt`, `android-test-dependencies.txt`, `android-toolchain-inventory.txt`, `beixiaoguo-core-sbom.spdx.json`, `release-build-provenance.txt`, `release-package-metadata.json`, `rust-toolchain-inventory.txt`.

Detailed comparison:
- Android inventory identity keys `component_type, coordinate, version, scope`: all 185 match. Exactly 171 rows differ only in `source_evidence` and derived `review_key`; the other 14 rows are identical. Every other column is identical, including declared license, URLs, POM hash, metadata source, license-text status/paths, distribution scope and review status.
- The `review_key` includes `source_evidence`. Source evidence embeds full Gradle report hashes; the observed report differences are task-duration trailers only (build-environment 10s vs 7s, runtime report 9s vs 6s, test report 11s vs 7s). This causes 171 derived review-key changes without changes to component/license decisions. Auditor should assess whether this churn requires deterministic normalization.
- Stable summary values: 185 inventory rows, 171 resolved Gradle coordinates, 81 cached license/NOTICE texts copied, 18 `NOASSERTION` license declarations, 111 resolved modules without copied license/NOTICE text, 5/5 Android SDK packages found, no SDK packages missing, review status `OPEN_PENDING_INDEPENDENT_REVIEW`. The summary's input/inventory hashes and derived review-key arrays differ.
- Notice Markdown, package metadata and SPDX creation timestamp differ by four seconds: push `18:19:58Z`, PR `18:20:02Z`. The license ZIP differs only through the notice Markdown timestamp.
- Android runner inventory records Linux kernel `7.0.0-1020-azure` vs `7.0.0-1018-aws`.
- Rust inventory and build provenance correctly differ between branch-push ref and PR synthetic merge ref/build SHA.
- XCFramework outer ZIP differs because Info.plist has the same device/simulator descriptors in the opposite order.

Thus, both bundles are internally verified, but the 20-payload outputs are not bit-for-bit reproducible across PR and push runs. Auditor must decide whether this is acceptable run-scoped evidence or warrants deterministic normalization / a finding. Do not repeat earlier f420-run variance counts for this new run pair.

## 7. Rights / publication disposition

The candidate rights inventory blob is `8f18290c4c5e4b52f0c6f27839a5d04f21cc1580`. All four gates remain OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Preserve external findings:
- RGL-001 P1: upstream source reuse/redistribution rights are not established.
- RGL-002 P1: per-file provenance/authorship/redistribution rights for the complete fixture corpus remain incomplete.
- RGL-004 P2: build/toolchain and NOTICE/attribution review remains outstanding, including unresolved Android/Gradle/vendor tool items.

The generated Android evidence remains `OPEN_PENDING_INDEPENDENT_REVIEW`: 18 NOASSERTION rows and 111 resolved modules without copied license/NOTICE text are unresolved. Green CI, SPDX output, a repository MIT declaration or artifact digest is not a rights grant or legal disposition.

No exact-tag maintainer grant, independent license disposition, verified actual branch-protection setting, tag, GitHub Release or public SDK asset exists. The PR publish job was skipped by its PR guard; push publish was skipped because this is a non-tag branch push. No gate is closed. No merge, tag, release or DONE is authorized.

## 8. Auditor's required next actions

Independently re-fetch main, rotator-state, branch, PR #9 metadata/body, complete eight-file diff and exact blobs at `f09a80131b9778493b4859e40b8c0a3bc7662e51`. Re-check exact run/job/step evidence and both downloaded artifacts. Produce a fresh exact-SHA audit with P0/P1/P2 IDs, path/line, evidence, impact, reproduction and closure criteria. At minimum inspect:
1. RGL-008 freshness logic/tests and the publish-only live protection gate, without conflating 403 with actual settings.
2. RGL-009 canonical gate parsing and contradictory/duplicate tests.
3. RGL-010 license_file/nested scan, resource caps, unsafe-path behavior, incomplete-scan semantics and synthetic archive assertions.
4. Prior RGL-005/006/007 changes within the full candidate diff.
5. Archive SHA-256s, ZIP integrity, manifest exactness, all payload hashes, nested Android/iOS/docs/license artifacts and provenance.
6. The 171/185 review-key churn and all run-scoped differences; determine whether normalization/additional criteria are required.
7. Actual source/fixture rights and per-file provenance, Cargo/Gradle/Android SDK/NDK/CMake/JDK/Xcode/Swift/action licensing, NOTICE and attribution.

Write the new exact-SHA audit report and Auditor-to-next-role handoff on `rotator-state`, then re-read and verify the writes. Do not modify production code/tests in the Auditor role. The current SHA is unaudited; its P0/P1/P2 counts are not yet known.

## 9. Counters and role boundary

Historical counters are unchanged:
- `root_attempt_count=215`
- `strategy_switch_count=35`
- `infra_failure_count=3`
- `same_root_failure_streak=1`

Local Rust/Cargo/Gradle/Xcode tools remain unavailable; no local result is claimed. Retired branch cleanup remains `CLEANUP_DEFERRED` and is not a gate. `background_worker=NONE`; Rotator runs only when invoked.

**Next role: independent AUDITOR.** `merge_authorized=false`, `tag_authorized=false`, `release_authorized=false`, `done_authorized=false`.
