# Developer → Independent Auditor handoff

**Work item:** `RELEASE-RIGHTS-LICENSE-GATES-001`  
**Role transition:** DEVELOPER → AUDITOR  
**Decision:** `READY_FOR_INDEPENDENT_AUDIT`  
**Recorded:** 2026-12-08

## Exact candidate identity

| Field | Verified value |
|---|---|
| Repository | `xiaobei206/beixiaoguo-core-rust` |
| Main baseline | `8e713ab94963be450059e11098081e382c3ea08a` |
| Candidate branch | `rotator/release-pipeline-gates-20261208` |
| PR | [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT / unmerged |
| PR base SHA | `8e713ab94963be450059e11098081e382c3ea08a` |
| Candidate head SHA | `2119ab5657eaee968cb2a77b18b4b11a568069c4` |
| Compare | 39 commits ahead, 0 behind; 10 changed paths (+4,770 / -29) |
| Candidate remediation commits | `837148e4de5c0dfe189c512f4e58df7dc63a8cee` then `2119ab5657eaee968cb2a77b18b4b11a568069c4` |
| Previous audit reviewed SHA | `7c455aa750d55b6a0a2a3015892d30716c5a45d6` |
| Previous audit report | `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-7c455aa.md` |
| Previous audit report blob | `4a64c508d298704dec474e7a527872c685da0132` |

Only the existing post-M8 branch and PR were used. No additional branch, stacked PR, internal slice, force-push, merge, tag or deletion was performed.

## Remediation batch delivered

**RGL-021 (P1) — SPDX expression correctness.** Cargo's raw `license_declared` value remains unchanged in `cargo-license-inventory.tsv`. The supported legacy spelling `MIT/Apache-2.0` is normalized only for SPDX output to `MIT OR Apache-2.0`. Unparseable/unsupported expression syntax becomes SPDX `NOASSERTION` and produces an unresolved diagnostic retaining the raw expression. New `spdx_sbom.py` validates license-expression syntax and the generated SPDX-2.3 document contract. The packager validates before writing the SBOM, and Release CI validates the generated bundle SBOM again.

**RGL-022 (P2) — Gradle rich constraints.** Report parsing recognizes braced `{strictly ...}` / `{prefer ...}` selectors. Only a concrete selected version enters resolved component coordinates; constraint-only and malformed selections are omitted from the resolved set and explicitly reported unresolved.

**RGL-023 (P2) — bounded Maven POM discovery.** Recursive `rglob` materialization is replaced by deterministic bounded DFS through the shared incremental scanner. Caps are 16,384 entries, depth 32 and 256 POM files per component. Enumeration/depth/file cap failures return `NOASSERTION` and an explicit incomplete-scan diagnostic rather than claiming completeness.

**RGL-024 (P2) — bounded Cargo directory traversal.** Cargo's `os.walk` list materialization is replaced by deterministic depth-first `scandir`, with at most the remaining global entry budget plus one cap-detection entry read before failing closed. Only the bounded snapshot is sorted. Existing path safety, symlink, depth, file-count and byte budgets are retained. A real 5,001-entry synthetic subtree verifies that an over-wide package is reported incomplete. The shared scanner is also used for Gradle POM and cached archive traversal.

RGL-017/018/019/020 and their prior closure evidence were retained; no KEEP, limit or assertion was intentionally weakened. `PARITY_MATRIX.md` was not changed.

## Current candidate file blobs

These are the exact blobs read back from candidate SHA `2119ab5657eaee968cb2a77b18b4b11a568069c4`:

| Path | Blob SHA |
|---|---|
| `.github/workflows/release.yml` | `f6577fb6cee2a8329940594b4b2f928abbb88762` |
| `bindings/scripts/bounded_scan.py` | `4fa5b8c98220187866ddc26c298c21d808e1bdd9` |
| `bindings/scripts/collect-gradle-license-inventory.py` | `38623025d0a79ecad58573c0db9c0d640553bf9c` |
| `bindings/scripts/package-headers-docs.sh` | `e79427341baf16a14b96c577190390a79370c345` |
| `bindings/scripts/spdx_sbom.py` | `3291c0296d22ef8607a5a10ebb67a92d9e70adf1` |
| `bindings/scripts/test-gradle-license-inventory.py` | `3fbfe057a8af935fbb65b601afde4f9587e1987c` |
| `bindings/scripts/test-package-headers-docs.sh` | `395f9f1ee0e48f37e38a8192b1fa19388b71b8ac` |
| `bindings/scripts/test-release-authorization.py` | `2d78c83169a80b1662ec026e46b7e7ea0493efdd` |
| `bindings/scripts/validate-release-authorization.py` | `5e98606b19b2c3eb730678c704dce121331a9b8a` |
| `docs/RELEASE_RIGHTS_INVENTORY.md` | `8f18290c4c5e4b52f0c6f27839a5d04f21cc1580` |

## Exact-head CI — all successful

Every run below was checked against exact `head_sha=2119ab5657eaee968cb2a77b18b4b11a568069c4`; all required jobs and steps completed successfully. Publish-only skips are expected non-publishing guards, not failures.

| Workflow / event | Run | Job | Result |
|---|---:|---:|---|
| Rust Fast CI / PR | `48185984473` | `147901126297` | SUCCESS |
| Release Core SDK / PR | `48185984508` | Verify `147901031034` | SUCCESS |
| Release Core SDK / PR | `48185984508` | iOS `147902307275` | SUCCESS |
| Release Core SDK / PR | `48185984508` | Android `147902307345` | SUCCESS |
| Release Core SDK / PR | `48185984508` | Freeze `147904067944` | SUCCESS |
| Release Core SDK / PR | `48185984508` | Publish `147901033065` | SKIPPED — PR non-publishing guard |
| Release Core SDK / push | `48185977845` | Verify `147901008480` | SUCCESS |
| Release Core SDK / push | `48185977845` | iOS `147902350064` | SUCCESS |
| Release Core SDK / push | `48185977845` | Android `147902350139` | SUCCESS |
| Release Core SDK / push | `48185977845` | Freeze `147904524690` | SUCCESS |
| Release Core SDK / push | `48185977845` | Publish `147901012000` | SKIPPED — non-tag push guard |
| Mobile Bindings CI / PR | `48185984459` | Android `147901170423` | SUCCESS |
| Mobile Bindings CI / PR | `48185984459` | iOS `147901171111` | SUCCESS |

Release verify jobs passed Format, Clippy, locked workspace build/test, parity verifiers M1–M8, dependency advisories/bans/licenses/sources, C header/ABI, release package generator, Android/Gradle inventory collector, fail-closed release authorization, SDK docs and SPDX SBOM generation/validation. The Android/Gradle collector suite ran 19 tests; release-authorization suite ran 29 tests. The package generator integration test passed, including legacy and unsupported SPDX-expression fixtures and the actual 5,001-entry wide-directory fail-closed fixture. Android Mobile Bindings CI passed the minified Release AAR / emulator instrumentation smoke (`OK (2 tests)`); iOS passed simulator ABI, ProfileJSON, Cancel and close/drain smoke.

### Superseded candidate failure RCA

The intermediate candidate `837148e4de5c0dfe189c512f4e58df7dc63a8cee` failed only at Release verify step “Test release package generator” in PR run `48185825712` job `147900476140` and push run `48185815312` job `147900436793`. Both logs show `ModuleNotFoundError: No module named 'spdx_sbom'` from the synthetic test's Python subprocess. Commit `2119ab5657eaee968cb2a77b18b4b11a568069c4` corrected the test harness to pass the repository root explicitly and resolve the validator module from `$ROOT/bindings/scripts`. Both exact-head verify jobs now pass that same test. These were two pipeline observations of one engineering root cause, not an infrastructure fault. No infrastructure counter was added.

## Frozen candidate bundles

**Primary PR-run bundle for the independent audit**

- Run: `48185984508`; artifact ID: `16227474828`; name: `release-candidate-bundle`.
- Size: 36,570,099 bytes.
- GitHub digest and recomputed outer SHA-256: `15f09895348a745c39f4349b059e241f4785b3eb07f223433f434554848e74d0`.
- Outer ZIP integrity: PASS. 21 entries = 20 payloads + `SHA256SUMS.txt`; manifest has the exact 20-path payload set; all 20 payload SHA-256 values pass.
- Nested ZIP integrity: AAR 12 entries; XCFramework 12; SDK docs 8; third-party notices 76; Android component license evidence 74 — all PASS.
- Provenance binds source SHA `2119ab5657eaee968cb2a77b18b4b11a568069c4`, build run `48185984508`, `build_event=pull_request`, `build_ref=refs/pull/9/merge`, and status `BUILD_COMPLETE_AWAITING_INDEPENDENT_REVIEW`. This is a PR candidate, not a publishable main-branch release artifact.

**Secondary push-run bundle**

- Run: `48185977845`; artifact ID: `16227749526`; size: 36,570,067 bytes.
- GitHub digest and recomputed outer SHA-256: `8ec47aa4458f58f51f1ac22166c5611bdbbe6659c267de718aff35a79cf21f84`.
- Outer ZIP integrity PASS; 21 entries; exact 20-path manifest and 20/20 payload hashes PASS.

## Rights / license evidence remains OPEN

The PR bundle reports `source_rights_status=OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`. Cargo evidence: 44 packages, 73 copied license files, 40 unresolved Cargo scan items. The SPDX-2.3 SBOM has 44 packages; no emitted `licenseDeclared` contains slash syntax, and the raw Cargo expression for `version_check` remains visible as `MIT/Apache-2.0` in the TSV while its SPDX value is `MIT OR Apache-2.0`.

Android evidence: 182 inventory rows, 168 resolved Gradle coordinates, 15 NOASSERTION rows, 73 cached license/NOTICE texts copied, 112 resolved modules without copied text and 128 unresolved items. All 182 rows remain `OPEN_PENDING_INDEPENDENT_REVIEW`. This evidence does not resolve any legal/license decision.

All four external gates remain OPEN:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

Retained findings RGL-001 (upstream source/reuse rights, P1), RGL-002 (fixture provenance/rights, P1) and RGL-004 (build-tool license/NOTICE disposition, P2) remain OPEN. `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json` are not present on `main`. Do not close gates or treat unresolved records as approved.

## Auditor instructions

Independently re-fetch live `main`, `rotator-state`, PR #9, current branch, full diff, exact candidate blobs, CI runs/jobs/steps/logs and PR bundle artifact. Review this exact SHA against the prior baseline and every KEEP; reassess RGL-021/022/023/024, SPDX syntax/document validity, Gradle rich selector handling, POM enumeration fail-closed behavior, global Cargo scan budget, path/symlink/error semantics and release source/license/NOTICE evidence. Revalidate the bundle provenance, manifest, hashes and nested assets. Produce an independent P0/P1/P2 report with IDs, exact path/line, evidence, impact, reproduction and closure standard. Do not modify production code, self-approve or merge. Return any P0/P1 findings to DEVELOPER as one batch.

Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this node; all execution claims above are from exact-head GitHub Actions evidence. No local toolchain run is claimed. Historical M6/M7/M8 merged branch cleanup remains `CLEANUP_DEFERRED` and is not a workflow gate.
