# Independent M8 Audit — M8-FULL-AUDIT-RELEASE-GATES-001

- Decision: **AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER**
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: M8-FULL-AUDIT-RELEASE-GATES-001
- Audited implementation/code SHA: 630aa127f06dcfa6b249791136454c0c27cb013f
- Exact documentation-bearing PR head audited: f833c38550c19212035f5996ac2e084ebbb92c94
- Base/main SHA: 5bf7a6325001b95307760f2cfc32022947fa1570
- Live PR: #8, rotator/m8-full-audit-release-gates-20261208, OPEN, not merged
- Current-candidate findings: **P0 = 0 · P1 = 2 · P2 = 1**
- Role boundary: independent AUDITOR. No production code, tests, fixture bytes, workflow, branch ref, PR state, merge, tag or release asset was changed by this audit.

## 1. Live repository facts and reviewed scope

A final live GitHub recheck immediately before this report confirmed:

| Item | Verified live value |
|---|---|
| main HEAD | 5bf7a6325001b95307760f2cfc32022947fa1570 |
| rotator-state HEAD before this audit record | 6332b8f922755d5e3b981c1c7d1de8f586b0c3fe |
| Active M8 branch HEAD | f833c38550c19212035f5996ac2e084ebbb92c94 |
| PR #8 | OPEN, not merged, non-draft |
| PR base | main@5bf7a6325001b95307760f2cfc32022947fa1570 |
| PR head | f833c38550c19212035f5996ac2e084ebbb92c94 |
| PR diff | 17 files, +2,164 / -21 |
| Open PR inventory | PR #8 is the only open PR |

The branch inventory contains the two resident refs main and rotator-state, the single active M8 branch, and retained M6/M7 refs belonging to closed, merged and retired Milestones. M6/M7 ref cleanup remains deferred and is not a gate. No ref was deleted, force-updated or repointed.

The complete 17-path M8 PR diff was re-read. It covers:
- .github/workflows/mobile-bindings-ci.yml
- .github/workflows/rust-ci.yml
- bindings/android/README.md
- bindings/android/beixiaoguo-core/build.gradle.kts
- bindings/android/release-aar-smoke/build.gradle.kts
- crates/core-runtime/src/lib.rs
- crates/parity-cli/src/main.rs
- crates/parity-cli/tests/cli.rs
- docs/PARITY_ACCEPTANCE.md
- docs/RELEASE_RIGHTS_INVENTORY.md
- fixtures/m1/PROVENANCE.md
- fixtures/m2/PROVENANCE.md
- fixtures/m3/PROVENANCE.md
- fixtures/m7/PROVENANCE.md
- fixtures/m8/PROVENANCE.md
- fixtures/m8/fixture_manifest.json
- fixtures/m8/guest_cookie_cases.json

The PR does not modify docs/PARITY_MATRIX.md or remove/relax a KEEP. Its implementation scope remains the M8 fixture verifier/provenance work, the retained M6 guest-cookie follow-up, Android AAR API-level alignment, and corresponding CI/evidence.

## 2. Exact documentation-head CI and artifact evidence

GitHub workflow runs were queried for the exact current PR head f833c38550c19212035f5996ac2e084ebbb92c94. All required jobs and relevant steps completed successfully.

| Workflow / job | Run / job | Exact head SHA | Result |
|---|---|---|---|
| Rust Fast CI — Format, Clippy, Build, Test and License | 48052473169 / 147429437586 | f833c38550c19212035f5996ac2e084ebbb92c94 | completed / success |
| Mobile Bindings — Android AAR (arm64-v8a + x86_64) | 48052473156 / 147429438158 | f833c38550c19212035f5996ac2e084ebbb92c94 | completed / success |
| Mobile Bindings — iOS 15 XCFramework (device + simulator) | 48052473156 / 147429438594 | f833c38550c19212035f5996ac2e084ebbb92c94 | completed / success |

Rust Fast step evidence:
- release panic/unsafe policy, Format, Clippy, Build and Test all succeeded;
- M8 fixture provenance and Android package contract verifier succeeded;
- cargo-deny advisories, bans, licenses and sources all reported ok;
- the job log contains 12 workspace test summaries totaling **265 passed / 0 failed**;
- verify-m8 reported 120 Git-blob-pinned files, M1–M7 semantic verifier success, provenance/secret/URL scan, guest-cookie cases and Android API-24 package contract.

Android step evidence:
- pinned header generator and exported header-symbol verification succeeded;
- native and M8 fixture contract tests succeeded;
- AAR build and package inspection succeeded;
- Android emulator plus minified Release AAR consumer smoke succeeded;
- artifact upload succeeded.

