# Independent M8 Audit — M8-FULL-AUDIT-RELEASE-GATES-001

- Decision: **AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER**
- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: M8-FULL-AUDIT-RELEASE-GATES-001
- Audited implementation/code SHA: 81d6043c01e09326491225afee6b2a04e29990b5
- Exact documentation-bearing PR head audited: 618a884dbe1d19a6fac43fd9ed362e8115e58796
- Base/main SHA: 5bf7a6325001b95307760f2cfc32022947fa1570
- Live PR: #8, branch rotator/m8-full-audit-release-gates-20261208, OPEN, not merged
- Findings on this M8 candidate: **P0 = 0 · P1 = 2 · P2 = 0**
- Role boundary: independent AUDITOR. No candidate source, test, workflow, branch ref, PR state, merge, tag or release asset was changed by this audit.

## 1. Live repository facts and scope

A fresh GitHub read confirmed:
- main HEAD: 5bf7a6325001b95307760f2cfc32022947fa1570.
- PR #8 base: main@5bf7a6325001b95307760f2cfc32022947fa1570; head: 618a884dbe1d19a6fac43fd9ed362e8115e58796; 17 changed files, +1,845 / -21; OPEN and not merged.
- The active Milestone development branch is rotator/m8-full-audit-release-gates-20261208. Retained M6 and M7 refs belong to already merged/retired milestones; retained remote refs are not a gate and were not deleted.
- PR #8 is the only open PR. No additional active Milestone branch or slice PR was found.
- The two commits after implementation/code SHA 81d6043c01e09326491225afee6b2a04e29990b5 change only docs/PARITY_ACCEPTANCE.md (+66 lines). A live compare of 81d6043c01e09326491225afee6b2a04e29990b5 to 618a884dbe1d19a6fac43fd9ed362e8115e58796 returned exactly that one changed path; implementation, tests, fixtures, workflows and dependencies are unchanged after the code SHA.
- docs/PARITY_MATRIX.md is unchanged by this PR (current main blob: 27354bd84ee3c1fc9a62dee9c90d01c86593638d).

The full 17-path candidate diff was reviewed:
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

The changed paths do not modify the KEEP matrix or remove/relax a KEEP. M8 is scoped to the global fixture audit/verifier, synthetic provenance, the retained M6 guest-cookie compatibility follow-up, the Android API-24 package contract, and CI/evidence.

## 2. Exact-head CI and artifact evidence

All required CI was re-read from GitHub for exact PR head 618a884dbe1d19a6fac43fd9ed362e8115e58796:

| Workflow / job | Run / job | Exact head SHA | Result |
|---|---|---|---|
| Rust Fast CI — Format, Clippy, Build, Test and License | Run 48044643406 / job 147402526371 | 618a884dbe1d19a6fac43fd9ed362e8115e58796 | completed / success |
| Mobile Bindings — Android AAR (arm64-v8a + x86_64) | Run 48044643429 / job 147402527266 | 618a884dbe1d19a6fac43fd9ed362e8115e58796 | completed / success |
| Mobile Bindings — iOS 15 XCFramework (device + simulator) | Run 48044643429 / job 147402527468 | 618a884dbe1d19a6fac43fd9ed362e8115e58796 | completed / success |

Every required step in these jobs concluded successfully. Rust Fast passed the release panic/unsafe policy, Format, Clippy, workspace Build, workspace Test, parity-cli verify-m8 and cargo-deny advisories/bans/licenses/sources. The M8 verifier output reported 120 Git-blob-pinned files and M1–M7 semantic verifier success. Android passed header verification, native/M8 contract tests, AAR build/package inspection, Android emulator plus minified Release consumer smoke, and artifact upload. iOS passed header verification, native/M8 contract tests, device/simulator XCFramework build/inspection, simulator ABI/client-lifecycle smoke, and artifact upload.

Exact-run platform artifacts (these SHA-256 values identify GitHub workflow ZIP archives, not extracted package contents or published release assets):
- Android: artifact 16160499124, 2,031,124 bytes, SHA-256 c6a272ab4201d1bf36f898c50704620d4be876ce892bf1adafb01c80b078ebac.
- iOS 15 XCFramework: artifact 16161380417, 35,129,268 bytes, SHA-256 855728864cd4020329d4fe3ffd02f77c4fb226c71f9d3078d2ebd6899f436cdb.

These checks establish CI builds, tests and synthetic emulator/simulator smoke only. They do not establish physical-device operation, live-upstream parity, production credentials/signing, real DRM behaviour, production performance/RSS, or redistribution rights. The local Rust toolchain is recorded unavailable; no local cargo/rustc/rustfmt/clippy command is claimed.

## 3. Fixture manifest, provenance and verifier review

