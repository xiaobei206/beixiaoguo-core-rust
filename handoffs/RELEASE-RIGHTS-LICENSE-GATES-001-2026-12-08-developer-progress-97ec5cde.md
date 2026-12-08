# Developer progress handoff — RELEASE-RIGHTS-LICENSE-GATES-001

Recorded UTC: 2026-12-08T20:41:46.925Z

## Ownership and current GitHub facts

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Current role: DEVELOPER
- Next role: DEVELOPER (do not hand to AUDITOR until the exact candidate's remaining required CI jobs complete successfully)
- Base: `main` @ `8e713ab94963be450059e11098081e382c3ea08a`
- Active branch: `rotator/release-pipeline-gates-20261208`
- Candidate code SHA: `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`
- PR: #9, OPEN / DRAFT, base `8e713ab94963be450059e11098081e382c3ea08a`, head `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`
- PR scope remains 8 files (the same existing PR); no additional branch or PR was created.
- The previous independent audit report is `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-9977ed.md`, SHA `52edd1bbcc43e02940c914a4b0b388fec9112476`. That audit reviewed `9977ed38736cd5e0aa8b56167c6317fc0f6204bc`, not the current candidate. It returned RGL-014 / RGL-015 / RGL-016 to DEVELOPER and must not be treated as approval of this new SHA.

## One remediation batch now on the existing branch

The six modified implementation/test paths in the existing eight-file PR are:

1. `bindings/scripts/package-headers-docs.sh`
2. `bindings/scripts/collect-gradle-license-inventory.py`
3. `bindings/scripts/validate-release-authorization.py`
4. `bindings/scripts/test-package-headers-docs.sh`
5. `bindings/scripts/test-gradle-license-inventory.py`
6. `bindings/scripts/test-release-authorization.py`

The remaining two PR paths, `.github/workflows/release.yml` and `docs/RELEASE_RIGHTS_INVENTORY.md`, remain part of the existing candidate and were not removed or replaced.

### RGL-014 — portable Cargo license/NOTICE archive paths

- Added canonical relative-path validation rejecting empty, absolute, drive-prefixed, control-character, dot/dot-dot, empty path components, noncanonical paths, and backslashes.
- Validate the full relative directory path before descending and the complete file path before copying conventional LICENSE/NOTICE entries.
- Revalidate the final ZIP member path at emission and constrain final Cargo entries to the intended `licenses/` root.
- Unsafe skipped paths remain visible in unresolved package metadata; directory traversal is pruned.
- Added a synthetic package with an ancestor directory containing literal backslash/dot-dot segments and a NOTICE file. Existing symlink and depth-boundary fixtures remain.

### RGL-015 — stable producer/validator review identity

- Validator `RECORD_KEY_FIELDS` now matches the Gradle producer's four-field identity: `component_type`, `coordinate`, `version`, `scope`.
- `source_evidence` remains in the evidence inventory and is independently bound by the complete inventory file SHA-256 recorded by the release disposition.
- Added a cross-tool test that runs the real Gradle inventory producer, parses its output with the real release validator, confirms producer/consumer keys agree, changes provenance alone without changing the key, and verifies the changed inventory bytes fail the evidence-hash check.

### RGL-016 — bounded cap omissions remain explicit

- The Gradle collector still enforces the unchanged bounds: 512 KiB per file, 24 files per component, and 2 MiB total per component.
- Files omitted by per-file, file-count, or aggregate-byte limits now increment explicit reason counts and retain up to 16 full path/reason samples plus a bounded summary. The omission diagnostics themselves therefore do not grow without bound.
- Partial and fully omitted license/NOTICE evidence receive distinct non-success statuses and remain unresolved for independent disposition.
- Added regression tests for an oversized NOTICE after a copied LICENSE, the 25th+ license candidate, and aggregate-byte exhaustion; the file-count fixture also verifies bounded samples and total omission count.

No KEEP item, configured resource limit, or fail-closed authorization condition was lowered.

## Exact-candidate CI evidence

Every run below has `head_sha=97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`:

| Workflow | Run | Job | Current result |
|---|---:|---:|---|
| Rust Fast CI (pull request) | 48155480481 | 147793532027 — Format, Clippy, Build, Test and License | SUCCESS |
| Release Core SDK (pull request) | 48155480504 | 147793532756 — Exact-source checks, parity, headers, docs and SBOM | SUCCESS |
| Release Core SDK (pull request) | 48155480504 | 147793535491 — Publish | SKIPPED by pull-request guard (expected) |
| Release Core SDK (pull request) | 48155480504 | 147794918255 — Build Android AAR | IN_PROGRESS; at resolved Android dependency/tool-version recording after AAR build step |
| Release Core SDK (pull request) | 48155480504 | 147794918239 — Build iOS 15 XCFramework | QUEUED |
| Mobile Bindings CI (pull request) | 48155480460 | 147793712695 — iOS 15 XCFramework and simulator lifecycle smoke | IN_PROGRESS; XCFramework build passed, simulator ABI/client lifecycle smoke active |
| Mobile Bindings CI (pull request) | 48155480460 | 147793713214 — Android AAR and emulator smoke | IN_PROGRESS; AAR build passed, emulator/library/minified AAR smoke active |
| Release Core SDK (push) | 48155466073 | 147793486081 — Exact-source checks, parity, headers, docs and SBOM | SUCCESS |
| Release Core SDK (push) | 48155466073 | 147794867130 — Build Android AAR | IN_PROGRESS |
| Release Core SDK (push) | 48155466073 | 147794867170 — Build iOS 15 XCFramework | QUEUED |
| Release Core SDK (push) | 48155466073 | 147793489461 — Publish | SKIPPED by non-tag guard (expected) |

The successful Release Core SDK verification job includes:
- Build workspace and test workspace: SUCCESS.
- M1 through M8 parity verification: SUCCESS.
- Dependency advisory, ban, license and source checks: SUCCESS.
- Generated C header / ABI checks: SUCCESS.
- Release package generator test: SUCCESS, including the synthetic nested license/NOTICE fixture.
- Gradle inventory tests: 9 tests, all OK; includes the per-file, file-count, aggregate-byte, bounded omission-summary, and unsafe ZIP path cases.
- Fail-closed release authorization tests: 29 tests, all OK; includes `test_real_collector_inventory_is_accepted_by_release_validator`.
- SDK docs, Cargo license inventory and SPDX SBOM generation: SUCCESS.
- Uploaded metadata artifact: ID `16214075061`, SHA-256 `761276af428ce8f2be5ffbd031207e5a6ab4fc02ff35e281b3ba644d72ba0732`.

Inspection of that exact-SHA metadata artifact:
- Source SHA: `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`.
- Cargo package count: 44.
- Copied package license files: 73.
- Unresolved Cargo items: 40.
- SPDX 2.3 package count: 44.
- Third-party LICENSE/NOTICE ZIP: 76 entries, 0 unsafe/nonportable member paths observed.
- `source_rights_status`: `OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`.
- This is the `release-metadata` artifact, not a claim that all platform assets or the complete final release bundle have been verified.

An earlier exact-SHA run at `4f81f9baf33a2903ded616d5c2f35ea2033c4587` failed the release authorization test because a synthetic fixture phrase was interpreted as a placeholder. The fixture wording was corrected at `7e29d11068acd1d187107e90f5f000e790cf13d1`; the current SHA's 29-test release authorization suite passed. This was an ordinary test failure, not an infrastructure failure. The subsequent bounded-cap diagnostics change is included in the current `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd` candidate.

## Rights and release boundaries remain OPEN

All remain OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

The candidate metadata explicitly reports `OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`. No source-rights approval, license disposition, NOTICE approval, or third-party permission was created. No merge, tag, release, or publication was performed. PR publish jobs were skipped by their intended guards.

Retired M6/M7/M8 branch refs remain historical refs; `CLEANUP_DEFERRED_FOR_RETIRED_M6_M7_M8_REFS_NOT_A_GATE`. No branch deletion is needed to proceed.

Local toolchain results are not claimed. Verification evidence above is from the exact-SHA GitHub Actions runs.

## Next action

Continue as DEVELOPER by polling the four exact-SHA workflows above. Fetch every job/step conclusion and logs for any failures. Once the Release Core SDK PR platform build jobs and the applicable Mobile Bindings CI jobs finish successfully on exactly `97ec5cdeaeabdd11b6ea859af8c01cd48ebc2fbd`, recheck PR #9 head/base/state, then write the actual developer-to-AUDITOR handoff and state checkpoint. If any job fails, collect every failed step/log, batch-fix on this same branch and PR, and rerun exact-SHA CI. Do not self-audit, merge, tag, publish, close any rights gate, or mark DONE.
