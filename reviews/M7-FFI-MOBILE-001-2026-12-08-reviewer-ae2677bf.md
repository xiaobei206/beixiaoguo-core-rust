# Independent M7 Reviewer Decision — M7-FFI-MOBILE-001

- Decision: **REVIEW_PASS_MERGE_M7_WITH_ACCEPTED_P2_FOLLOW_UP**
- Reviewed PR head: `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`
- Implementation/code SHA: `e0e65c13b6bd820502573b92d02e2d597b617820`
- Base/main SHA verified before merge: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Branch / PR: `rotator/m7-ffi-mobile-bindings-20261207` / #7
- Independent AUDITOR report: `audits/M7-FFI-MOBILE-001-2026-12-08-audit-ae2677bf.md`, blob `c401460bc270270c54d7cc04e67458fd6fa14f70`
- Audit handoff: `handoffs/M7-FFI-MOBILE-001-2026-12-08-auditor-to-reviewer-ae2677bf.md`, blob `b1d156ae298874bd8bc381f4fa9a3244d74c78be`
- Audit findings on exact head: **P0=0, P1=0, P2=1**
- This record documents the Reviewer role's independent decision; it is not a GitHub “APPROVE” review submission by the PR author.

## 1. Live identity and scope verification

I re-read the current `main` and `rotator-state` refs, the entire current PR changed-path list and full 43-file patch, the current PR metadata, policy/agent/roadmap, main and candidate parity matrix, candidate acceptance ledger, the exact-head auditor report/handoffs, core FFI and callback lifecycle code, C header, JNI bridge, R8 consumer rules, Kotlin/Swift façades, packaging scripts, CI workflow, synthetic fixture/provenance files and live CI run/job/step data.

- Live `main` before merge: `94bfada8ee78ce58521bb6b51f028b1546f7f006`.
- PR #7: OPEN/DRAFT, base `main`, base SHA above, head exactly `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb`.
- Full diff: 43 paths, +8409 / -21; 37 added, 6 modified, 0 removed.
- `docs/PARITY_MATRIX.md` is unchanged: both main and candidate blob SHA `27354bd84ee3c1fc9a62dee9c90d01c86593638d`.
- Branch review: `rotator/m7-ffi-mobile-bindings-20261207` is the sole active milestone branch. `rotator/m6-runtime-rpc-20261207` belongs to already-merged PR #6 and is retired; its remaining remote ref / deferred cleanup is not a gate.
- All changed paths are within the M7 scope (core-ffi, bindings, parity-cli, required Cargo files, M7 synthetic fixtures and append-only acceptance evidence). No KEEP row was removed or weakened.

## 2. Exact-head automation and artifact evidence

Live GitHub Actions API data confirms both runs are completed/success and have exact `head_sha=ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` on the M7 branch. I independently fetched all job step summaries and logs, not just the handoff.

| Workflow | Run / job | Exact head | Result |
|---|---|---|---|
| Rust Fast CI | Run [48017469454](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48017469454), job `147309937985` | `ae2677bfd0b6e2cf9847b175fb0ced204d92eaeb` | Completed/success. Panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all succeeded. Workspace suite totals 253 passed / 0 failed; cargo-deny advisories, bans, licenses and sources all `ok`. |
| Mobile Bindings — Android | Run [48017469462](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48017469462), job `147309937952` | same exact head | Completed/success. Header verification, 27 core-FFI tests, `parity-cli verify-m7`, AAR build/ELF dependency checks and emulator smoke passed. The R8-minified Release consumer instrumentation reports `OK (2 tests)` and `INSTRUMENTATION_CODE: -1`. |
| Mobile Bindings — iOS 15 | Run [48017469462](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48017469462), job `147309937421` | same exact head | Completed/success. Header verification, 27 core-FFI tests, `verify-m7`, device/simulator XCFramework build and simulator ABI/ProfileJSON/Cancel/close-drain smoke all passed. |

Final-head artifacts were re-read from live run metadata; both are present and unexpired and bind to the same workflow, branch and exact head:

