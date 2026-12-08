# Developer-to-Auditor handoff — exact release candidate and both bundles verified

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role transition: **DEVELOPER → independent AUDITOR**
- Handoff recorded UTC: `2026-12-08T17:47:00Z`
- Main HEAD: `8e713ab94963be450059e11098081e382c3ea08a`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT; no merge requested or authorized
- PR base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact branch / PR head / code + docs SHA: `f420fc73b3f79aedc832103e538c47f81a3cc67d`
- Live diff: **8 files, +3,002 / -29; no deleted paths.**
- Updated PR body with current exact-SHA CI and both-bundle evidence before this handoff.
- The previous Auditor report covers SHA `d9f176334dffa7699ccf828e258d785097301e71` only and must not be reused as an audit of this new candidate.

## Live repository and lifecycle facts

Re-fetched GitHub refs and open PR collection:
- `main`: `8e713ab94963be450059e11098081e382c3ea08a`.
- `rotator-state` before this handoff/checkpoint write: `26b89343c0e2b72e85331759b60ad7f2930aad68`; state file blob before append: `f55f9979a85e0708380afd03271884f37adbec47`.
- Candidate branch: `f420fc73b3f79aedc832103e538c47f81a3cc67d`.
- PR #9: OPEN / DRAFT, base `main`, head equals the candidate branch, mergeable reported true; no submitted reviews, review threads or review comments.
- PRs #6, #7 and #8 are CLOSED / MERGED. Their extant remote refs are retired historical branches, not active Milestone work. Cleanup remains deferred and is not a gate.
- No other open PR and no active Milestone development branch. The current work item is the single active Release remediation branch/PR.

## Governing and compatibility baselines re-read

