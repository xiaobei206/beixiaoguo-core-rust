# Independent M8 Audit — M8-FULL-AUDIT-RELEASE-GATES-001

- Decision: **AUDIT_PASS_WITH_P2_FOLLOW_UP**
- Audit counts: **P0 = 0 · P1 = 0 · P2 = 1**
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Audited implementation/code SHA: `97ca3a392391449e572501e9412d7d97128b3a43`
- Exact documentation-bearing PR head: `ce07b83ea9eb59d271527229a5d1999ba1322518`
- Base/main SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Audit checked: 2026-12-08; report is bound to the live refs and exact CI evidence below.
- Role boundary: independent AUDITOR. No production code, tests, fixtures, workflows, PR branch/head, merge, tag or Release asset were modified by this audit. Only the audit report, handoff and Rotator state are being written to `rotator-state`.

## 1. Live repository facts and exact candidate identity

A live recheck confirmed:

| Item | Verified value |
|---|---|
| `main` HEAD | `5bf7a6325001b95307760f2cfc32022947fa1570` |
| `rotator-state` HEAD before this audit checkpoint | `537b2a07942655f882670746aae395de79f64446` |
| Active M8 branch | `rotator/m8-full-audit-release-gates-20261208` |
| Active M8 branch HEAD / PR #8 head | `ce07b83ea9eb59d271527229a5d1999ba1322518` |
| PR #8 | OPEN, non-draft, not merged |
| PR base | `main@5bf7a6325001b95307760f2cfc32022947fa1570` |
| PR diff | 17 files, +2,519 / -28 |
| Open PR inventory | PR #8 is the only open PR |
| Current active Milestone branches | One: M8 branch above |

Remote branch inventory also contains the retained M6 and M7 branch refs. Their PRs are merged/retired; retaining those refs is not a gate and no cleanup operation is required for this handoff. No branch was deleted, force-updated or repointed.

