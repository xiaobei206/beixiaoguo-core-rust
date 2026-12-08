# M8 Full Audit / Release Gates — Developer to Independent Auditor

- Handoff state: **READY FOR FRESH INDEPENDENT AUDIT**. This is developer evidence only, not an audit conclusion, Reviewer decision, merge authorization, legal rights grant, or release authorization.
- Checked: 2026-12-08 (UTC).
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Active branch: `rotator/m8-full-audit-release-gates-20261208`
- PR: [#8](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/8) — **OPEN, not merged**.
- Base/main SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Implementation/code SHA: `81d6043c01e09326491225afee6b2a04e29990b5`
- Exact documentation-bearing PR head exercised by current CI: `618a884dbe1d19a6fac43fd9ed362e8115e58796`
- PR diff: **17 files, +1,845 / -21**. The PR patch is confined to the M8 candidate paths; `docs/PARITY_MATRIX.md` is unchanged.
- Comparison from code SHA to current PR head confirms the two intervening commits change only `docs/PARITY_ACCEPTANCE.md`; no implementation, fixture, workflow, or dependency changes occurred after `81d6043c01e09326491225afee6b2a04e29990b5`.

## Exact-head CI evidence

Both required workflows have been re-read from GitHub and are **completed / success on exact PR head `618a884dbe1d19a6fac43fd9ed362e8115e58796`**:

| Workflow / job | Run / job | Exact head SHA | Result |
|---|---|---|---|
| Rust Fast CI | Run [48044643406](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48044643406), job `147402526371` | `618a884dbe1d19a6fac43fd9ed362e8115e58796` | Completed/success. Release panic/unsafe policy, Format, Clippy, workspace Build, workspace Test, `parity-cli verify-m8`, and cargo-deny advisories/bans/licenses/sources all succeeded. |
| Mobile Bindings CI — Android AAR (arm64-v8a + x86_64) | Run [48044643429](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48044643429), job `147402527266` | `618a884dbe1d19a6fac43fd9ed362e8115e58796` | Completed/success. Generated-header verification, native/M8 fixture contract tests, AAR build/package inspection, KVM/emulator, library plus minified Release AAR consumer smoke, and artifact upload all succeeded. |
| Mobile Bindings CI — iOS 15 XCFramework (device + simulator) | Run [48044643429](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48044643429), job `147402527468` | `618a884dbe1d19a6fac43fd9ed362e8115e58796` | Completed/success. Generated-header verification, native/M8 fixture tests, device/simulator XCFramework build/inspection, simulator ABI/client lifecycle smoke, and artifact upload all succeeded. |

The exact run records report `head_sha=618a884dbe1d19a6fac43fd9ed362e8115e58796`. Both mobile jobs and every reported step completed successfully. The Rust workflow's M8 verifier log explicitly reports:

`M8 verification passed: M1-M7 semantic verifiers, 120 Git-blob-pinned files, provenance/secret/URL scan, guest-cookie cases and Android API-24 package contract. Source-rights release gate remains separate.`

The verifier also emitted successful M1–M7 semantic-verifier results. These results are CI evidence; this Rotator API execution node did not run local Cargo, Gradle, or Xcode toolchains.

## Exact-run platform workflow artifacts

Both artifacts are attached to Mobile Bindings run `48044643429`, branch `rotator/m8-full-audit-release-gates-20261208`, and exact head `618a884dbe1d19a6fac43fd9ed362e8115e58796`. Digests below identify GitHub's workflow ZIP archives only—not extracted package contents or published Release assets.

- Android AAR archive: artifact `16160499124`, `beixiaoguo-core-android-aar`, **2,031,124 bytes**, `sha256:c6a272ab4201d1bf36f898c50704620d4be876ce892bf1adafb01c80b078ebac`, created 2026-12-08T11:00:49Z, expires 2026-12-22T11:00:48Z.
- iOS 15 XCFramework archive: artifact `16161380417`, `beixiaoguo-core-ios15-xcframework`, **35,129,268 bytes**, `sha256:855728864cd4020329d4fe3ffd02f77c4fb226c71f9d3078d2ebd6899f436cdb`, created 2026-12-08T11:03:17Z, expires 2026-12-22T11:02:55Z.

These artifacts are retained CI outputs. They are not published Release assets, and their archive digests are not the hashes of extracted AAR/XCFramework payloads.

## Response to the preceding independent audit

The preceding independent audit report is `audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-audit-6ed2ff6.md`, blob SHA `57a356831cf636f9b086f10290be269c1e22f78c`. It reviewed only code SHA `6ed2ff6c4b167315e3d8128f9245118a62d727c8` and returned **P0=0, P1=1, P2=2**:

1. `AUD-M8-001` (P1), URL guard fail-open for uppercase HTTP(S), JSON-escaped slashes and wrapper-prefixed tokens. The developer remediation on `81d6043c01e09326491225afee6b2a04e29990b5` normalizes JSON escaped slashes, scans HTTP(S) schemes case-insensitively, rejects malformed HTTP(S)-like separators/authorities rather than accepting them, and adds negative regressions for all three reported forms plus malformed URL/port cases and positive reserved-host/loopback cases. A fresh Auditor must independently test the scanner and its edge cases; this is not self-approval.
2. `AUD-M8-002` (P2), base/provenance language conflating inherited fixtures with new supplements. Manifest schema v2 and `fixtures/m8/PROVENANCE.md` now distinguish **116 files inherited from base** from **four M8-authored provenance supplements** absent from the base, and record their bootstrap commit/source-map attributes. The commit/blob identities do not prove authorship or rights.
3. `AUD-M8-003` (P2), semicolon test scope overstated. The fixture now labels this as a parsed-cookie-value validator case, and the test comments explicitly distinguish that helper-level case from raw `Set-Cookie` parsing. Production semantics were not changed merely to force an impossible parsed value.

These are DEVELOPER remediation claims pending fresh independent review of the exact current candidate. The previous audit must not be treated as acceptance of `81d6043c01e09326491225afee6b2a04e29990b5` or `618a884dbe1d19a6fac43fd9ed362e8115e58796`.

## Independent audit scope and required decision

Read the full live PR patch and relevant baselines, not only this handoff. Bind the review to implementation SHA `81d6043c01e09326491225afee6b2a04e29990b5` and verify that the exact CI evidence above remains attached to PR head `618a884dbe1d19a6fac43fd9ed362e8115e58796`.

1. Reproduce the URL scanner's positive and negative cases, including the three prior bypass representations, malformed HTTP(S)-like tokens, reserved domains, loopback addresses, and any remaining extraction/normalization edge cases. Verify that failures are fail-closed without rejecting intended reserved fixture URLs.
2. Recheck manifest schema v2, all 120 entries, all 116 base-inherited blob IDs, the four M8 supplement mappings, exact file/path coverage, symlink/size bounds, obvious-secret scan, and every M1–M7 semantic verifier. Independently examine every fixture and provenance record against original creation/source evidence; do not infer lawful origin from an assertion or Git hash.
3. Recheck `AUD-M6-007` against the pinned Go Core baseline `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`, including the guest-cookie parsing code in `device.go`: case folding, allowlist, empty/invalid/oversized/control-character values, prior-value retention, and raw `Set-Cookie` attribute parsing. Decide whether the M6 follow-up is actually compatible and may be closed.
4. Recheck `AUD-M7-018`: both Android Gradle package declarations use API 24; NDK linkers are API-24; README documents minSdk 24 and ABIs `arm64-v8a` / `x86_64`; inspect AAR packaging and the exact minified Release consumer smoke. Decide whether API-23 mismatch can be closed.
5. Audit all applicable KEEP rows, the unchanged `docs/PARITY_MATRIX.md`, `docs/PARITY_ACCEPTANCE.md`, Go API inventory, FFI/JNI and ownership/panic boundaries, ABI, cancellation/concurrency, bounds, error semantics, platform workflows, and cargo-deny dependency evidence. Do not equate CI with live-upstream or physical-device verification.
6. Independently review `docs/RELEASE_RIGHTS_INVENTORY.md`, the MIT-only dependency/NOTICE/attribution obligations, clean-room boundary, Go source/reference use, GPL technical-reference boundary, and source/fixture rights. This inventory deliberately remains **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**. Neither Auditor nor Reviewer can create a legal grant or infer maintainer authorization.

## Retained gates and role boundary

- `PM-FIXTURE-029_GLOBAL_AUDIT`: OPEN until the independent fixture-by-fixture audit accepts source/origin evidence and verifier coverage.
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: OPEN; no source/reuse rights, NOTICE decision, or maintainer authorization is inferred.
- `AUD-M6-007_M8_REMEDIATION_PENDING_AUDIT`: pending independent Go-contract review.
- `AUD-M7-018_ANDROID_API23_MINIMUM_VS_API24_CORE_BUILD_TARGET`: pending independent package/build/ABI review.
- If any P0/P1 remains, return one consolidated remediation batch to DEVELOPER on this same M8 branch/PR. If P0/P1 are zero, issue a fresh independent audit report and hand off to REVIEWER; do not merge from the Auditor role.
- Preserve counters: `root_attempt_count=204`, `strategy_switch_count=34`, `infra_failure_count=1`, `same_root_failure_streak=0`. No new CI failure or infrastructure failure occurred in this final revalidation.
- `release_authorized=false`, `tag_authorized=false`, `done_authorized=false`. No merge, Tag, public AAR/XCFramework, GitHub Release, public SDK asset, or DONE is authorized by this handoff.
- Retired M6/M7 branch refs remain `CLEANUP_DEFERRED`; their deletion is not a gate. M8 is the only active Milestone branch/PR.
- No background worker exists. Rotator remains a per-invocation execution node.