iOS step evidence:
- pinned header generation/symbol verification and native/M8 fixture tests succeeded;
- iOS 15 device/simulator XCFramework build and inspection succeeded;
- simulator ABI/client-lifecycle smoke succeeded;
- artifact upload succeeded.

Exact-run Mobile Bindings artifacts, both live and unexpired when checked:
- Android AAR ZIP: artifact 16164466412, 2,031,124 bytes, SHA-256 c11e053451ac2222f63f8c4838ce05835c8193d9cc352a3f71e33e4f84ee8995.
- iOS 15 XCFramework ZIP: artifact 16164339123, 35,129,262 bytes, SHA-256 0cf3ea45626f58fae87191ce4cfd74145d324d685abb64298660ba262acf2a4c.

The SHA-256 values above identify the uploaded GitHub workflow ZIP archives, not extracted AAR/XCFramework payloads or published Release assets. Artifact metadata binds both archives to run 48052473156 and exact head f833c38550c19212035f5996ac2e084ebbb92c94. No public Release/tag or distributable assets were created.

The local Rust toolchain remains unavailable in this execution environment. No local cargo/rustc/rustfmt/clippy command is claimed; build/test conclusions above are from the exact-head GitHub CI jobs.

## 3. Findings

### AUD-M8-001 — P1 — URL scan can be bypassed by JSON-encoded JSON containing a Unicode-escaped URL

**Affected code:** crates/parity-cli/src/main.rs:1083-1212 and 1214-1242; the guard is invoked by verify_m8 while scanning each manifest file at lines 1443-1448.

**What the remediation fixed.** The current code handles direct JSON Unicode escapes, escaped slashes, upper-case schemes, nested JSON arrays/objects, wrapper punctuation, malformed escape handling, reserved test hosts and loopback addresses. The newly added direct Unicode-escape regressions cover the ordinary single-JSON-layer cases.

**Residual defect.** The decoder operates once on the entire file. For valid JSON, fixture_json_strings_are_reserved recursively scans an already-decoded Value, but the Value::String arm calls only fixture_url_text_is_reserved. It does not run the escape decoder on each string and does not parse a string that itself contains serialized JSON. Therefore a valid outer JSON fixture can contain an inner JSON document as a string; the outer decoder turns the escaped backslash pair into a literal backslash-u sequence, and the string-level scan does not decode or parse the inner document.

**Reproduction.** The following is valid outer JSON fixture text:

{"payload":"{\"url\":\"\\u0068ttps://outside.example.net.evil/path\"}"}

After parsing the outer JSON once, payload contains the inner JSON text with a Unicode-escaped first scheme character. Parsing payload as JSON produces the ordinary URL https://outside.example.net.evil/path. The current one-layer scan does not see a literal http/https scheme in the raw fixture or decoded outer scan view, and fixture_json_strings_are_reserved does not parse the JSON text held inside the string. The guard can therefore return true for this non-reserved external URL. The host intentionally does not end in any reserved suffix.

**Impact.** The global M8 fixture URL invariant can be bypassed by a plausible nested-JSON representation. This is a false negative in an acceptance control used to keep non-reserved upstream URLs out of the fixture corpus. No such URL was observed in the checked-in corpus during this audit; this is a verifier weakness, not a claim that a live URL was found.

**Required remediation / acceptance criteria.**
1. Make URL scanning cover JSON strings that themselves contain serialized JSON, with a strict bounded decode/parse depth and size so the verifier remains resource-bounded. An equivalent fail-closed strategy is acceptable if it rejects ambiguous nested escape sequences.
2. Apply the same decoded-string scanning to object keys and values, arrays, and nested JSON-string content; do not rely solely on the one-time whole-file decoding pass.
3. Add a negative unit regression using the exact outer JSON sample above and a positive control containing a nested JSON string whose decoded URL has a reserved host.
4. Retain all current direct-Unicode, uppercase, escaped-slash, wrapper, malformed-input and reserved-host tests.
5. Preserve the 116 inherited fixture bytes and current manifest identity unless any intentionally changed fixture is separately documented and re-pinned. Re-run exact-head Rust Fast and both platform jobs after the batch.

### AUD-M8-004 — P1 — Secret-marker scan misses a valid JSON-escaped PEM private-key header

**Affected code:** crates/parity-cli/src/main.rs:1245-1293; verify_m8 calls fixture_has_obvious_secret_marker on raw UTF-8 content at lines 1437-1442.