- `docs/ROTATOR_AUTOMATION_POLICY.md` on main: blob `07a1b8a0f75e8ddec729cee506679f70a8fdc1ea`.
- `AGENTS.md` on main: blob `6c92e2aff221f6f142d807a58de44d1833a7491f`.
- `docs/ROADMAP.md` on main: blob `f253016efb6e9f028188d860b87def78e515cfff`.
- `docs/PARITY_MATRIX.md` on main: blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`.
- `docs/PARITY_ACCEPTANCE.md` on main: blob `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`.
- `docs/RELEASE_RIGHTS_INVENTORY.md` on candidate: blob `365f5c9da0b940b414e0df3c1a56087a91c6c73f`.

The parity matrix is an M0 Developer draft awaiting independent Auditor/Reviewer freeze; it must not be treated as frozen coverage proof. The acceptance ledger requires exact source SHA, command/Fixture, GitHub CI evidence and independent role conclusions per PASS. This Release-only candidate does not modify the parity matrix, acceptance ledger, Rust business crates or existing KEEP implementations. Audit the Release pipeline without weakening any Go KEEP or the MIT-only / clean-room / safety constraints in AGENTS.

## Candidate paths and exact candidate blob SHAs

| Path | Candidate blob SHA |
|---|---|
| `.github/workflows/release.yml` | `6daced485023a0609a4dd11f136376f533b6b15e` |
| `bindings/scripts/collect-gradle-license-inventory.py` | `cc9f7c51b5ac4e52ed147194753f590a47229ff3` |
| `bindings/scripts/package-headers-docs.sh` | `52911b21fe7b9c0368cc67332ec25b999ee93717` |
| `bindings/scripts/test-gradle-license-inventory.py` | `2d12ffeadaebea8f69fe2ad507ff2c26c3f87047` |
| `bindings/scripts/test-package-headers-docs.sh` | `97adc8b5ecf0893f30f8fa38f1bb63a90615633e` |
| `bindings/scripts/test-release-authorization.py` | `cb526cba0486f2132edfb4816fd6b1d5824efd9f` |
| `bindings/scripts/validate-release-authorization.py` | `f520787ca75e9ec094417770afe713fa82c51d1c` |
| `docs/RELEASE_RIGHTS_INVENTORY.md` | `365f5c9da0b940b414e0df3c1a56087a91c6c73f` |

The exact workflow and validator blob SHAs above match the workflow/validator IDs recorded in the push bundle's build provenance. Independently re-check all candidate blobs and full diff; the table is an identity index, not an audit conclusion.

## Exact-head GitHub Actions evidence

All runs below have `head_sha=f420fc73b3f79aedc832103e538c47f81a3cc67d`.

| Workflow | Run / attempt | Job evidence |
|---|---|---|
| Rust Fast CI PR | [48115590577](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48115590577), attempt 1 | job `147651994510` completed / success; unsafe/panic policy, Format, Clippy, Build, Test, M8 fixture/package verifier and cargo-deny passed |
| Release Core SDK PR | [48115590465](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48115590465), attempt 1 | verify `147651995232`, Android `147653213046`, iOS `147653213183`, bundle `147655976197` all completed / success; publish `147651999176` skipped by PR guard |
| Mobile Bindings PR | [48115590204](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48115590204), attempt 2 | Android `147665258127` and iOS `147665253187` both completed / success; Android emulator/minified Release AAR smoke and iOS simulator ABI/client-lifecycle smoke passed |
| Release Core SDK branch push | [48115570158](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48115570158), attempt 2 | verify `147665362302`, Android `147665264095`, iOS `147665260065`, final bundle `147674733980` all completed / success; publish `147665262175` skipped for non-tag branch push |

The branch-push verify job passed Format, Clippy, workspace Build/Test, `parity-cli verify-m1` through `verify-m8`, dependency advisory/ban/license/source checks, generated header/ABI verification, package generator tests, Gradle inventory collector tests, fail-closed release authorization tests and SBOM generation. All platform/bundle steps shown in the latest attempts succeeded.

Both workflows' first attempts had iOS jobs cancelled before executing any steps. Their cancellation cause is unknown. The exact-head attempt-2 iOS jobs and downstream bundle assembly have now succeeded. No new candidate CI failure was observed and no historical failure counter is changed by these cancellations.

Local Cargo/Rust/Gradle/Xcode toolchains are unavailable in this Rotator environment. No local command result is claimed.

## Exact candidate bundle downloads and independent checks

### PR-run bundle

- Run: `48115590465`
- Artifact: `release-candidate-bundle`, ID `16191429225`, 36,591,332 bytes, not expired
- GitHub digest: `sha256:d2584c9bb8bebc57c30aa5c4f3241d1d550c4d629905776c30cc9ca45be2298b`
- Independently downloaded archive SHA-256: same value

### Branch-push bundle

- Run: `48115570158`
- Artifact: `release-candidate-bundle`, ID `16194099425`, 36,591,312 bytes, not expired
- GitHub digest: `sha256:094a502e96cc6676bb015331d3f44cfd6ce74d8891c9d0259b8d8594a154d1d3`
- Independently downloaded archive SHA-256: same value

### Checks common to both bundles

- ZIP integrity passes.
- Each ZIP contains 21 entries: exactly 20 payloads plus `SHA256SUMS.txt`.
- The manifest contains exactly 20 unique paths and matches the actual non-manifest payload file set exactly.
- All 20 payload SHA-256 values recompute successfully in each bundle; no missing, extra or mismatching payload path was found.
- Both `release-package-metadata.json` files bind exact `source_sha=f420fc73b3f79aedc832103e538c47f81a3cc67d` and `package_version=candidate-f420fc73b3f79aedc832103e538c47f81a3cc67d`.
- Both report 44 Cargo packages and no unresolved Cargo inventory entries. The metadata retains `source_rights_status=OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`.
- Push `release-build-provenance.txt` binds build run `48115570158`, event `push`, branch ref `refs/heads/rotator/release-pipeline-gates-20261208`, exact source SHA, release workflow blob `6daced485023a0609a4dd11f136376f533b6b15e` and authorization-validator blob `f520787ca75e9ec094417770afe713fa82c51d1c`. Status is `BUILD_COMPLETE_AWAITING_INDEPENDENT_REVIEW`.

The PR bundle is CI evidence only, and the push bundle is branch-push CI evidence only. Neither is a publishable main-branch manual `workflow_dispatch` build candidate. Their successful creation does not authorize publication.

## PR-versus-push cross-run payload comparison

Both runs contain the same 20 payload paths. They are **not byte-identical as whole bundles**.

Eight payloads are byte-identical:
- `android-component-license-files.zip`
- `android-component-license-report.md`
- `android-gradle-build-environment.txt`
- `beixiaoguo-core-android.aar`
- `beixiaoguo-core-sdk-docs.zip`
- `beixiaoguo_core.h`
- `cargo-license-inventory.tsv`
- `ios-toolchain-inventory.txt`

The other 12 payloads differ:
- `BeixiaoguoCore.xcframework.zip`
- `THIRD_PARTY_LICENSES_AND_NOTICES.md`
- `THIRD_PARTY_LICENSES_AND_NOTICES.zip`
- `android-component-license-inventory.tsv`
- `android-component-license-summary.json`
- `android-runtime-dependencies.txt`
- `android-test-dependencies.txt`
- `android-toolchain-inventory.txt`
- `beixiaoguo-core-sbom.spdx.json`
- `release-build-provenance.txt`
- `release-package-metadata.json`
- `rust-toolchain-inventory.txt`

Observed variance:
- The XCFramework outer ZIP bytes differ. Both ZIPs contain the same 12 entries (5 directories + 7 regular files); all 7 regular-file payloads are byte-identical.
- Third-party notice Markdown/ZIP contains a generated UTC timestamp difference.
- SPDX SBOM has a generated creation-timestamp difference.
- Gradle runtime/test reports differ in task elapsed seconds.
- Android toolchain inventory records different host kernel/runner strings, while recorded tool versions remain part of the evidence.
- Rust toolchain inventory and provenance correctly distinguish the synthetic PR merge ref/merge SHA from the branch-push ref/source SHA.
- The Android component inventory has 185 rows; the `component_type, coordinate, version, scope` identity keys are unique and match across runs. Exactly 23 rows differ only in `source_evidence`; all other fields in those rows, including component/license/scope/review fields and `review_key`, are identical. The summary's input-report/inventory hashes consequently vary, but stable counts and unresolved rows match.

This establishes that each archive is internally bound and verified, not that separate runs produce a globally reproducible bit-identical 20-file bundle. The independent Auditor must explicitly assess whether the run-scoped variance is acceptable under the release contract and whether any normalization/additional evidence is required. Do not describe all 20 payloads as byte-identical.

## Android / Gradle / SDK licensing evidence remains unresolved

Both summaries record:
- 185 inventory rows / 171 resolved Gradle coordinates.
- 18 rows with `NOASSERTION` license metadata.
- 111 resolved modules without copied license/NOTICE text.
- 81 cached license or NOTICE texts copied.
- 5 of 5 required Android SDK package records found.
- Review status `OPEN_PENDING_INDEPENDENT_REVIEW`.

The collector is an evidence generator, not a legal approval. The independent license review must examine missing texts, unresolved declarations, Android/Gradle and vendor toolchain terms, distribution scope and exception evidence. Successful cargo-deny, inventory generation or test runs do not close a license or NOTICE gate.

## Prior independent findings and remediation scope

Prior exact-SHA report `audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-d9f1763.md` (blob `a7845f9c1e90623cc52cee6fb0b3b7d7a83e2f66`) reviewed only the superseded SHA `d9f176334dffa7699ccf828e258d785097301e71`, with P0=0, P1=2 and P2=1:
- RGL-005 P1: publish-only did not bind the selected workflow-dispatch run to the designated Release workflow path/immutable ID.
- RGL-006 P1: duplicate/conflicting rights-gate status declarations and duplicate approval keys were not rejected fail-closed.
- RGL-007 P2: arbitrary packaging output directories could lead to deletion of unrelated content.

The current `f420fc7...` candidate contains code and synthetic-test changes addressing these three findings; exact-head Release CI passed the package and fail-closed authorization test suites. This is a **Developer remediation claim only**. Fresh Auditor must independently re-open the complete candidate diff and verify each closure criterion, especially:
1. `RELEASE_WORKFLOW_PATH` / immutable workflow ID `442972753` are validated against the selected build run in the publish-only path, and the negative regression rejects a different workflow path/ID.
2. Rights inventory parsing requires the canonical four-gate block exactly once in fixed order, rejects duplicates/conflicting declarations, and approval/provenance flat key parsers reject duplicates.
3. Packaging is restricted to an explicitly safe dedicated output child; symlink/unowned output paths are rejected; cleanup only removes owned generated paths; sentinel tests prove sibling `docs/`, `licenses/`, `meta/` content survives.

Prior external rights findings remain open:
- RGL-001 P1: source/reuse/redistribution rights have not been established by a valid maintainer authorization.
- RGL-002 P1: full per-file provenance/authorship/redistribution rights for the 120-file fixture corpus remain incomplete.
- RGL-004 P2: build/toolchain license and NOTICE evidence requires independent review, including the unresolved Android inventory items.
No finding is to be marked closed solely on the basis of new code, generated inventory or green CI.

## Rights / publication gates and external configuration

All four release gates remain **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `resolved_build_tool_license_gate`
- `NOTICE_ATTRIBUTION_GATE`

No maintainer rights approval, independent license disposition, tag, GitHub Release or public SDK asset was created. Repository Releases API was empty at the last recorded state observation. The main branch-protection read remains NOT VERIFIED because this integration received HTTP 403 `Resource not accessible by integration`; this is not proof that branch protection is absent. `RELEASE_POLICY_TOKEN` cannot be inspected through the current connector. Those external facts do not prevent the fresh technical audit, but they prevent claiming any publish authorization.

## Historical counters and role boundary

Preserve counters exactly:
- `root_attempt_count=214`
- `strategy_switch_count=35`
- `infra_failure_count=2`
- `same_root_failure_streak=1`

No count was reset, fabricated or incremented during this evidence refresh. First-attempt iOS cancellations had no execution steps and unknown cause; exact-head attempt 2 succeeded.

- No local toolchain results are claimed.
- No code/test files were edited by this handoff step.
- No branch cleanup was attempted; retired M6/M7/M8 refs remain non-gating historical refs.
- `background_worker=NONE`; Rotator is invocation-driven.

## Independent Auditor task and disposition boundary

AUDITOR must independently re-fetch:
1. Live `main`, `rotator-state`, branch, PR #9 metadata/body, complete PR diff and all eight candidate blobs at exact SHA `f420fc73b3f79aedc832103e538c47f81a3cc67d`.
2. The governing policy, AGENTS, ROADMAP, current parity matrix/acceptance ledger, rights inventory and prior audit/handoff.
3. All exact-head CI run metadata, each relevant job and every step conclusion; confirm no stale run or old SHA is substituted.
4. Both candidate bundle downloads/digests/manifests, package metadata and build provenance, exact 20-payload set, hashes, the 12 run-scoped differences and all 7 nested XCFramework file payloads.
5. RGL-005/RGL-006/RGL-007 remediation, fail-closed logic and tests; retained RGL-001/RGL-002/RGL-004 and all four OPEN gates.

Produce a new exact-SHA audit report with P0/P1/P2 findings, IDs, path/line, evidence, impact, reproduction and closure criteria; write the report and Auditor→next-role handoff on `rotator-state`, then re-read and verify those writes. Do not modify production code/tests, perform self-approval, merge PR #9, create a tag, publish assets, close rights/license gates or mark DONE. Only if P0/P1 are zero and all applicable gates are satisfied may the independent REVIEWER consider acceptance; external rights/license blockers still require genuine review and authorization.