The M8 implementation/code SHA is `97ca3a392391449e572501e9412d7d97128b3a43`. GitHub compare confirms the current documentation head is one commit ahead of that code SHA, with exactly one changed path: `docs/PARITY_ACCEPTANCE.md`. No implementation, test, fixture, workflow or dependency file changed after the code SHA. `docs/PARITY_MATRIX.md` is unchanged at blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`; no KEEP row was removed or weakened.

The full current PR patch was re-read. Its 17 files cover the two CI workflows, the Android API-24 package contract, `core-runtime` guest-cookie compatibility/tests, `parity-cli` M8 verifier/tests, the acceptance and rights inventory, four M8-authored provenance supplements, and the M8 manifest/provenance/guest-cookie fixture. The diff does not expand into unrelated runtime, media, ABI or FFI production implementation paths.

## 2. Exact-SHA CI and artifact evidence

All three required jobs completed successfully against the exact current PR head `ce07b83ea9eb59d271527229a5d1999ba1322518`.

| Workflow / job | Run / job | Exact head SHA | Result |
|---|---|---|---|
| Rust Fast CI — Format, Clippy, Build, Test and License | [Run 48061740183](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48061740183), job `147461292157` | `ce07b83ea9eb59d271527229a5d1999ba1322518` | completed / success |
| Android AAR (arm64-v8a + x86_64) | [Mobile Bindings run 48061740198](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48061740198), job `147461292738` | `ce07b83ea9eb59d271527229a5d1999ba1322518` | completed / success |
| iOS 15 XCFramework (device + simulator) | [Mobile Bindings run 48061740198](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48061740198), job `147461293378` | `ce07b83ea9eb59d271527229a5d1999ba1322518` | completed / success |

The implementation/code SHA itself also has exact-head successful candidate runs: Rust Fast run `48059799106` / job `147454621810`, and Mobile Bindings run `48059799145` / Android job `147454776557` / iOS job `147454777313`, all on `97ca3a392391449e572501e9412d7d97128b3a43`.

### Rust Fast CI

The full current docs-head job log was retrieved. Release panic/unsafe policy, Format, Clippy, workspace Build, workspace Test, `parity-cli verify-m8`, and cargo-deny all completed successfully. The 11 non-empty workspace test summaries total **268 passed / 0 failed**. The verifier reports M1–M7 semantic verifiers, all 120 Git-blob-pinned fixture entries, provenance/secret/URL checks, guest-cookie cases, and Android API-24 package-contract checks passed. Cargo-deny reported advisories, bans, licenses and sources all `ok`.

### Android

The full Android job log was retrieved. Generated C header declarations and ABI/`BxgHostCallbacks` layout checks passed; native/M8 contract tests passed; `arm64-v8a` and `x86_64` AAR packaging and JNI dynamic-dependency inspection passed; the minified Release consumer ran on the Android emulator and reported `OK (2 tests)` and `INSTRUMENTATION_CODE: -1`; artifact upload completed successfully.

Exact-run archive: artifact `16167653217`, `beixiaoguo-core-android-aar`, **2,031,172 bytes**, SHA-256 `1da0c834f8a54b0b6bb3a78020d49d798ccbe96f5d14ec0c82bc166bdb69d0ec`, attached to run `48061740198` and exact head `ce07b83ea9eb59d271527229a5d1999ba1322518`.

### iOS 15

The full iOS job log was retrieved. Header/ABI checks passed, `core-ffi` tests reported **27 passed / 0 failed**, `core-runtime` tests reported **17 passed / 0 failed**, the iOS 15 device/simulator XCFramework build/inspection passed, and the simulator smoke passed ABI, ProfileJSON, Cancel and close/drain checks. Artifact upload completed successfully.

Exact-run archive: artifact `16168601867`, `beixiaoguo-core-ios15-xcframework`, **35,134,476 bytes**, SHA-256 `86e6c5651df23f1f85313d63a971f8af1c2bfbb6717a0ab26c227f0e6ac03607`, attached to run `48061740198` and exact head `ce07b83ea9eb59d271527229a5d1999ba1322518`.

Both artifact records were re-read from GitHub and were not expired at the audit check. These digests identify uploaded workflow ZIP archive bytes only, not extracted AAR/XCFramework payloads or published Release assets. This execution environment does not have the local Rust/Cargo/Gradle/Xcode toolchains; no local command or local-build success is claimed.

## 3. Prior audit findings independently rechecked

### AUD-M8-001 — P1 — CLOSED / FIX VERIFIED

The previous nested-JSON URL escape bypass is addressed in `crates/parity-cli/src/main.rs`. The current verifier scans raw and decoded text; parses nested serialized JSON found in string values and keys; recursively checks object keys/values and arrays; bounds nested parsing to depth 8 and string/file work to 1 MiB; and fails closed on malformed URL-adjacent escapes, ambiguous escaped JSON-looking text and depth exhaustion.

Fresh regression tests rechecked in the current diff include:

- `m8_fixture_url_guard_scans_nested_json_strings_and_keys`: the prior escaped external URL reproduction fails, the corresponding nested object-key reproduction fails, a nested reserved-host control passes, and excessive nesting fails closed.
- `m8_fixture_url_guard_rejects_json_unicode_escaped_external_urls`: direct escaped scheme/colon and malformed escape cases are rejected.
- `m8_fixture_url_guard_accepts_unicode_escaped_reserved_hosts`, plus existing uppercase, escaped-slash, malformed URL, wrapper-punctuation and reserved/loopback controls.

The exact current-head Rust and both platform jobs all execute the M8 verifier and passed. I found no remaining reproducer for the previous finding in the reviewed implementation/tests.

### AUD-M8-004 — P1 — CLOSED / FIX VERIFIED

The secret-marker guard now runs a bounded recursive scan across raw and JSON-decoded text, including nested JSON string values and object keys. `fixture_contains_pem_private_key_header` recognizes standard generic, encrypted, RSA, EC, DSA and OpenSSH private-key armor labels case-insensitively. Nested JSON decode/scan respects the depth and size bounds. Existing marker checks for Authorization Bearer, `github_pat_`, `ghp_` and `AKIA` remain enabled.

Fresh tests rechecked include `m8_secret_guard_detects_common_pem_private_key_labels`, `m8_secret_guard_detects_unicode_escaped_pem_labels_in_json`, `m8_secret_guard_does_not_reject_public_key_or_certificate_controls`, and `m8_secret_guard_preserves_existing_credential_marker_checks`. They cover all six requested private-key labels in values, nested JSON and keys, with PUBLIC KEY/CERTIFICATE and ordinary-documentation negative controls. All values are synthetic markers, not real key material. No logging of candidate secret contents was added.

The exact current-head Rust and platform verifier/test jobs passed. I found no remaining reproducer for the prior JSON-escaped PEM-header bypass in the reviewed implementation/tests.

### AUD-M6-007 — P2 — TECHNICALLY REMEDIATED; FORMAL REVIEWER DISPOSITION PENDING

The candidate now parses the first Set-Cookie name/value pair in a manner aligned with the pinned Go behavior before applying the guest-cookie allowlist and preservation/size rules. The comparison used pinned Go Core source `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`, `device.go` blob `6526a709dd4b05ff8e6ef15bcbc8b2a45fef4c3c`, together with Go 1.26.0 `net/http/cookie.go` and `net/textproto/textproto.go` parser behavior.

Independent code review confirms the Rust helper trims the ASCII whitespace accepted by Go's `textproto.TrimString`, trims the cookie pair/name, removes matching quote delimiters before exposing the value, preserves whitespace inside quotes and leading value whitespace after `=`, excludes cookie attributes after the first semicolon, and rejects invalid cookie octets. It updates only `ttreq`, `store-region` and `store-region-src` case-insensitively; empty, oversized, control-character or invalid values are ignored without erasing previous values or failing an otherwise valid response; unrelated cookie names are ignored.

The `fixtures/m8/guest_cookie_cases.json` vectors and `core-runtime` tests exercise quoted/unquoted values, quotes and inner whitespace, leading/trailing whitespace, attributes, invalid backslash values, mixed-case names, empty/oversized/control values, unrelated names, 4096-byte cap and preservation. Current Rust and both platform CI jobs passed. The compatibility defect is technically fixed; the independent Reviewer must record the final disposition rather than silently treating this report as a Reviewer decision.

### AUD-M8-002 / AUD-M8-003 — PREVIOUSLY CLOSED CORRECTIONS PRESERVED

I independently compared the current M8 manifest to live recursive Git trees for base `5bf7a6325001b95307760f2cfc32022947fa1570` and current candidate head `ce07b83ea9eb59d271527229a5d1999ba1322518`. Neither tree response was truncated. The manifest has 120 entries: 116 inherited M1–M7 files and four M8-authored provenance supplements. All 116 inherited blob IDs match the exact base and current candidate trees; all four supplements are absent at base and match their current candidate blob IDs; all 120 paths exist, with no manifest-path mismatch or extra file under the inventoried M1–M7 fixture directories.

The source-map continues to identify the base revision and M8 bootstrap commit `1a2876b276c724b79175cd80b82055d9e4f52c24`, and disclaims that blob identities prove authorship or redistribution rights. The semicolon case remains explicitly described as a validator-level already-parsed value case, not an assertion that raw Set-Cookie parsing accepts embedded semicolons. No inherited fixture bytes or manifest entries changed in the remediation batch.

### AUD-M7-018 — API-24 package alternative — TECHNICALLY VERIFIED; REVIEWER DISPOSITION PENDING

The Android library and minified Release smoke consumer both declare `minSdk = 24`; the package README documents API 24 and the `arm64-v8a`/`x86_64` ABI set; the build script's native-linker/API contract is enforced by `verify-m8`; generated header/ABI checks, AAR packaging/JNI inspection and the emulator minified Release consumer smoke all passed at the exact docs head. This satisfies the selected alternative of raising/documenting the supported minimum to API 24; no API-23 physical-device claim is made. The independent Reviewer must formally disposition the retained finding.

## 4. Safety, KEEP, scope and limits

- The current full PR diff does not edit `docs/PARITY_MATRIX.md`, remove/alter a KEEP, delete tests, weaken assertions, relax a verifier, add a dependency, or introduce code from an unrelated crate. The prior closed M8 corrections are preserved, and current Rust CI runs all M1–M7 semantic verifiers plus M8 verification.
- URL/private-key scans and the Git-blob-pinned manifest provide bounded automated checks, not complete proof that every historical fixture is originally authored, legally reusable or free of every possible secret representation. The exact manifest confirms byte identity, not authorship/copyright/provenance rights.
- `docs/RELEASE_RIGHTS_INVENTORY.md` remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. `PM-FIXTURE-029_GLOBAL_AUDIT` and `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` are not closed by this technical audit. Upstream Go-source/reuse rights, GPL-reference clean-room/similarity review, per-fixture original provenance, Android/Gradle/build-tool and transitive license/NOTICE attribution assessment, and maintainer authorization remain unresolved.
- No live upstream interoperability, production credentials/signing, physical-device operation, DRM behavior, measured production performance/RSS or redistribution rights are established by these GitHub Actions/synthetic tests.
- No merge, tag, public AAR/XCFramework, GitHub Release, public SDK asset or DONE status is authorized by this Auditor report. A successful Reviewer decision can advance at most to technical `RELEASE_CANDIDATE`; source-rights and published-asset gates remain separate.

## 5. P2 finding

### AUD-M8-005 — P2 — Release-rights inventory retains a stale AUD-M6-007 status label

**Path/line:** `docs/RELEASE_RIGHTS_INVENTORY.md:46`.

**Evidence:** The inventory currently labels the item `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED` while the same sentence says that developer remediation is present. This audit now independently verifies that the quoted-cookie and whitespace defect is technically remediated by the current candidate and CI. The status label is no longer accurate and can mislead the next release-gate reader, even though the formal independent Reviewer disposition remains pending.

**Impact:** Inconsistent audit-state reporting; not a remaining runtime P1/P0 defect and not a reason to mark source rights approved.

**Required correction/acceptance:** Before final M8 Reviewer closure, change the label to `AUD-M6-007_TECHNICALLY_REMEDIATED_PENDING_REVIEWER_DISPOSITION` (or equivalent accurate wording), retain the requirement for formal Reviewer disposition, and keep the global source-rights inventory OPEN. Owner: DEVELOPER. Target: M8 final technical acceptance. Verification: the inventory no longer describes the technically verified remediation as not fixed; no production/test change is required for this wording correction. The Reviewer may require the correction or explicitly accept this P2 with the stated owner, target and verification condition.

## 6. Decision and handoff

**Decision: `AUDIT_PASS_WITH_P2_FOLLOW_UP` — P0 = 0, P1 = 0, P2 = 1.** The previously reported P1 technical findings `AUD-M8-001` and `AUD-M8-004` are fixed and verified; `AUD-M6-007` is technically remediated, pending formal Reviewer disposition. No unresolved P0/P1 was found in the re-reviewed remediation diff.

Next role: an independent REVIEWER. The Reviewer must re-read live `main`, `rotator-state`, PR #8 diff/head, this report and exact-head CI; decide whether to require or explicitly accept P2 `AUD-M8-005`; formally disposition `AUD-M6-007` and `AUD-M7-018`; and confirm the retained rights/fixture gates remain open. Do not interpret this audit as merge, tag, Release, distribution or DONE approval.