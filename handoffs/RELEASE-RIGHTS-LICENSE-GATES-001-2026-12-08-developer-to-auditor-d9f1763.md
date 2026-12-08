# Developer-to-Auditor handoff — exact release candidate fully verified

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role transition: **DEVELOPER → independent AUDITOR**
- Handoff recorded UTC: `2026-12-08T16:55:46.369Z`
- Current main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT
- PR base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact code / docs / branch / PR head SHA: `d9f176334dffa7699ccf828e258d785097301e71`
- Live PR diff: **8 files, +2,815 / -29**; no deleted files. The PR body was refreshed with current exact-SHA CI, bundle and rights-gate evidence at `2026-12-08T16:55:46.369Z`.
- Current candidate branch ref was re-read and matched the PR head.
- Main and candidate branch refs were re-read after CI/bundle verification; both match the SHAs above.

## Candidate paths and source blobs

| Path | Candidate blob SHA |
|---|---|
| `.github/workflows/release.yml` | `b6908167efc1a80c1338c25aec9ac1915694c24d` |
| `bindings/scripts/collect-gradle-license-inventory.py` | `cc9f7c51b5ac4e52ed147194753f590a47229ff3` |
| `bindings/scripts/package-headers-docs.sh` | candidate path present |
| `bindings/scripts/test-gradle-license-inventory.py` | candidate path present |
| `bindings/scripts/test-package-headers-docs.sh` | candidate path present |
| `bindings/scripts/test-release-authorization.py` | candidate path present |
| `bindings/scripts/validate-release-authorization.py` | `fca4306b39fc67147b69c843b4ae6d5eb8edb381` |
| `docs/RELEASE_RIGHTS_INVENTORY.md` | `365f5c9da0b940b414e0df3c1a56087a91c6c73f` |

The last candidate revision after the prior superseded SHA `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6` updates the release workflow and rights inventory. It moves the rights-inventory read to the same later protected-main authorization snapshot as the approval/disposition, while retaining immutable source-build binding for the workflow, validator, package generator and Gradle inventory collector. Review this behavior independently; it is an intentional release lifecycle design change, not a gate closure.

Unchanged authoritative baselines:
- `docs/ROTATOR_AUTOMATION_POLICY.md`: `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`
- `AGENTS.md`: `6c92e2aff221f6f142d807a58de44d1833a7491f`
- `docs/ROADMAP.md`: `f253016efb6e9f028188d860b87def78e515cfff`
- `docs/PARITY_MATRIX.md`: `27354bd84ee3c1fc9a62dee9c90d01c86593638d`
- `docs/PARITY_ACCEPTANCE.md`: `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`

## Exact-head CI — every run is bound to `d9f176334dffa7699ccf828e258d785097301e71`

| Workflow | Run | Job(s) | Exact result |
|---|---:|---|---|
| Rust Fast CI PR | `48107785425` | `147624166471` | completed / success; unsafe/panic, Format, Clippy, Build, Test, M8 verifier and cargo-deny steps successful |
| Mobile Bindings CI PR | `48107785228` | Android `147624345957`; iOS `147624346294` | both completed / success; Android AAR + emulator/minified Release consumer smoke, iOS 15 XCFramework + simulator ABI/client lifecycle smoke |
| Release Core SDK PR | `48107785233` | verify `147624151983`; Android `147625669590`; iOS `147625669665`; bundle `147635288430` | all required jobs completed / success; M1–M8 verifiers, Rust checks, cargo-deny, headers, package tests, Gradle inventory tests, authorization tests, platform builds and bundle validation successful; publish `147624155427` skipped by PR guard |
| Release Core SDK branch push | `48107772965` | verify `147624111977`; Android `147625851962`; iOS `147625852210`; bundle `147631895436` | all required jobs completed / success; publish `147624114378` skipped for non-tag branch push |

Every completed step in the listed jobs was re-fetched from GitHub and reported success, except the explicit conditional skips above. No exact-head CI failure was observed. The branch-push and PR Release bundles are both non-publishing candidate evidence. Tag-only authorization and live protection checks were not run or claimed as passing. Local Cargo/Rust/Gradle/Xcode toolchains were unavailable; this handoff makes no local execution claim.

## Independent download and validation of both exact-head bundles

Artifacts were fetched using the Actions artifacts API, downloaded, inspected locally, and SHA-256 checked independently:

| Field | PR bundle | Push bundle |
|---|---:|---:|
| Workflow run | `48107785233` | `48107772965` |
| Artifact ID | `16190563266` | `16190970447` |
| Artifact size | 36,591,365 bytes | 36,591,371 bytes |
| Archive SHA-256 (also API artifact digest without prefix) | `49942e93e855c65c407c4125440c17c9503e650afb88f4e88d514effd3c90219` | `dd412219b458b366e64aa846e62b217c0b0383b906f79ea1ab70b0d634723bf5` |
| ZIP integrity | PASS | PASS |
| ZIP entries | 21 | 21 |
| SHA256SUMS lines / actual payload files | 20 / 20 | 20 / 20 |
| Manifest paths equal actual payload set | PASS | PASS |
| Recomputed manifest hashes | 20/20 PASS | 20/20 PASS |
| Metadata `source_sha` | exact candidate SHA | exact candidate SHA |
| Metadata `package_version` | `candidate-d9f176334dffa7699ccf828e258d785097301e71` | same |

Each artifact contains the 20 release payload assets plus `SHA256SUMS.txt`. Each has exactly 20 unique manifest entries, exactly 20 non-manifest files, no corrupt ZIP entries and no SHA mismatch. PR provenance distinguishes the synthetic merge ref `refs/pull/9/merge` / merge SHA `e177d6fc2f5a84301909aaae66ff97ee99f2425a` from package source SHA `d9f1763...`; the bundle metadata binds the actual PR head source SHA. Push provenance records the source SHA as both branch checkout and package source.

