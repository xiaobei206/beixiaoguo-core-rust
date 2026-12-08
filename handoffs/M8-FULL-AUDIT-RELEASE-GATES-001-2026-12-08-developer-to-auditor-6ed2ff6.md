# M8 Full Audit / Release Gates — Developer to Independent Auditor

- Work item: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Handoff state: **READY FOR INDEPENDENT AUDIT**. This file records Developer evidence only. It is not an audit report, a Reviewer decision, a merge approval, or release authorization.
- Checked: 2026-12-08 (UTC).
- Repository: `xiaobei206/beixiaoguo-core-rust`
- M8 branch: `rotator/m8-full-audit-release-gates-20261208`
- PR: [#8](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/8) — **OPEN, not merged**.
- Base: `main@5bf7a6325001b95307760f2cfc32022947fa1570`
- Exact candidate/code SHA: `6ed2ff6c4b167315e3d8128f9245118a62d727c8`
- Live `main` HEAD at handoff: `5bf7a6325001b95307760f2cfc32022947fa1570`
- PR diff: **17 files, +1,519 / -21**.

## Exact-SHA automated evidence

Both required workflows have been re-read from GitHub and are **completed / success on the exact current PR head `6ed2ff6c4b167315e3d8128f9245118a62d727c8`**:

| Workflow | Run / job | Exact SHA | Result and evidence |
|---|---|---|---|
| Rust Fast CI | Run [48026528001](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48026528001), job `147340479357` | `6ed2ff6c4b167315e3d8128f9245118a62d727c8` | Completed / success. Release panic/unsafe policy, Format, Clippy, Build, Test, `parity-cli verify-m8`, dependency license/advisory checks all succeeded. Workspace test totals: **258 passed, 0 failed**. M8 verifier pins **120** fixture/provenance files and invokes M1–M7 semantic verifiers. |
| Mobile Bindings CI | Run [48026527992](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48026527992) | `6ed2ff6c4b167315e3d8128f9245118a62d727c8` | Completed / success. Both platform jobs and artifact uploads succeeded. |
| Android | Job `147340634426` — `Android AAR (arm64-v8a + x86_64)` | `6ed2ff6c4b167315e3d8128f9245118a62d727c8` | AAR package inspection passed; KVM/emulator boot passed; library plus minified Release consumer instrumentation passed; output included `BUILD SUCCESSFUL`, `OK (2 tests)`, and `INSTRUMENTATION_CODE: -1`. |
| iOS 15 | Job `147340635038` — `iOS 15 XCFramework (device + simulator)` | `6ed2ff6c4b167315e3d8128f9245118a62d727c8` | XCFramework inspection passed; iOS simulator ABI and client lifecycle smoke passed; artifact upload succeeded. |

Uploaded workflow artifacts (these are **CI workflow artifacts**, not yet published Release assets):

- Android artifact `beixiaoguo-core-android-aar`, artifact ID `16151419988`, uploaded size 2,031,124 bytes; upload ZIP SHA-256 reported by the workflow: `66314a6aa7d5677539b2a5c31190ba4c059f2b5fad9be90604a5e7405864afc3`.
- iOS artifact `beixiaoguo-core-ios15-xcframework`, artifact ID `16152766568`, uploaded size 35,129,262 bytes; upload ZIP SHA-256 reported by the workflow: `5f7fd0915f21973397cd858771c53b63fd2a0f1854ff89c0dcaccf33185c1fff`.

The evidence above establishes automated workspace, emulator and simulator checks only. It does **not** establish physical-device operation, live-upstream parity, production credentials/signing, real publisher authentication, DRM entitlement/key behavior, production performance/RSS, or lawful redistribution rights.

## Candidate diff inventory

The complete PR diff must be independently read at its live head; do not rely only on this summary.

1. `.github/workflows/mobile-bindings-ci.yml` (modified)
2. `.github/workflows/rust-ci.yml` (modified)
3. `bindings/android/README.md` (added)
4. `bindings/android/beixiaoguo-core/build.gradle.kts` (modified)
5. `bindings/android/release-aar-smoke/build.gradle.kts` (modified)
6. `crates/core-runtime/src/lib.rs` (modified)
7. `crates/parity-cli/src/main.rs` (modified)
8. `crates/parity-cli/tests/cli.rs` (modified)
9. `docs/PARITY_ACCEPTANCE.md` (modified)
10. `docs/RELEASE_RIGHTS_INVENTORY.md` (added)
11. `fixtures/m1/PROVENANCE.md` (added)
12. `fixtures/m2/PROVENANCE.md` (added)
13. `fixtures/m3/PROVENANCE.md` (added)
14. `fixtures/m7/PROVENANCE.md` (added)
15. `fixtures/m8/PROVENANCE.md` (added)
16. `fixtures/m8/fixture_manifest.json` (added)
17. `fixtures/m8/guest_cookie_cases.json` (added)

Candidate intent includes: (a) global fixture manifest and bounded verifier over the M1–M7 fixture/provenance corpus, pinning 120 file Git-blob identities and running existing semantic verifiers; (b) fixture provenance and secret/URL scans; (c) the retained M6 guest-cookie remediation; (d) Android package/minSdk consistency and CI checks; (e) an explicit, still-open source-rights inventory. Git-blob identities detect byte drift; they are not signatures and do not prove source origin, permission or redistribution rights.

## Required independent review scope

Read the entire candidate diff and relevant pinned baselines, not just the changed lines. Independently verify each of the following:

1. **KEEP / semantic coverage:** reconcile the actual live PR diff against `PARITY_MATRIX.md`, `PARITY_ACCEPTANCE.md`, `docs/GO_API_INVENTORY.md`, the roadmap, current state and relevant M6/M7 handoffs. Verify the fixture manifest is complete, the declared path set is exact, blob identities are correct and all M1–M7 semantic verifiers genuinely cover their stated behavior. Confirm that no tests/KEEP rows/verification requirements were deleted, weakened, or replaced by mock success.
2. **Global fixture audit and scans:** inspect every pinned fixture and provenance note against its original source/creation evidence. Reproduce scan behavior, including false negatives and false positives for URL scheme case, JSON-escaped URLs, URL parsing, reserved example/test hosts, credentials, cookies/tokens, private keys and DRM material. Do not infer lawful origin from a provenance assertion or blob hash. Confirm limits, symlink rejection and path traversal behavior.
3. **M6 guest-cookie finding:** examine `crates/core-runtime/src/lib.rs` around `merge_allowlisted_guest_cookies` (around lines 1275–1311) and tests around lines 1768–1840, plus `fixtures/m8/guest_cookie_cases.json`. Compare case-normalization, allowlist, value bounds, control-character handling, invalid/empty values, retained-profile semantics and ignored non-allowlisted cookies independently against the pinned Go Core baseline `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`, including `device.go` around the guest-cookie parsing code. Decide whether `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED` can be closed.
4. **Android AAR / API 24:** verify both `bindings/android/beixiaoguo-core/build.gradle.kts` and `bindings/android/release-aar-smoke/build.gradle.kts` declare API 24, align with NDK linker targets and documentation, and inspect ABI/symbol/header ownership and the real minified Release consumer path. The exact-head run passed Android emulator instrumentation, but review whether that evidence tests the intended API surface and R8/JNI rules without gaps. Decide whether `AUD-M7-018_ANDROID_API23_MINIMUM_VS_API24_CORE_BUILD_TARGET` can be closed.
5. **FFI/mobile/security/resource policy:** independently examine C-ABI/JNI ownership, panic/poison behavior, ABI export compatibility, cancellation/concurrency, bounds, dependency/license policy, build workflow changes and artifact paths. Confirm CI steps genuinely execute checks and uploads are not mistaken for released artifacts.
6. **Source rights / license / provenance:** review `docs/RELEASE_RIGHTS_INVENTORY.md`, MIT-only dependency results, attribution/NOTICE obligations, clean-room boundary and each fixture’s source rights. The inventory explicitly records **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**. Auditor/Reviewer cannot invent a legal grant or infer maintainer authorization; source-rights approval must be separately obtained and scoped to exact final assets.

Relevant candidate blobs captured during Developer preparation: `crates/core-runtime/src/lib.rs` = `04960ad16540242f90f324af1f9877ff51628804`; `crates/parity-cli/src/main.rs` = `568d471b0567bdf2a9532a42ce68059603ece29f`; `fixtures/m8/fixture_manifest.json` = `9d6cf52c75e32988dc8e61dc6b7529b1e7d8bbbf`; `fixtures/m8/guest_cookie_cases.json` = `f11b67b957ee0b20ef6262f6ab33d35a56752231`; `docs/RELEASE_RIGHTS_INVENTORY.md` = `2753240c4a539547ddbc7eaf18b0ae6849b21219`. Re-read them by path at exact code SHA rather than treating these blob IDs as a substitute for review.

## Required audit report and state transition

Produce an independent report on `rotator-state` with each finding assigned an ID and P0/P1/P2 severity, exact path/line, evidence, impact, reproduction steps and acceptance criteria for repair. Review all applicable KEEP items and explicitly distinguish verified evidence from developer assertions, hypotheses, and not-yet-verified live/device behavior.

- P0/P1 finding(s): return to DEVELOPER as one remediation batch on the **same M8 branch and PR**. A new code SHA requires new exact-SHA Rust Fast + Mobile CI and independent re-audit.
- No P0/P1: provide an independent Auditor conclusion to the Reviewer. This handoff does not itself accept M8 or authorize merge.
- Preserve historical `root_attempt_count=201`, `strategy_switch_count=33`, `infra_failure_count=1`, `same_root_failure_streak=0`; do not reset or infer new infrastructure failures from ordinary engineering failures.
- Retain open gates until explicitly decided: `PM-FIXTURE-029_GLOBAL_AUDIT`, `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `AUD-M6-007_M8_REMEDIATION_PENDING_AUDIT`, `AUD-M7-018_ANDROID_API23_MINIMUM_VS_API24_CORE_BUILD_TARGET_PENDING_AUDIT`.
- `release_authorized=false`, `tag_authorized=false`, `done_authorized=false`. No merge, Tag, public Release or DONE is authorized by this Developer handoff.
