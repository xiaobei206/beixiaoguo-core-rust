# Independent M8 Audit — M8-FULL-AUDIT-RELEASE-GATES-001

- Decision: **AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER**
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Audited candidate/code SHA: `6ed2ff6c4b167315e3d8128f9245118a62d727c8`
- Base/main SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Live PR: [#8](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/8), branch `rotator/m8-full-audit-release-gates-20261208`, state OPEN, not merged
- Exact-head CI: Rust Fast run `48026528001`, Mobile Bindings run `48026527992`; both completed successfully
- Findings: **P0 = 0 · P1 = 1 · P2 = 2**
- Role boundary: independent AUDITOR. No production code, tests, workflow, candidate branch/ref, PR state or release assets were changed by this audit.

## 1. Live facts and exact candidate evidence

I re-read live `main`, `rotator-state`, the full current Rotator state, policy, `AGENTS.md`, roadmap, parity matrix/acceptance ledger and Go API inventory, the M8 Developer-to-Auditor handoff, the full PR #8 patch, the M8 implementation/tests/manifest/provenance and rights inventory. I also checked the prior M6 and M7 audit/review records and the pinned Go Core cookie capture implementation.

At audit time:
- `main` = `5bf7a6325001b95307760f2cfc32022947fa1570`.
- `rotator-state` start HEAD = `35c4de8da8aafd2b49e74f2f9c5f9c838c3d448a`.
- PR #8 base = `main@5bf7a6325001b95307760f2cfc32022947fa1570`, head = `6ed2ff6c4b167315e3d8128f9245118a62d727c8`; 17 changed files, +1,519 / -21.
- Only M8 is an active Milestone. The retained M6 and M7 refs are merged/retired and cleanup remains deferred; neither is an acceptance gate.
- The latest state records `root_attempt_count=201`, `strategy_switch_count=33`, `infra_failure_count=1`, `same_root_failure_streak=0`. This audit does not alter or reset these counters.

### Exact-head CI

| Workflow / job | Run / job | Exact head | Result |
|---|---|---|---|
| Rust Fast CI | Run [48026528001](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48026528001), job `147340479357` | `6ed2ff6c4b167315e3d8128f9245118a62d727c8` | Completed/success. Panic/unsafe policy, Format, Clippy, Build, Test, `verify-m8` and cargo-deny license/advisory checks all passed; 258 workspace tests passed, 0 failed. |
| Mobile Bindings CI — Android | Run [48026527992](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48026527992), job `147340634426` | same exact head | Completed/success. API-24 AAR build/package inspection, emulator, library and minified Release consumer smoke, instrumentation (`OK (2 tests)`; `INSTRUMENTATION_CODE: -1`) and artifact upload passed. |
| Mobile Bindings CI — iOS 15 | Run [48026527992](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48026527992), job `147340635038` | same exact head | Completed/success. Device/simulator XCFramework build/inspection, simulator ABI/client lifecycle smoke and artifact upload passed. |

The uploaded artifacts are CI workflow artifacts only, not published Release assets:
- Android artifact `16151419988`, 2,031,124 bytes, workflow ZIP SHA-256 `66314a6aa7d5677539b2a5c31190ba4c059f2b5fad9be90604a5e7405864afc3`.
- iOS artifact `16152766568`, 35,129,262 bytes, workflow ZIP SHA-256 `5f7fd0915f21973397cd858771c53b63fd2a0f1854ff89c0dcaccf33185c1fff`.

These checks establish automated workspace tests and emulator/simulator smoke only. They do not prove physical-device operation, live upstream parity, production credentials/signing, real DRM behavior, production performance/RSS, or redistribution rights.

## 2. Global fixture corpus review

The candidate manifest `fixtures/m8/fixture_manifest.json` declares 120 entries: 112 synthetic fixtures and 8 provenance documents. I checked the manifest's 116 entries that exist in the declared base tree against the live GitHub Contents blob IDs at base SHA `5bf7a6325001b95307760f2cfc32022947fa1570`: all 116 existed and their blob IDs matched. The remaining four entries—`m1/PROVENANCE.md`, `m2/PROVENANCE.md`, `m3/PROVENANCE.md` and `m7/PROVENANCE.md`—returned 404 at that base because this PR creates them. The four new documents are present on the candidate and their blob IDs match the manifest values. There was no evidence of byte drift in the 116 pre-existing fixture/provenance files.

An independent static pass over the pre-existing corpus did not find non-reserved HTTP(S) hosts or the obvious private-key/bearer/GitHub-token/AWS-key markers checked by the pass. The provenance notes consistently describe synthetic/offline intent and the earlier per-milestone records are retained. This is useful negative evidence, not proof of origin, authorship or legal permission. The four new provenance supplements are maintainer/developer assertions; a Git blob digest only identifies bytes and cannot independently authenticate their asserted origin.

The M8 verifier's size bounds (1 MiB/file, 8 MiB total), symlink/non-file rejection, exact current path-set comparison, Git blob calculation, M1–M7 semantic verifier calls and Android API-24 package invariant are present. The candidate does not add a Cargo dependency. The rights inventory is appropriately explicit that it is **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION** rather than treating the root MIT declaration as permission to redistribute upstream source/material.

## 3. Findings

### AUD-M8-001 — P1 — Fixture URL guard fails open for common URL representations

**Affected code:** `crates/parity-cli/src/main.rs:916-950` (`fixture_urls_are_reserved`), called by `verify_m8` around lines 1035-1045.

**Evidence.** The scanner recognizes a URL only when a token starts with the literal lowercase prefixes `https://` or `http://` using case-sensitive `strip_prefix`. If it does not recognize a token as a URL, it continues and ultimately returns `true`. The token splitter also does not normalize escaped slashes or remove all leading wrappers before checking the scheme. Consequently:
- `HTTPS://unreserved.example.net/path` (uppercase scheme) is ignored;
- a JSON string containing `https:\/\/unreserved.example.net/path` (escaped forward slashes) is ignored;
- a Markdown-like token `(https://unreserved.example.net/path)` is ignored because the leading parenthesis prevents the literal-prefix match.

The outer gate rejects a file only when `fixture_urls_are_reserved` returns false, so these forms do not cause rejection even though the host is not reserved. The positive-only CLI tests exercise a clean manifest; they do not test these negative cases. This is reproducible directly from the branch conditions and does not require a live URL or service request.

**Impact.** The global fixture verifier is intended to reject non-reserved HTTP(S) URLs before the fixture corpus can be accepted. These common representations bypass that guard. Although the current scan did not identify a non-reserved host in the pre-existing corpus, the verifier can silently accept one introduced later. This is a material gap in the M8 audit control and blocks acceptance of the global fixture audit.

**Required remediation / acceptance criteria.**
1. Replace the token-prefix heuristic with a robust URL extraction/normalization step for fixture text, including case-insensitive HTTP(S) schemes, JSON-escaped `\/`, and leading/trailing punctuation/wrappers; parse the authority rather than manually splitting it where feasible.
2. Fail closed when a token has an HTTP(S)-like scheme but cannot be parsed safely; do not treat unrecognized URL-like forms as proof that a file contains only reserved hosts.
3. Add unit/regression tests demonstrating that uppercase-scheme, escaped-slash and wrapper-prefixed non-reserved URLs are rejected, and that the intended reserved `.invalid`, `.test`, `.example`, localhost and loopback test URLs still pass.
4. Keep current corpus hashes and existing semantic assertions unchanged unless an intentional, documented fixture change is reviewed. Run the full required exact-head Rust Fast and Mobile Bindings workflows after the remediation.

### AUD-M8-002 — P2 — Manifest provenance language conflates base fixtures with M8-added supplements

**Affected paths:** `fixtures/m8/PROVENANCE.md:3-4`; `fixtures/m8/fixture_manifest.json:4-8` and entries for the four added `PROVENANCE.md` files.

**Evidence.** The M8 provenance document says the manifest inventories every file under M1–M7 “at the verified M8 base, including per-milestone provenance files.” But the four provenance supplements listed above were created by this M8 PR and do not exist at base SHA `5bf7a6325001b95307760f2cfc32022947fa1570`; the same manifest's `scope` text separately calls them “M8 provenance supplements.” The verifier checks the current candidate tree against manifest hashes and hardcodes the base SHA identity, but does not distinguish which entry is inherited from the base versus newly authored on the candidate.

**Impact.** The file hashes are internally consistent, but the prose can lead a reader to believe that all eight provenance records already existed at the stated base. That misstates the evidence lineage in a milestone whose primary goal is a global provenance audit.

**Required remediation / acceptance criteria.** Explicitly distinguish the 116 inherited base files from the four M8-authored supplementary documents in the manifest/schema or a companion source map; clarify the source revision/origin for each supplement; and correct `fixtures/m8/PROVENANCE.md` so it does not say the new documents existed at the base. Retain the statement that the manifest is a byte-identity inventory, not a signature or rights grant. Re-run `verify-m8` and exact-head CI.

### AUD-M8-003 — P2 — Semicolon fixture case is asserted by a helper-only check, not the merge path

**Affected paths:** `crates/core-runtime/src/lib.rs:1774-1840` and `fixtures/m8/guest_cookie_cases.json:30-32`.

**Evidence.** The fixture describes `semicolon_value_rejected` as “A parsed cookie value containing a semicolon is invalid and is not persisted.” The test checks that the case ID exists, then invokes `valid_guest_cookie_value("bad;value")` directly. It does not pass this vector through `merge_allowlisted_guest_cookies`, which splits each raw `Set-Cookie` value at the first semicolon before calling the validator. Thus the fixture proves the helper predicate but not the fixture description's end-to-end “not persisted” behavior.

**Impact.** The test/fixture does not clearly distinguish a parsed cookie value from a raw `Set-Cookie` line, whose semicolon normally starts attributes. This can give a maintainer stronger confidence in the end-to-end guest-cookie case than the test provides. The independent Go reference `device.go` at `b4e4685d1f41246b2d418c68322853c4b88a3541`, in `captureAnonymousGuestCookies`, validates the already-parsed `http.Cookie.Value`, ignores empty/oversized/control-character/semicolon values, and normalizes allowlisted names case-insensitively.

**Required remediation / acceptance criteria.** Make the contract explicit and non-ambiguous: either rename/document this as a validator-level parsed-value test, or add separate end-to-end raw-header cases whose expected behavior follows the pinned Go parser semantics. Do not change production parsing merely to make an impossible raw-header state appear testable. The mixed-case allowlist, invalid/empty values preserving existing fields, and non-allowlisted-cookie behavior must remain covered.

## 4. Previously retained findings and non-closable gates

- **AUD-M6-007 (guest-cookie compatibility):** the implementation now normalizes allowlisted cookie names case-insensitively and ignores empty, oversized, control-character or otherwise invalid parsed values rather than erasing prior state or failing a valid response. This matches the inspected pinned Go `captureAnonymousGuestCookies` semantics at the code-contract level. The P2 test-clarity issue above should be corrected in the same remediation batch. Do not remove the retained gate from state until the independent Reviewer records acceptance of the re-audit.
- **AUD-M7-018 (Android API-23/API-24 mismatch):** the library AAR and minified Release smoke consumer both now declare `minSdk = 24`; the NDK linker configuration and README align with API 24; the exact-head Android package inspection and minified Release consumer instrumentation passed. The candidate implements the policy-permitted remediation alternative. Keep the finding pending Reviewer acceptance; no API-23 compatibility claim is made.
- **PM-FIXTURE-029_GLOBAL_AUDIT:** remains **OPEN**. The URL-guard P1 blocks this audit, and byte hashes/provenance statements do not independently prove the original authorship/source chain of every historical file.
- **AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE:** remains **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**. This report does not grant source or redistribution rights, infer maintainer authorization, or close license/NOTICE/attribution decisions.
- Release tag, public Release, public AAR/XCFramework publication and DONE remain unauthorized. Exact CI success and uploaded artifacts are not release authorization.

## 5. Required next transition

**Return to DEVELOPER** for one remediation batch on the existing `rotator/m8-full-audit-release-gates-20261208` branch and PR #8. Do not create another milestone branch/PR, force-push to evade review, merge, tag, publish, or mark DONE. After the batch, verify the exact new head and all required Rust Fast + Android/iOS Mobile Bindings jobs, then request independent AUDITOR re-review of that exact SHA.

Preserve historical counters without reset: `root_attempt_count=201`, `strategy_switch_count=33`, `infra_failure_count=1`, `same_root_failure_streak=0`. This audit did not classify any new event as an infrastructure failure. Retain the existing open gates until explicitly closed by the authorized roles.
