# Independent Auditor Report — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role: independent AUDITOR
- Audit timestamp (UTC): `2026-12-08T18:01:55Z`
- Audited code SHA: `f420fc73b3f79aedc832103e538c47f81a3cc67d`
- Base / main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT
- Live PR diff: 8 files, +3,002 / -29; no deleted paths
- Decision: **RETURN_TO_DEVELOPER**
- Finding totals: **P0 = 0, P1 = 1, P2 = 2**

This technical audit covers the exact candidate SHA only. It does not approve source rights, fixture redistribution, licenses, NOTICE obligations, merge, tag, public release, or DONE.

## 1. Executive result

The candidate technically remediates the three prior findings RGL-005, RGL-006 and RGL-007. Exact-head CI passes across Rust Fast CI, Release Core SDK, Mobile Bindings and both non-publishing bundle-assembly runs. Both independently downloaded candidate bundles pass ZIP integrity and all 20 per-file manifest checks.

One P1 remains in the protected-main authorization boundary. The validator checks that main requires at least one approving review and enforces protection for administrators, but does not require stale approvals to be dismissed or the most recent reviewable push to be approved. This permits a configuration in which an approval can remain valid after the PR content changes. The publish-only workflow relies on this check when trusting the exact protected-main authorization snapshot. The actual branch-protection configuration could not be inspected by the current integration, so this finding concerns the fail-open validation logic, not an assertion that the repository's current setting is misconfigured.

Two P2 findings concern the top-level rights Status parser and incomplete collection of nested Cargo license/NOTICE files. The current rights inventory has all four gates OPEN, so these findings do not imply that publication is presently possible.

## 2. Live repository and role facts

- `main`: `8e713ab94963be450059e11098081e382c3ea08a`
- `rotator-state` before this audit write: `22590f4f991d5f5ef33f8e621499b5ec0222334a`
- Candidate branch: `f420fc73b3f79aedc832103e538c47f81a3cc67d`
- PR #9: OPEN / DRAFT, base `main`, exact head `f420fc73b3f79aedc832103e538c47f81a3cc67d`, mergeable reported true; no submitted reviews, review threads or review comments.
- The current Release remediation branch is the only active work branch. M6/M7/M8 refs are merged/retired historical refs; cleanup is deferred and is not a gate. No other open PR or active Milestone branch was found.
- The governing policy, `AGENTS.md`, `ROADMAP.md`, `PARITY_MATRIX.md` and `PARITY_ACCEPTANCE.md` were re-read on live `main`. The parity matrix remains a Developer draft awaiting its independent freeze; it is not treated as frozen coverage proof.
- The main branch-protection API read returned HTTP 403 `Resource not accessible by integration`. This is **NOT VERIFIED**, not evidence that protection is absent or present. The repository rulesets API returned an empty list at this observation. No branch-protection settings are inferred from either response.

## 3. Findings

### RGL-008 — P1 — Protected-main check accepts stale approvals after later PR changes

**Location**

- `bindings/scripts/validate-release-authorization.py:216-229`, `check_main_protection`
- `.github/workflows/release.yml:528-550`, publish-only retrieval and validation of current main branch protection
- `bindings/scripts/test-release-authorization.py:267-283`, current branch-protection negative tests

**Evidence**

The validator requires:
1. `required_pull_request_reviews.required_approving_review_count >= 1`
2. `enforce_admins.enabled == true`

It does not require `required_pull_request_reviews.dismiss_stale_reviews == true` or `require_last_push_approval == true`. There are no synthetic negative tests for these controls. GitHub protected-branch settings distinguish the review count from dismissal of stale approvals and approval of the most recent reviewable push. If stale approvals are not dismissed and latest-push approval is not required, the checked review count does not prove that the current PR diff was approved.

**Reproduction**

The following protection document passes the checks currently implemented by `check_main_protection`:

```json
{
  "required_pull_request_reviews": {
    "required_approving_review_count": 1,
    "dismiss_stale_reviews": false,
    "require_last_push_approval": false
  },
  "enforce_admins": { "enabled": true }
}
```

A later push can therefore change the reviewable diff without the validator requiring the prior approval to be dismissed or the latest push to be approved. The release workflow then treats the returned protection document as sufficient evidence for trusting the authorization snapshot.

**Impact**

A review of an earlier PR diff can remain effective after subsequent content changes. This undermines the release process's assumption that protected-main authorization and policy changes were independently reviewed for the final content. The gap is in the validator's acceptance criteria; the actual repository setting remains NOT VERIFIED because the current API integration received 403.

**Required closure**

- Require `dismiss_stale_reviews` to be true and `require_last_push_approval` to be true (or implement an equally strict, explicitly documented policy that proves every latest reviewable push has independent approval).
- Add fail-closed unit cases for each field missing and false; retain a positive case only when the required controls are enabled.
- Keep the publish workflow bound to the live protection response and fail closed when that response is inaccessible or incomplete. Do not infer settings from HTTP 403.
- Re-run release-authorization tests and all applicable exact-head CI after the code change.

