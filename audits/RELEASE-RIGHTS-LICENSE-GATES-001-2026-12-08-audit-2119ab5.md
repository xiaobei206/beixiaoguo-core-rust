# Independent Auditor Report — RELEASE-RIGHTS-LICENSE-GATES-001

**Audit date:** 2026-12-08  
**Decision:** RETURN_TO_DEVELOPER_P1_REMEDIATION  
**Findings:** P0 = 0; P1 = 1; P2 = 0  
**Exact candidate reviewed:** 2119ab5657eaee968cb2a77b18b4b11a568069c4  
**PR:** https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9 — rotator/release-pipeline-gates-20261208 → main  
**Current main SHA:** 8e713ab94963be450059e11098081e382c3ea08a  
**Prior independent baseline:** 7c455aa750d55b6a0a2a3015892d30716c5a45d6

## 1. Live repository and scope

Live GitHub refs were re-read during this audit. Main is 8e713ab94963be450059e11098081e382c3ea08a; rotator-state before this report is 9b2bd991e3bc2bfa0bc1bc24244ff1d22d929ec2; PR #9 is OPEN, DRAFT, and unmerged with exact head 2119ab5657eaee968cb2a77b18b4b11a568069c4, base SHA 8e713ab94963be450059e11098081e382c3ea08a, and 10 changed paths (+4,770 / -29). It remains the only open PR. The M6, M7, and M8 branch refs point at previously merged historical work and are not counted as active Milestone branches. The single active release remediation branch remains the correct branch for the current work item.

The candidate changes are confined to the release workflow, bounded scanner, Cargo/Gradle license collection and packaging, SPDX SBOM validation, synthetic tests, authorization validator tests, and the release-rights inventory. No Rust production crate, Go KEEP, fixture, or PARITY_MATRIX.md change was introduced by this remediation batch. The live docs/PARITY_MATRIX.md blob is 27354bd84ee3c1fc9a62dee9c90d01c86593638d; docs/PARITY_ACCEPTANCE.md is 03223e3330557d4bd5f27db6c3ab5c0578b57f0f.

## 2. Exact-candidate CI verification

The following current run records were queried and each head_sha was confirmed to equal 2119ab5657eaee968cb2a77b18b4b11a568069c4. Relevant jobs and step conclusions were inspected, not inferred from prior checkpoint text.

| Workflow / event | Run | Job(s) | Result |
|---|---:|---|---|
| Rust Fast CI / pull_request | 48185984473 | 147901126297 | SUCCESS |
| Release Core SDK / pull_request | 48185984508 | Verify 147901031034; iOS 147902307275; Android 147902307345; freeze 147904067944 | All SUCCESS |
| Mobile Bindings CI / pull_request | 48185984459 | Android 147901170423; iOS 147901171111 | Both SUCCESS |
| Release Core SDK / push | 48185977845 | Verify 147901008480; iOS 147902350064; Android 147902350139; freeze 147904524690 | All SUCCESS |

The Release verify jobs passed Format, Clippy, locked workspace build/test, parity verifiers M1–M8, dependency/advisory/license/source checks, C header and ABI validation, package generator tests, Android/Gradle inventory tests, release authorization tests, and SBOM generation/validation. The Android and iOS binding jobs also passed their AAR/XCFramework, emulator/simulator and lifecycle checks. The release publish jobs were SKIPPED on PR and branch-push events, which is the expected non-publishing guard.

No local Rust/Cargo/Gradle/Xcode toolchain run is claimed. The API request for main branch-protection details returned 403 (integration permission limitation), so the live protection configuration is NOT VERIFIED by this audit. The publish workflow itself fails closed if its protected-main policy token or required validations are unavailable.

## 3. Independent artifact verification

Artifact 16227474828 (release-candidate-bundle, run 48185984508) was downloaded independently and inspected locally:

- Outer ZIP SHA-256: 15f09895348a745c39f4349b059e241f4785b3eb07f223433f434554848e74d0, matching the recorded GitHub artifact digest.
- ZIP integrity passed; 21 unique entries comprised the 20 payload files plus SHA256SUMS.txt.
- The checksum manifest had exactly the 20 payload paths; all 20 payload SHA-256 values matched. No duplicate or unsafe outer paths were found.
- Nested AAR (12 entries), XCFramework (12), SDK docs (8), third-party notices (76), and Android component license evidence (74) ZIPs all passed integrity checks; no duplicate or unsafe member paths were found.
- The AAR contains ARM64 and x86_64 native libraries. The XCFramework bundle contains the iOS ARM64 device slice and ARM64/x86_64 simulator slice.
- release-build-provenance.txt binds source_sha=2119ab5657eaee968cb2a77b18b4b11a568069c4 and run 48185984508, but also truthfully records build_event=pull_request and build_ref=refs/pull/9/merge. This is an audited PR candidate bundle, not a publishable main-branch release bundle.

The SBOM has 44 packages. Its emitted licenseDeclared values contain no slash-style expression. The raw Cargo inventory preserves version_check: MIT/Apache-2.0 while the SBOM expresses it as MIT OR Apache-2.0. This artifact therefore does not itself demonstrate an invalid current license declaration; the P1 below is a validation-gate defect.

## 4. Prior findings reassessed

