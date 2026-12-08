# Independent AUDIT — RELEASE-RIGHTS-LICENSE-GATES-001

**Decision:** RETURN TO DEVELOPER — one P1 remediation required  
**Audit date:** 2026-12-08  
**Repository:** `xiaobei206/beixiaoguo-core-rust`  
**Reviewed PR:** #9 — OPEN / DRAFT  
**Base SHA:** `8e713ab94963be450059e11098081e382c3ea08a`  
**Exact candidate code SHA:** `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`  
**Findings:** P0 = 0; P1 = 1; P2 = 0

## 1. Scope and current refs

I refreshed live `main`, `rotator-state`, PR #9, current work-item state, automation policy, `AGENTS.md`, roadmap, parity matrix, acceptance document, developer handoff, and the prior pre-remediation audit. M6/M7/M8 refs are historical merged refs; they do not block the current post-M8 release remediation. There is one active release branch and one open PR: `rotator/release-pipeline-gates-20261208` / PR #9. The candidate is 14 commits ahead of and 0 behind the current main base. Its diff changes 8 files (+2,432/-26), with no removed paths.

The earlier audit against main SHA `8e713ab94963be450059e11098081e382c3ea08a` is not treated as an audit of this candidate. This report applies only to exact code SHA `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`.

## 2. Exact-head CI and artifact verification

All four workflow runs below report exact `head_sha = 1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`:

| Workflow | Run | Result |
|---|---:|---|
| Release Core SDK — pull_request | 48095020618 | completed / success |
| Release Core SDK — branch push | 48095000781 | completed / success |
| Rust Fast CI — pull_request | 48095020479 | completed / success |
| Mobile Bindings CI — pull_request | 48095020502 | completed / success |

The Release PR run's exact-source, Android AAR, iOS 15 XCFramework, and candidate-bundle jobs all passed (147578659131, 147580572823, 147580572731, 147589899065). The corresponding push run's verify, Android, iOS, and bundle jobs all passed (147578590959, 147580336690, 147580337034, 147582902167). Publish jobs were skipped for PR/non-tag events, as designed. The exact-source verifier logs show Rust format/clippy/build/test, M1–M8 verifiers, package-generator tests, Gradle inventory tests, and the 15-case release-authorization test suite passing. Mobile CI completed Android Release consumer instrumentation with `OK (2 tests)`; iOS device/simulator XCFramework and simulator/client lifecycle smoke also passed.

The PR release bundle (artifact 16182514508) has archive SHA-256 `8a33f21099faa1b5943e298311521a3362222056c19b69a822ab24ae16ee7da2`. The push release bundle (artifact 16182373362) has archive SHA-256 `f0ce188a50b96e48d1cc07cdf6fece6f8c3139e08793d4c52ab9d70a9aada4dc`. Both ZIPs pass integrity checks, contain the same exact 20 payload paths plus `SHA256SUMS.txt`, and all 20 manifest hashes independently recompute correctly. Both metadata files bind the exact candidate source SHA and candidate package label.

The two full bundles are **not** byte-identical across workflow runs: 8 of 20 payload files are identical and 12 differ. All 12 files inside the two XCFramework ZIPs are byte-identical; only the outer ZIP differs. The Android AAR, C header, SDK-docs ZIP, Cargo inventory, Android component-license archive/report, iOS toolchain inventory, and non-tag approval-provenance placeholder are identical. Run-scoped differences include Android Gradle reports and derived inventories/review keys, Android/Rust toolchain inventories, SBOM and package-metadata timestamps, and notice outputs.

Independent parsing of the candidate Android inventory found 185 rows: 171 Maven/Gradle modules, 5 Android SDK packages, and 9 CI-host tool rows. There are 18 `NOASSERTION` license-metadata rows and 111 resolved modules without copied license/NOTICE text; 125 rows overall require independent disposition under the collector's unresolved-row rule. The summary correctly remains `OPEN_PENDING_INDEPENDENT_REVIEW`. The generated collector is evidence, not legal approval.

## 3. Finding

### RGL-009 — P1 — Release license disposition is phase-ordered before the evidence it must approve

**Affected paths**

- `.github/workflows/release.yml:56-60, 79-86`
- `.github/workflows/release.yml:410-444`
- `bindings/scripts/validate-release-authorization.py:235-280, 396-430`
- `bindings/scripts/collect-gradle-license-inventory.py:55-70, 258-261`
- `bindings/scripts/package-headers-docs.sh:280-300`

**Evidence and root cause**