### PR/push reproducibility comparison

Both bundles contain the same 20 payload paths. They are **not** byte-identical across all payloads:
- **8 identical assets:** Android AAR, C header, SDK docs ZIP, Cargo license inventory, Android component-license archive, Android component-license report, iOS toolchain inventory.
- **12 run-scoped-different assets:** XCFramework outer ZIP, NOTICE/attribution Markdown and ZIP, Android component-license inventory TSV and summary JSON, Gradle build-environment/runtime/test reports, SPDX SBOM, release-build provenance, package metadata and Rust toolchain inventory.

The two XCFramework ZIPs contain the same 12 internal paths; every extracted internal file is byte-identical. The Android inventory has 185 rows in both bundles; exactly 171 rows differ, and only their `source_evidence` and derived `review_key` fields differ because they incorporate run-specific input-report hashes. The run-specific summary fields follow those hashes. The other differences contain run/event/timestamp/runner metadata. These are disclosed observations, not an assertion that all run-scoped differences are harmless. Independent Auditor must decide whether provenance variances are acceptable, need stronger normalization, or require a consolidated remediation batch.

### Android/Gradle license inventory evidence

PR bundle summary:
- 185 inventory rows, including 171 resolved Gradle coordinates.
- 18 rows have `NOASSERTION` license metadata.
- 111 resolved modules lack copied license/NOTICE text.
- 5 expected Android SDK packages were found; none were missing.
- Review status remains `OPEN_PENDING_INDEPENDENT_REVIEW`.
This is generated evidence only, not a legal determination. The independent reviewer must examine unresolved components, their distribution scopes and applicable exception/evidence requirements. Do not close the release license or NOTICE gates from the inventory output itself.

## Prior audit scope and retained findings

Prior report: `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-8e713ab.md`, blob `9d6df3a7721c07c4a12434ed0ca6225d10a9c0dd`. It reviewed an earlier base/candidate context, **not** this current candidate SHA, and reported P0=0, P1=3, P2=1:
- RGL-001 P1: source/redistribution rights lack valid maintainer approval.
- RGL-002 P1: independent per-file origin/authorship/rights evidence for the 120-file fixture corpus is incomplete.
- RGL-003 P1: prior Release pipeline was not a complete no-publish build/validation flow; reassess the current technical remediation on this exact SHA.
- RGL-004 P2: resolved build/toolchain license and NOTICE evidence incomplete; reassess the new evidence generator and keep independent review open.

The old report and old SHA `1d2be4c7...` candidate bundle artifacts are historical evidence only. A fresh AUDITOR report is mandatory for `d9f176334dffa7699ccf828e258d785097301e71`.

## Rights / publication / external configuration

All four release gates remain OPEN / NOT APPROVED:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

No `RELEASE_RIGHTS_APPROVAL.md` or independent `RELEASE_LICENSE_DISPOSITION.json` is present/approved; no tag or public Release was created as part of this task. Repository Releases API currently returns an empty list. The main-protection endpoint returned HTTP 403 `Resource not accessible by integration`; this is a permission-limited read, not proof protection is absent. `RELEASE_POLICY_TOKEN` status cannot be read by the current connector and remains NOT VERIFIED. These constraints do not block the independent candidate audit or other safe work.

PR #9 currently has no submitted reviews, no review threads and no review comments. It remains OPEN / DRAFT. The PR body has been updated to the current SHA and evidence.

## Auditor task

Independently re-fetch:
1. Live main, rotator-state, current branch/PR, complete PR diff, current candidate source blobs and exact SHA CI.
2. `docs/ROTATOR_AUTOMATION_POLICY.md`, `AGENTS.md`, `docs/ROADMAP.md`, `docs/PARITY_MATRIX.md`, `docs/PARITY_ACCEPTANCE.md`, all relevant Release inventory and handoff material. Recheck all KEEP requirements and the current 4 gates.
3. Both exact-head 20-file bundles and checksums; check source SHA/package version, internal file set, run-scoped variance, the 12 XCFramework inner files and the Android inventory.
4. Current release workflow, authorization validator and synthetic tests. Examine exact-main/tag/source authorization, later protected-main rights snapshot, artifact identity/digest, branch protection, four gate checks, fail-closed cases, permissions, pinning, provenance and actual publish/rehash ordering.
5. Reassess RGL-003 and the evidence-generation portion of RGL-004; retain RGL-001/RGL-002 and all four rights gates unless independently proven otherwise.

Produce a fresh report for exact candidate SHA `d9f176334dffa7699ccf828e258d785097301e71` with finding ID, P0/P1/P2, path/line, evidence, impact, reproduction and closure criteria. Explicitly classify cross-run variance. Do not modify production code/tests, fabricate or approve rights/license records, merge PR #9, create a tag, publish or mark DONE. Write the report and next-role handoff to `rotator-state`; an independent REVIEWER then decides.

## Retained execution state

- Historical counters unchanged: `root_attempt_count=214`, `strategy_switch_count=35`, `infra_failure_count=2`, `same_root_failure_streak=1`.
- No new candidate CI/test failures in this invocation.
- M6/M7/M8 refs are retired merged historical branches; cleanup deferred and not a gate.
- Main SHA remains `8e713ab94963be450059e11098081e382c3ea08a`.
- No local toolchain results claimed.
- `background_worker=NONE`; Rotator remains invocation-driven.
- Next role: **AUDITOR**.