**What the remediation fixed.** The current label parser detects case-insensitively the common raw PEM labels PRIVATE KEY, ENCRYPTED PRIVATE KEY, RSA PRIVATE KEY, EC PRIVATE KEY, DSA PRIVATE KEY and OPENSSH PRIVATE KEY. Existing raw marker checks for Authorization: Bearer, github_pat_, ghp_ and AKIA remain intact. Raw public-key/certificate controls are not rejected.

**Residual defect.** fixture_has_obvious_secret_marker lowercases and scans the raw file bytes only. It does not inspect decoded JSON string values or keys. A valid JSON fixture can encode each dash of a PEM header as a JSON Unicode escape; after an ordinary JSON parse, the value is a standard PEM private-key block, but the current raw marker scan sees no contiguous BEGIN marker.

**Reproduction.** This is valid JSON text; the header is reconstructed by one JSON parse:

{"key":"\\u002d\\u002d\\u002d\\u002d\\u002dBEGIN RSA PRIVATE KEY\\u002d\\u002d\\u002d\\u002d\\u002d\\nMII...synthetic-marker-only\\n"}

The raw fixture does not contain the literal -----BEGIN RSA PRIVATE KEY----- sequence, so the current fixture_has_obvious_secret_marker predicate returns false. Parsing the JSON value produces a string whose first line is -----BEGIN RSA PRIVATE KEY-----. The sample uses a synthetic placeholder and contains no real key material.

**Impact.** A fixture can carry ordinary PEM private-key material in a valid JSON representation while passing the verifier's explicit private-key marker guard. If a real key were committed in this form, it could be preserved in Git history and exposed to repository readers. No actual private key was found or is alleged to be present in the checked-in corpus.

**Required remediation / acceptance criteria.**
1. Apply bounded JSON escape decoding to string values/object keys before secret-marker checks, or fail closed on escaped-dash patterns that can reconstruct a PEM armor delimiter.
2. Add regressions for JSON-escaped generic, RSA, EC, DSA, encrypted and OpenSSH private-key labels. The tests must parse only synthetic placeholder text and must not include real key material.
3. Retain negative controls for PUBLIC KEY, CERTIFICATE and ordinary documentation text, plus existing bearer/GitHub/AWS marker checks.
4. Keep decode/scan work bounded by the existing per-file/corpus limits and avoid printing candidate secret contents in errors or logs.
5. Re-run verify-m8 and exact-head Rust Fast + Android/iOS Mobile Bindings CI after the remediation.

### AUD-M6-007 — P2 — Raw Set-Cookie splitting still differs from the pinned Go Response.Cookies value semantics

**Affected code:** crates/core-runtime/src/lib.rs:1275-1315, especially lines 1299-1304. Pinned Go reference: xiaobei206/beixiaoguo-core at b4e4685d1f41246b2d418c68322853c4b88a3541, device.go:579-597 (file blob 6526a709dd4b05ff8e6ef15bcbc8b2a45fef4c3c).

**What the remediation fixed.** The candidate now matches the previously identified requirements for case-insensitive matching of only the three allowlisted names, ignoring empty/oversized/control-character/semicolon-invalid values without clearing existing state or failing an otherwise valid response, and ignoring unrelated cookies. AUD-M6-007 has not yet been closed by the independent Reviewer.

**Residual compatibility difference.** The Go helper consumes parsed http.Cookie values from response.Cookies(). Rust instead splits the raw Set-Cookie header at the first semicolon and trims the extracted text. These are not equivalent for valid quoted cookie values. For Set-Cookie: ttreq="quoted-value"; Path=/, Go's response.Cookies() exposes Cookie.Value as quoted-value (the surrounding quote delimiters are removed). The Rust code stores the quote characters as part of profile.ttreq because the split/trim path does not unquote a valid cookie value. A subsequent request can therefore send a different cookie value from the Go implementation. The same .trim() also strips leading value whitespace that Go's parsed Cookie.Value preserves.

**Reproduction.**
- Input header: Set-Cookie: ttreq="quoted-value"; Path=/
- Pinned Go path: response.Cookies() -> Cookie{Name: "ttreq", Value: "quoted-value"}; captureAnonymousGuestCookies stores quoted-value.
- Current Rust path: split_once('='), split(';'), trim -> the stored value remains "quoted-value" including the quote delimiters.

The Go result was independently corroborated by exercising Go's standard-library http.Response.Cookies parser. This does not claim that a live upstream currently emits this exact representation.

**Impact.** The previous invalid-value remediation is materially present, but the guest-cookie compatibility KEEP is not yet fully equivalent for quoted Set-Cookie values. This is an edge-case parity defect and remains P2, not a claim of a broad runtime outage.