GitHub references: [About protected branches — review requirements and stale approvals](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches); [REST API — branch protection](https://docs.github.com/en/rest/branches/branch-protection).

### RGL-009 — P2 — Top-level rights Status is counted but not interpreted

**Location**

- `bindings/scripts/validate-release-authorization.py:474-505`, `check_rights_inventory`
- `docs/RELEASE_RIGHTS_INVENTORY.md:3-7`

**Evidence**

The parser checks that exactly one top-level `Status:` line exists at the expected position, but does not inspect its value. It separately requires all four individual gate lines to be CLOSED. Consequently, an inventory with all four gate lines CLOSED but a contradictory top-level `OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION` status passes this parser.

The current candidate inventory correctly has all four individual gate values OPEN and its top-level status OPEN. This is not a present publication bypass; it is a consistency defect in the future authorization boundary.

**Reproduction**

Change the four canonical gate rows to `CLOSED` while leaving the top-level line as `Status: **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**`; `check_rights_inventory` accepts the status line because it only validates count and position.

**Required closure**

Validate the top-level status against the canonical gate disposition. Reject contradictory status text and add a synthetic regression for the example above plus a positive case for the exact accepted closed status.

### RGL-010 — P2 — Cargo license/NOTICE collection ignores nested files and manifest-declared license_file

**Location**

- `bindings/scripts/package-headers-docs.sh:179-198`
- `bindings/scripts/test-package-headers-docs.sh`

**Evidence**

The collector iterates only `manifest_dir.iterdir()`, so it examines direct children only. It recognizes a limited set of direct-child filename prefixes. It does not use Cargo metadata's package `license_file` path. A package with a root `LICENSE` plus a nested `licenses/NOTICE` (or a manifest-declared custom nested license file) has at least one copied file, so the `if source and not package_license_files` unresolved check does not report the omitted nested NOTICE.

The current synthetic packaging test checks output, ZIP entries and safe directory ownership/sentinel handling, but does not cover a nested NOTICE alongside a root LICENSE.

**Impact**

The generated third-party license/NOTICE archive may be incomplete while the Cargo inventory indicates that the package has copied license material. This is an evidence-collection completeness issue; the separate license and NOTICE gates remain OPEN and the collector does not itself grant rights.

**Required closure**

- Honor a package's explicit `license_file` from `cargo metadata`.
- Add a bounded, deterministic recursive scan for conventional license/NOTICE paths, with symlink and path-traversal protection.
- Add a synthetic package fixture containing a direct root LICENSE and a nested NOTICE/custom license file; assert that all required files appear in the inventory and archive.
- Preserve existing size/count limits and unresolved reporting.

## 4. Prior finding remediation independently checked

The previous audit applies only to superseded SHA `d9f176334dffa7699ccf828e258d785097301e71`; it was not reused as an audit of this candidate.

- **RGL-005 — technically remediated on this candidate:** `validate_build_run_artifact` checks exact run ID, `workflow_dispatch`, designated workflow path `.github/workflows/release.yml`, immutable workflow ID `442972753`, success status/conclusion, `main` branch, exact source SHA and exact live artifact identity/digest. The synthetic test rejects a different workflow path and workflow ID.
- **RGL-006 — technically remediated on this candidate:** approval/key-value parsers reject duplicate keys; the rights parser requires the canonical four-gate block exactly once and in fixed order; regression tests cover duplicate gate declarations and duplicate approval keys.
- **RGL-007 — technically remediated on this candidate:** package output is confined to a dedicated direct child of a configured safe root; unsafe roots, symlink output and unowned existing output directories are rejected; sentinel tests prove unrelated sibling content survives.

These are technical closures only; none closes a source-rights or legal gate.

## 5. Exact-SHA CI evidence

All listed runs have exact head SHA `f420fc73b3f79aedc832103e538c47f81a3cc67d`:

| Workflow | Run | Relevant job evidence |
|---|---:|---|
| Rust Fast CI PR | `48115590577` | job `147651994510` completed/success; unsafe/panic policy, Format, Clippy, Build, Test, M8 fixture/package verifier and dependency/license checks passed |
| Release Core SDK PR | `48115590465` | verify `147651995232`, Android `147653213046`, iOS `147653213183`, bundle `147655976197` completed/success; publish job skipped by PR guard |
| Mobile Bindings PR | `48115590204`, attempt 2 | Android `147665258127` and iOS `147665253187` completed/success; Android emulator/minified Release AAR smoke and iOS device/simulator XCFramework ABI/client lifecycle checks passed |
| Release Core SDK branch push | `48115570158`, attempt 2 | verify `147665362302`, Android `147665264095`, iOS `147665260065`, bundle `147674733980` completed/success; publish job skipped for branch-push guard |

The successful branch-push verify job passed Format, Clippy, workspace Build/Test, `parity-cli verify-m1` through `verify-m8`, dependency advisory/ban/license/source checks, generated-header/ABI verification, package generator tests, Gradle inventory tests, fail-closed authorization tests and SBOM generation. Relevant workflow job steps completed successfully in the current successful attempts.

The first attempts of the Release and Mobile workflows had iOS jobs cancelled before executing steps; cause is unknown. Their exact-head attempt-2 iOS jobs and downstream bundle assembly succeeded. No active candidate failure is inferred from those historical cancellations.

Local Rust/Cargo/Gradle/Xcode toolchains were unavailable in this Rotator environment. No local command result is claimed.

## 6. Independent candidate-bundle verification

Two live, non-expired `release-candidate-bundle` artifacts were independently downloaded:

| Source run | Artifact ID | Bytes | GitHub digest / independently recomputed archive SHA-256 |
|---|---:|---:|---|
| PR run `48115590465` | `16191429225` | 36,591,332 | `d2584c9bb8bebc57c30aa5c4f3241d1d550c4d629905776c30cc9ca45be2298b` |
| Branch-push run `48115570158` | `16194099425` | 36,591,312 | `094a502e96cc6676bb015331d3f44cfd6ce74d8891c9d0259b8d8594a154d1d3` |

For each bundle, independently verified:

- ZIP integrity succeeds.
- Exactly 21 entries exist: 20 payload files plus `SHA256SUMS.txt`.
- The manifest has exactly 20 unique paths, exactly matches the non-manifest payload set, and every listed SHA-256 recomputes successfully.
- Package metadata binds `source_sha=f420fc73b3f79aedc832103e538c47f81a3cc67d` and `package_version=candidate-f420fc73b3f79aedc832103e538c47f81a3cc67d`.
- Package metadata retains `source_rights_status=OPEN_NOT_APPROVED_FOR_PUBLIC_DISTRIBUTION`.
- PR-run provenance is `event=pull_request`, `ref=refs/pull/9/merge`; push-run provenance is `event=push`, `ref=refs/heads/rotator/release-pipeline-gates-20261208`. Both record the exact candidate source and candidate workflow/validator blob SHAs.

These bundles are **not publishable release inputs**: neither run is a successful `workflow_dispatch` from `main` at the exact source SHA. PR and branch-push artifacts are candidate/test evidence only. Publish jobs were correctly skipped.

### Cross-run variance

The two bundles share the same 20 payload paths, but only 8 payloads are byte-identical:

- `android-component-license-files.zip`
- `android-component-license-report.md`
- `android-gradle-build-environment.txt`
- `beixiaoguo-core-android.aar`
- `beixiaoguo-core-sdk-docs.zip`
- `beixiaoguo_core.h`
- `cargo-license-inventory.tsv`
- `ios-toolchain-inventory.txt`

The other 12 payloads are run-scoped and differ. The XCFramework outer ZIP bytes differ, but both contain 12 entries (5 directories and 7 regular files); all 7 regular-file payloads are byte-identical.

The Android component inventory has 185 rows and 185 unique identity keys in each run. Exactly 23 rows differ in **both** `source_evidence` and `review_key`; this follows from the candidate key algorithm, which hashes `component_type`, `coordinate`, `version`, `scope` and `source_evidence`. All other fields on those 23 rows match. This corrects earlier Developer handoff/state wording that said `review_key` was identical. The source-evidence differences bind the rows to report evidence from different runner executions; they do not create duplicate coordinates or alter component/license/scope decisions.

Stable inventory summary values observed: 171 resolved Gradle coordinates, 81 copied cached license/NOTICE texts, 18 `NOASSERTION` license declarations, 111 modules without copied license/NOTICE text, 5/5 required SDK package records found, and review status `OPEN_PENDING_INDEPENDENT_REVIEW`.

The per-run bundles are internally hash-consistent. This is not a claim that all 20 payloads are reproducible byte-for-byte across independent CI runs.

## 7. Rights, license and publication disposition

The candidate rights inventory at blob `365f5c9da0b940b414e0df3c1a56087a91c6c73f` has:
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE: OPEN`
- `PM-FIXTURE-029_GLOBAL_AUDIT: OPEN`
- `resolved_build_tool_license_gate: OPEN`
- `NOTICE_ATTRIBUTION_GATE: OPEN`

No maintainer exact-tag rights approval, independent license disposition, authorized tag, GitHub Release or public SDK asset was created. The current branch-protection read remains NOT VERIFIED (HTTP 403); `RELEASE_POLICY_TOKEN` cannot be inspected through this integration.

Previously retained external findings remain open:
- RGL-001 P1 — source reuse/redistribution rights not established.
- RGL-002 P1 — complete per-file fixture provenance/authorship/redistribution rights review not complete.
- RGL-004 P2 — build/toolchain licensing and NOTICE evidence still needs independent review, including unresolved Android inventory rows.

A successful build, synthetic fixture, artifact digest, technical Auditor report or CI result is not a copyright grant, redistribution authorization or legal opinion. No rights gate is closed by this report.

## 8. Decision and next role

**RETURN_TO_DEVELOPER** for one remediation batch on the existing branch and PR #9. Fix RGL-008 and address RGL-009/RGL-010 (or, for any retained P2, record an explicit owner, target milestone and validation condition for Reviewer disposition). Do not create a second Release branch/PR. The updated candidate SHA must pass fresh exact-head CI and receive a new independent audit.

No production code/test changes were made in this audit. No merge, tag, release, branch cleanup or background worker was initiated.