- Android AAR artifact `16148112893`: 2,030,917 bytes; archive digest `sha256:3d7e052ad6252b82033a95047da8e8c8e980fafce4cae3ea9bb797ec3bb21c1d`; expires 2026-12-22T08:19:31Z.
- iOS 15 XCFramework artifact `16148607889`: 35,128,326 bytes; archive digest `sha256:345bfeefa9525b3d69982e2aaf51457492150172def1e858639139b3324e801a`; expires 2026-12-22T08:20:43Z.

These values identify workflow ZIP archives, not extracted AAR/XCFramework contents. The local execution node has no Rust/Xcode/Gradle toolchain; no local build or test is claimed.

## 3. Technical disposition

The exact-head independent audit is comprehensive and its findings are consistent with my spot verification of the current source and CI:
- The C ABI unsafe boundary is isolated to `crates/core-ffi/src/ffi.rs`, validates bounded inputs/UTF-8 and contains panics; returned strings use the single `bxg_free_string` release contract.
- The versioned host callback table validates its version/size and required callbacks. Close drains admitted calls and callback lifecycle using one bounded deadline; a blocked callback does not permit premature opaque-context release.
- Android package checks cover both supported ABIs, JNI libraries depend on package library name rather than absolute build paths, and an actual R8-minified Release consumer executed callback-path assertions.
- iOS device/simulator packaging and simulator lifecycle smoke succeeded.
- `verify-m7` passed for the hand-authored synthetic fixtures, operation inventory, supported targets and manifest/asset validation. The fixture provenance explicitly disclaims production data and uses `.invalid` URLs/placeholders.
- No live-upstream, physical-device, production signing/credential, DRM, publisher-authentication or production performance/RSS proof is claimed.

Prior findings AUD-M7-015 (P1), AUD-M7-016 (P2) and AUD-M7-017 (P2) are independently closed in the current auditor report. There are no P0/P1 blockers on the reviewed head.

## 4. Explicit acceptance of AUD-M7-018 as a retained P2

**Accepted as an open, pre-release follow-up — not marked fixed.**

- ID / severity: `AUD-M7-018` / P2.
- Issue: the Android consumer declares `minSdk = 23`, while `bindings/android/build-aar.sh` uses `aarch64-linux-android24-clang` and `x86_64-linux-android24-clang`; the present emulator smoke uses API 35. The audit did not establish a current API-23-only import or reproduce a crash, so this remains a compatibility-validation gap, not a P1 blocker.
- Owner: **DEVELOPER**.
- Target: **M8**, retained as a blocking check for public AAR distribution/Release.
- Deadline: **before any public distribution/release of an AAR that continues to claim minSdk 23**.
- Verification/closure condition: either (a) link the native core for API 23 and add bounded API-23 load/smoke coverage for both `arm64-v8a` and `x86_64`, including ABI query, client create/ProfileJSON/Close and an injected-host callback path; or (b) raise/document the package minimum to API 24 and validate the resulting package contract. Preserve the existing R8, ABI, lifecycle and exact-head checks. A later independent AUDITOR must verify the remediation and a separate REVIEWER must close this follow-up before any affected public AAR release.

This is an explicit policy-permitted P2 acceptance with owner, target milestone, deadline and verifiable closure criteria. It does not silently close the finding or override the release gates.

## 5. Decision

**M7 technical acceptance: PASS; PR #7 is authorized to merge**, subject to rechecking PR head and base immediately before merge and verifying the actual resulting merge SHA / new `main` HEAD after merge.

Retain these open gates:
- `PM-FIXTURE-029_GLOBAL_AUDIT`
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`
- `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED`
- `AUD-M7-018_ANDROID_API23_MINIMUM_VS_API24_CORE_BUILD_TARGET` (accepted P2 follow-up above)

No tag, public Release, or DONE is authorized by this M7 technical decision. Following verified merge, mark the M7 branch retired regardless of whether its remote ref is deleted, persist the result on `rotator-state`, and start the single M8 work branch from the exact newly verified `main` SHA.