**Required remediation / acceptance criteria.**
1. Parse Set-Cookie values with semantics equivalent to the pinned Go response.Cookies() path before applying the Rust allowlist/length/control-character rules. Do not merely trim raw header text.
2. Add synthetic integration cases for quoted and unquoted values, leading/trailing whitespace, attributes, case-insensitive names, empty/oversized/control-character values, and preservation of existing profile values.
3. Assert the resulting DeviceProfile values match the pinned Go behavior for each case. Keep all existing tests and KEEP assertions.
4. Continue to require independent Auditor and Reviewer disposition before marking AUD-M6-007 closed.

## 4. Other gates and cross-Milestone findings

### Prior M8 findings AUD-M8-002 and AUD-M8-003

Both remain closed as recorded by the preceding independent audit:
- AUD-M8-002: the schema-v2 manifest distinguishes 116 inherited entries from four M8-authored provenance supplements. I independently compared all 116 inherited Git blob IDs with the exact base Git tree: all 116 matched, all four supplements were absent at base, and there are no duplicate manifest paths. The source map correctly labels the supplements and disclaims authorship/rights proof.
- AUD-M8-003: the semicolon case is explicitly described as a validator-level test for an already-parsed cookie value. The test no longer overstates raw Set-Cookie end-to-end coverage.

### AUD-M7-018 — API-24 package alternative technically verified

The accepted remediation alternative is implemented consistently:
- Android AAR Gradle config and minified Release smoke consumer both declare minSdk = 24.
- The two Rust NDK linker drivers explicitly target API 24: aarch64-linux-android24-clang and x86_64-linux-android24-clang.
- The README says API 24 is the package minimum and documents arm64-v8a/x86_64.
- The build script inspects both packaged ABI JNI libraries and rejects absolute DT_NEEDED paths.
- verify-m8 enforces the API-24 package/linker/docs contract.
- Exact-head Android AAR build/package inspection and Android emulator minified Release consumer smoke passed.

This satisfies the previously accepted alternative of raising/documenting the package minimum to API 24 and validating the package contract. No API-23 crash is claimed or needed for that alternative. Technical remediation is verified; the independent Reviewer should record the formal AUD-M7-018 disposition rather than leaving it silently closed by the developer.

### Global fixture audit and Release rights

PM-FIXTURE-029_GLOBAL_AUDIT remains OPEN. The exact 120-file manifest inventory is internally consistent and all 116 inherited blob IDs match the base tree. The four supplements are accurately distinguished. However, Git blob IDs establish byte identity, not authorship, original source provenance, copyright ownership or reuse permission. The two P1 verifier gaps above also prevent a complete technical acceptance of the global guard.

AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. docs/RELEASE_RIGHTS_INVENTORY.md records unresolved Go source/reuse rights, GPL reference source-diff/similarity review, per-fixture origin, resolved dependency/build-tool license review, NOTICE/attribution assessment and maintainer authorization. The root MIT license and cargo-deny result do not grant upstream-source or fixture redistribution rights. The Rust cargo-deny run does not by itself complete the Android/Gradle dependency and build-tool license/NOTICE inventory.

No Release, tag, publication, AAR/XCFramework distribution or DONE status is authorized by this audit.

## 5. Decision and required next transition

Return to **DEVELOPER** for one consolidated remediation batch on the existing branch rotator/m8-full-audit-release-gates-20261208 and existing PR #8:

1. Close residual AUD-M8-001 by scanning bounded nested JSON-string content and adding the nested-JSON external/reserved URL regressions.
2. Close residual AUD-M8-004 by scanning decoded JSON strings/object keys for PEM markers and adding escaped-label negative tests plus public-key/certificate controls.
3. Complete the M6 guest-cookie parser parity follow-up for quoted values and whitespace under AUD-M6-007, preserving the already-fixed case-insensitive allowlist and invalid-value preservation behavior.
4. Preserve AUD-M8-002/AUD-M8-003 fixes, the 116 inherited fixture bytes, all existing KEEPs, manifest integrity, and current Release-rights boundaries. Do not add a branch, slice PR or second M8 PR.
5. After the atomic remediation batch, verify the exact new PR head, all Rust Fast and Android/iOS jobs and their relevant logs/artifacts, then request a fresh independent AUDITOR re-review of that exact SHA.

This report does not authorize merge, tag, Release, publication or DONE. Retired M6/M7 branch cleanup remains deferred and is not a gate.

Counters are preserved without reset or increment: root_attempt_count=205, strategy_switch_count=34, infra_failure_count=1, same_root_failure_streak=0, last_deep_replan_at_root_attempt_count=204. This audit found no Runner/GitHub/network infrastructure failure. The local Rust toolchain was unavailable; no local Cargo test/build result is claimed.