The current fixtures/m8/fixture_manifest.json is schema version 2 and declares 120 M1–M7 fixture/provenance entries. Its source map distinguishes:
- 116 inherited entries at base 5bf7a6325001b95307760f2cfc32022947fa1570;
- four M8-authored provenance supplements: m1/PROVENANCE.md, m2/PROVENANCE.md, m3/PROVENANCE.md and m7/PROVENANCE.md;
- the four supplements record origin revision 1a2876b276c724b79175cd80b82055d9e4f52c24, origin class m8_authored_supplement and present_at_base=false, with an explicit limitation that this is not proof of authorship or rights.

I independently fetched the base Git tree and compared all 120 manifest paths/blob IDs: **116 inherited entries matched the exact base-tree blob IDs; exactly the four listed supplements were absent at base**. The M8 bootstrap commit 1a2876b276c724b79175cd80b82055d9e4f52c24 has parent 5bf7a6325001b95307760f2cfc32022947fa1570 and lists those four provenance files as newly added. The revised fixtures/m8/PROVENANCE.md no longer claims the supplements existed at base and explicitly says their commit/blob identities do not establish authorship, copyright ownership or redistribution permission. AUD-M8-002 is therefore remediated.

The verifier's existing controls were reviewed: per-file 1 MiB and total 8 MiB bounds, symlink/non-file rejection, exact path-set and Git blob identity checks, M1–M7 semantic verifier calls, provenance assertions, obvious-secret marker scan, reserved-host URL scan, guest-cookie contract and Android minSdk/linker/package checks. The verifier uses no new Cargo dependency. Its current URL and secret-marker checks still have the two P1 gaps below.

The four newly added provenance supplements and fixtures/m8 files were reviewed as synthetic-boundary documentation/test data. The manifest is an exact-byte inventory, not a signature, source-authenticity proof or rights grant. The inherited corpus hashes match the base, but those hashes cannot establish original authorship or legal permission.

## 4. Findings

### AUD-M8-001 — P1 — URL scanner still fails open on JSON Unicode-escaped URL schemes

**Affected code:** crates/parity-cli/src/main.rs:1008–1035, fixture_urls_are_reserved; called while verify_m8 scans each corpus file.

**Evidence.** The remediation now handles case-insensitive HTTP(S), escaped forward slashes, wrapper punctuation and malformed literal separators. However, it only normalizes the two-character sequence backslash-plus-slash and then scans raw UTF-8 bytes for literal ASCII http/https. It does not decode JSON string escapes or inspect decoded JSON string values.

A valid JSON string can therefore encode the first scheme character or the colon as a Unicode escape:
- r#"{"url":"\u0068ttps://outside.example.net/path"}"#
- r#"{"url":"https\u003a//outside.example.net/path"}"#

After JSON decoding, each value is an ordinary https:// URL to a non-reserved host. In the stored bytes, the first representation does not contain the contiguous literal https scheme; in the second, the literal https is not followed by a literal colon. The current scanner skips these representations and can return true, so verify_m8 accepts a fixture containing an external URL. Existing tests cover uppercase schemes, escaped slashes, wrappers and malformed literal separators, but not Unicode-escaped scheme characters or separators.

**Impact.** The global fixture audit's non-reserved HTTP(S) host guard remains bypassable through ordinary, valid JSON serialization. This is a material false-negative in an M8 acceptance control, even though no such URL was observed in the unchanged inherited fixture bytes during the preceding corpus check.

**Reproduction.** Add either JSON string above to a text fixture and invoke the current fixture_urls_are_reserved guard / verify-m8 path. The scanner examines raw bytes, not the decoded JSON value, and does not reject the external host.

**Required remediation / acceptance criteria.**
1. Inspect decoded JSON string values recursively for JSON fixture files, or implement an equivalently complete escape-normalization pass before URL extraction. Do not rely only on replacing escaped slashes.
2. Detect Unicode-escaped scheme characters and delimiters, including at least \\u0068ttps and https\\u003a, and reject non-reserved authorities after decoding.
3. Fail closed for malformed or ambiguous URL-like encodings; preserve the current acceptance of reserved .invalid/.test/.example, localhost and loopback fixtures.
4. Add negative regressions for both examples above and positive regressions for their reserved-host equivalents. Retain existing uppercase, escaped-slash, wrapper and malformed-separator tests.
5. Keep all existing fixture bytes/hashes and semantic assertions unchanged unless an intentional fixture change is documented and reviewed. Re-run exact-head Rust Fast and both Mobile Bindings jobs after the batch.

### AUD-M8-004 — P1 — Obvious-secret scan misses common PEM private-key block labels

**Affected code:** crates/parity-cli/src/main.rs:1082–1089, fixture_has_obvious_secret_marker; called for every scanned corpus file by verify_m8.

**Evidence.** The current case-insensitive private-key check looks only for the contiguous marker -----begin private key. It does not match common PEM armor labels that include the key algorithm between BEGIN and PRIVATE KEY, including:
- -----BEGIN RSA PRIVATE KEY-----
- -----BEGIN EC PRIVATE KEY-----
- -----BEGIN OPENSSH PRIVATE KEY-----
- -----BEGIN DSA PRIVATE KEY-----