- **RGL-021 — FIX VERIFIED for the current test/fixture coverage.** The legacy MIT/Apache-2.0 alias is emitted as MIT OR Apache-2.0; the tested unsupported slash-style expression becomes NOASSERTION and adds an unresolved diagnostic. The current artifact’s raw Cargo inventory and SBOM show the expected separation.
- **RGL-022 — FIX VERIFIED.** Rich Gradle selectors use the selected concrete version only where present; constraint-only/malformed cases remain unresolved instead of becoming fake coordinates. The exact-head collector tests passed, and the actual 182-row Android inventory contains no {strictly, {prefer, {require or {reject artifacts in coordinate/version fields.
- **RGL-023 — FIX VERIFIED.** POM search is a bounded deterministic DFS with explicit 16,384-entry, depth-32 and 256-POM limits, and incomplete scans fail closed with diagnostics. The corresponding cap regression test passed.
- **RGL-024 — FIX VERIFIED.** Cargo license traversal uses the bounded incremental scanner rather than pre-materializing os.walk results; the 5,001-entry synthetic test and release package generator test passed, with cap detection fail-closed.
- The previously reviewed RGL-017/018/019/020 protections remain present in the shared scanner/package flow; no cap, safety assertion, or prior KEEP was observed to be removed or relaxed in this candidate diff.

These results do not supersede the separate source-rights, fixture provenance, build-tool-license, or NOTICE gates.

## 5. Finding

### RGL-025 — P1 — SPDX 2.3 expression validation accepts invalid expressions and unknown bare identifiers

**Status:** OPEN — return in the current Milestone/PR as one remediation batch.  
**Affected path:** bindings/scripts/spdx_sbom.py  
**Evidence locations:** _IDENTIFIER at line 10; parenthesized expression branch in _ExpressionParser._parse_with at approximately lines 83–90; identifier/exception acceptance in the remainder of _parse_with through line 108; the validator entry and document-contract validation beginning at approximately lines 110–124.

**Evidence and reproduction:**

1. _parse_with parses a parenthesized child by calling self._parse_or(), discards the returned classification, and unconditionally sets kind = "grouped". The outer _parse_or/_parse_and functions reject NONE/NOASSERTION only when the child kind is exactly "special". Consequently, grouping hides that classification and allows (NOASSERTION) OR MIT and (NONE) AND MIT to pass the candidate parser path, although the same direct unparenthesized combinations are rejected.
2. _IDENTIFIER = re.compile(r"[A-Za-z0-9][A-Za-z0-9.:-]*") recognizes lexical tokens but does not validate that a bare ID is an SPDX License List short identifier or a correctly formed user-defined LicenseRef; similarly, WITH accepts any token-shaped exception rather than an SPDX License Exception List ID. A token such as BespokeFakeLicenseId is treated as an ordinary atomic identifier and accepted.
3. The document validator checks a subset of the SPDX document contract but does not validate against the normative SPDX 2.3 schema or an equivalent complete, maintained validator. The current candidate therefore does not meet the intended fail-closed assurance that every emitted declaration is actually a valid SPDX expression/document.

The normative SPDX 2.3.1 expression rules identify the allowed short-form license IDs, exception IDs and LicenseRef shape, and define which forms may be parenthesized: https://spdx.github.io/spdx-spec/v2.3.1/SPDX-license-expressions/. The current code enforces only token shape for these identifier forms and loses the special-identifier classification at a parenthesis boundary.

**Impact:** Future Cargo metadata can produce an invalid SPDX expression that this validator accepts, weakening the precise release artifact-integrity/license gate that RGL-021 was intended to establish. The currently downloaded 44-package SBOM did not show this defect in its actual values, and this report does not allege that the current bundle contains malformed expressions. The finding is about the validator’s false-accept path and required guardrail, not current package provenance or license ownership.

**Required closure standard:**

- Preserve expression node kinds through parentheses and reject illegal use of special values under AND, OR and WITH; enforce the permitted parenthesized grammar and complete consumption.
- Validate ordinary license and exception identifiers against a pinned SPDX 2.3 License List/Exception List, while permitting only correctly formed LicenseRef / DocumentRef references. Alternatively use a maintained, standards-conformant SPDX parser with pinned version/data.
- Validate the generated SPDX JSON document with a pinned official SPDX 2.3 schema or equivalent complete validator; reject unknown/malformed values rather than silently treating arbitrary bare tokens as valid.
- Add regression tests for (NOASSERTION) OR MIT, (NONE) AND MIT, an unknown bare license ID, an unknown WITH exception, malformed and valid LicenseRefs, invalid parenthesization, and accepted valid real-world expressions. Keep legacy-alias normalization and unsupported-expression diagnostics covered.
- Run the full existing exact-candidate CI and package/SBOM/authorization suite on the resulting new SHA. Do not weaken cargo-deny, fixtures, KEEP, assertion strength, or release restrictions.

## 6. External gates and release disposition

The current main docs/RELEASE_RIGHTS_INVENTORY.md remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. All four canonical gates remain OPEN:

- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE
- PM-FIXTURE-029_GLOBAL_AUDIT
- resolved_build_tool_license_gate
- NOTICE_ATTRIBUTION_GATE

Retained RGL-001 (upstream source/reuse rights), RGL-002 (fixture provenance/rights) and RGL-004 (build-tool license/NOTICE disposition) remain unresolved. docs/RELEASE_RIGHTS_APPROVAL.md and docs/RELEASE_LICENSE_DISPOSITION.json were not found on main. The live releases API returned no published GitHub Releases. PR #9 remains DRAFT; publishing jobs were skipped as expected. The audit neither grants rights nor approves/changes any gate.

**Final decision:** return RGL-025 to DEVELOPER for one remediation batch on the same active branch/PR. Do not merge, create a release/tag, publish assets, close any external gate, mark DONE, or create another development branch from this audit. Historical merged branch cleanup is deferred and is not a prerequisite.