1. Before the Android/iOS build and bundle assembly, the tag-only verify job fetches `main`, reads `RELEASE_RIGHTS_APPROVAL.md` and `RELEASE_LICENSE_DISPOSITION.json` from that commit, and records the `approval_source_sha` and disposition-file SHA-256 in `release-approval-provenance.txt`.
2. Only after that verify job does the workflow build the AAR, XCFramework, Gradle/SDK inventories, Cargo/NOTICE/SBOM outputs, and the final release bundle.
3. The independent disposition validator requires the JSON to bind the exact code SHA and tag; it requires SHA-256 for the exact evidence-file set; it requires `reviewed_record_keys` to equal every generated Android inventory row; and it requires a complete exception ledger for every unresolved row.
4. The publish job checks out the current `main`. The validator requires the current main SHA, approval-file hash, and license-disposition-file hash to equal the values recorded before the build. Updating or adding the disposition on `main` after reviewing the final bundle makes the captured main SHA and file hash stale.
5. The disposition cannot be safely prepared from a prior candidate workflow and assumed to match the final tag bundle. I compared two successful runs of the **same source SHA**. The three Gradle input-report hashes differ; the collector embeds each whole-report SHA in `source_evidence` and includes `source_evidence` in `review_key`, so 171 of 185 Android inventory review keys changed between those runs. Package metadata and SBOM also contain run-time timestamps; the tag build uses the tag as package version rather than the branch candidate label.

**Impact**

The workflow requires an independently reviewed disposition for evidence generated by the final build, but fixes the disposition's source commit and file hash before that evidence exists. Updating the disposition after inspecting the bundle invalidates the provenance check; preparing it from an earlier candidate bundle does not satisfy the later run's exact evidence hashes and record keys. The pipeline therefore has no supported end-to-end path to review the final tag bundle, commit the resulting disposition to protected `main`, and publish that same bundle. This blocks the intended release path. Weakening the exact-hash or rights checks is not an acceptable workaround.

**Reproduction evidence**

The PR and push artifacts listed above are both from `1d2be4c7e1717fbbe80958a8ef65bed0acb458a6`, both pass their own 20-file manifests, but only 8/20 payload files are byte-identical. The Gradle report hashes are:

- PR: build classpath `c7c83516ff36ffdda3661f3084ecf36ed151244d9948819fc4005950b2f0969b`; production runtime `21eb2e9f16f646ffa185db6c410e185469f3cbaff0d276060584d21020f2afb0`; test runtime `c59d264d0c1e7371a509ad9581d4b0acc746d4fbf5993edae941ac4b4248ef32`.
- Push: build classpath `7ce0f473286bfac9ff830bc3acdf03e9fc4a2c140dd3f2406b549a67c649272e`; production runtime `9e0406b522bca70bb8868b6e2b641b814d222d107681ea2fd9a7987cf50a543c`; test runtime `e06f7cf7c91b2d6ab3d6bb8f858d6ddb92a9b1808735be911a8f08c1fcdf0d97`.

These different report hashes changed 171 Android review keys while the code SHA and component coordinates remained the same.

**Required closure standard**

Implement and test a two-phase artifact authorization flow (or a demonstrably deterministic equivalent):

- Build the complete versioned release bundle for the exact code SHA and intended tag/version **before** the final rights/license disposition is committed.
- Preserve that bundle immutably and bind the independent disposition to its exact asset/evidence hashes and inventory keys.
- After protected-main approval is committed, the publish-only stage must consume those exact same bytes; it must not regenerate run-scoped evidence. Provenance validation must bind the selected main authorization snapshot and artifact digest without requiring a pre-build main snapshot that makes post-build review impossible.
- Keep exact code-SHA/tag binding, all evidence hashes, record coverage, exception coverage, branch-protection checks, and fail-closed authorization. Add an end-to-end test proving build → inspect → authorize on main → publish-only validation using the same immutable artifact succeeds; changing authorization after its capture or mutating any asset/evidence fails.
- Do not create approval records, close gates, create tags, or publish as part of remediation.

**Severity:** P1 because the core public-release workflow cannot complete its intended exact-evidence authorization sequence. This is not a finding that source rights exist or that any legal disposition should be approved.

## 4. Prior findings and retained gates

- **RGL-001 (P1, upstream/source-rights authorization): OPEN.** No new permission evidence was found; this technical audit cannot grant rights.
- **RGL-002 (P1, global fixture provenance): OPEN.** The 120-file technical manifest/verifier does not establish authorship or redistribution rights.
- **RGL-003 (P1, release-pipeline completeness): NOT CLOSED.** The candidate materially adds build/package/bundle generation, but RGL-009 leaves the authorization-to-publish lifecycle unusable.
- **RGL-004 (P2, tooling/license/NOTICE evidence): PARTIALLY REMEDIATED TECHNICALLY.** Cargo and Android/Gradle/SDK/toolchain evidence generation is materially improved and tested. Independent disposition remains outstanding for the inventory, including 125 unresolved Android rows. No license/NOTICE gate is closed by this audit.

The following remain OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION: `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, and `NOTICE_ATTRIBUTION_GATE`. Maintainer/source-rights authorization remains absent. Do not merge, create a tag, publish, or mark Core DONE.

## 5. Audit limits

The available exact-head events were PR and branch-push events; tag-only authorization and publication steps were skipped. No real tag workflow, live protected-main API check, configured `RELEASE_POLICY_TOKEN` secret, public Release, or actual published-asset set was exercised. These remain unverified; successful CI is not evidence that external gates pass. Transient Gradle cache restore warnings did not fail the jobs and are not counted as infrastructure failures.

## 6. Handoff

**Next role:** DEVELOPER. Remediate RGL-009 as one batch on the existing branch/PR #9, rerun exact-head CI, and return the new exact SHA to an independent AUDITOR. Preserve all historical counters and all external rights/license gates as OPEN.