These standard headers do not contain the exact substring -----begin private key. A fixture containing one of these private-key blocks without one of the unrelated bearer/GitHub/AWS markers therefore passes this predicate. There are currently no findings in this audit that such a key is present in the checked-in corpus; this is a verifier false-negative, not a claim that a live key was found.

**Impact.** The global fixture guard can accept common private-key material despite the project's explicit prohibition on placing real private/signing keys in fixtures. If committed, such material could be retained in Git history and exposed to repository readers.

**Reproduction.** Pass content beginning with -----BEGIN RSA PRIVATE KEY----- (or EC/OPENSSH/DSA PRIVATE KEY) and no other marker to fixture_has_obvious_secret_marker. The current predicate returns false.

**Required remediation / acceptance criteria.**
1. Detect standard PEM private-key armor labels case-insensitively, including generic PKCS#8 PRIVATE KEY and RSA, EC, DSA and OPENSSH variants. Prefer a bounded label parser/pattern rather than a single literal substring.
2. Add regression tests for every supported private-key label and a clean synthetic PEM-like non-private-key/public-key control that must not be falsely rejected.
3. Preserve the existing bearer, GitHub token and AWS access-key marker checks. Do not weaken current fixture or secret assertions.
4. Run the M8 verifier and all exact-head Rust Fast + Android/iOS Mobile Bindings CI after the remediation.

## 5. Earlier findings and cross-milestone follow-ups

- **AUD-M8-002 — CLOSED by this audit.** Manifest schema v2 and source_map now distinguish the 116 inherited files from four M8-created supplements. The base-tree blob comparison and bootstrap commit parent/file list independently confirm the distinction.
- **AUD-M8-003 — CLOSED by this audit.** guest_cookie_cases.json now labels the semicolon case as an already-parsed cookie-value validator case and explicitly says it does not model raw Set-Cookie parsing. The Rust test and production merge path make that distinction; no production parser change was made merely to force an impossible raw-header state.
- **AUD-M6-007 — technical remediation verified; Reviewer disposition still required.** The Rust path now canonicalizes only the three allowlisted names with ASCII-case-insensitive matching, ignores empty/oversized/control-character/invalid parsed values without failing the response or erasing the current profile value, and continues to ignore non-allowlisted cookies. The M8 test exercises mixed-case names, empty, oversized and control-character values through the merge path, with the semicolon case explicitly at parsed-value validator level. The pinned Go device.go at b4e4685d1f41246b2d418c68322853c4b88a3541 implements matching case-insensitive allowlist and invalid/empty parsed-value ignore semantics. Keep AUD-M6-007 pending until the independent Reviewer records its formal disposition.
- **AUD-M7-018 — technical remediation verified; Reviewer disposition still required.** The Android library and minified Release smoke consumer both declare minSdk 24; the NDK linker drivers, README and verify-m8 package invariant agree on API 24 and the two supported ABIs. Exact-head Android package build, inspection and emulator/minified Release consumer smoke passed. Keep AUD-M7-018 pending until the independent Reviewer formally accepts the chosen API-24 alternative.
- **PM-FIXTURE-029_GLOBAL_AUDIT remains OPEN.** The two P1 verifier gaps prevent completion of the global fixture audit. Even after technical fixes, Git blob identities and developer-authored provenance notes do not independently prove every historical file's original authorship or reuse rights.
- **AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION.** docs/RELEASE_RIGHTS_INVENTORY.md explicitly leaves Go source/reuse, GPL reference, fixture origin, resolved dependency/build-tool licensing, NOTICE/attribution and maintainer authorization pending. Root MIT license and cargo-deny success do not grant upstream-source or fixture redistribution rights.

## 6. Required next transition

Return to **DEVELOPER** for one complete remediation batch on the existing branch rotator/m8-full-audit-release-gates-20261208 and PR #8:
1. Close AUD-M8-001 by scanning decoded JSON string values / Unicode escapes and adding the specified regressions.
2. Close AUD-M8-004 by extending private-key marker detection and adding PEM-label regressions.
3. Preserve the closed AUD-M8-002/AUD-M8-003 fixes, all existing KEEP assertions, fixture hashes and scope. Do not create a slice branch or another PR.
4. After the atomic batch, verify the exact new PR head and all Rust Fast + Android + iOS job steps/logs, then request a fresh independent AUDITOR review of that exact SHA.

Do not merge, force-update/repoint refs, delete branches to unblock the workflow, tag, publish AAR/XCFramework assets, create a public Release or mark DONE. Retired M6/M7 ref cleanup remains deferred and is not a gate.

Preserve the live monotonic counters without reset: root_attempt_count=204, strategy_switch_count=34, infra_failure_count=1, same_root_failure_streak=0. This audit observed no Runner/GitHub/network service failure and increments no infrastructure-failure counter. No local Rust toolchain was available, so all test/build claims above are from exact-head GitHub CI only.