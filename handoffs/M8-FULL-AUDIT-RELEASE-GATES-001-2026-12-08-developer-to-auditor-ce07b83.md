# M8 Developer → Independent Auditor Handoff

- Handoff state: **READY FOR FRESH INDEPENDENT AUDIT**. This is Developer evidence, not an audit conclusion, Reviewer decision, merge approval, legal rights grant, or release authorization.
- Checked: 2026-12-08T12:50:54Z.
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Active branch: `rotator/m8-full-audit-release-gates-20261208`
- PR: [#8](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/8) — **OPEN**, non-draft, not merged.
- Base / main SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Implementation/code SHA: `97ca3a392391449e572501e9412d7d97128b3a43`
- Exact documentation-bearing PR head: `ce07b83ea9eb59d271527229a5d1999ba1322518`
- PR diff: **17 files, +2,519 / -28**. Compare from main reports 23 commits ahead / 0 behind. Compare from implementation SHA to docs head reports one commit ahead / 0 behind and exactly one changed path, `docs/PARITY_ACCEPTANCE.md`; implementation, tests, fixtures, workflows and dependencies did not change after code SHA `97ca3a392391449e572501e9412d7d97128b3a43`.
- `docs/PARITY_MATRIX.md` is unchanged at main blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`.
- The live PR body has been refreshed with the exact CI and artifact evidence below. No PR head/base/branch change was made by that metadata update.

## Exact documentation-bearing PR-head CI

All workflows below were re-read from GitHub and bind to the exact PR head `ce07b83ea9eb59d271527229a5d1999ba1322518`.

| Workflow / job | Run / job | Exact head | Result |
|---|---|---|---|
| Rust Fast CI — Format, Clippy, Build, Test and License | Run [48061740183](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48061740183), job `147461292157` | `ce07b83ea9eb59d271527229a5d1999ba1322518` | Completed / success. Release panic/unsafe policy, Format, Clippy, workspace Build, workspace Test, M8 verifier and dependency/advisory/license checks all succeeded. |
| Android AAR (arm64-v8a + x86_64) | Mobile Bindings run [48061740198](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48061740198), job `147461292738` | `ce07b83ea9eb59d271527229a5d1999ba1322518` | Completed / success. Header/ABI checks, native/M8 contract tests, AAR build/package and JNI dependency inspection, KVM/emulator, minified Release consumer smoke, artifact upload and cleanup passed. |
| iOS 15 XCFramework (device + simulator) | Mobile Bindings run `48061740198`, job `147461293378` | `ce07b83ea9eb59d271527229a5d1999ba1322518` | Completed / success. Header/ABI checks, native/M8 contract tests, device/simulator XCFramework build/inspection, simulator ABI/client lifecycle smoke, artifact upload and cleanup passed. |

### Rust Fast evidence

The complete current job log was retrieved (87,515 bytes). The log contains 12 non-empty test-result summaries: **268 passed / 0 failed**. The required workflow steps all concluded success:
- release panic / unsafe policy;
- Format;
- Clippy;
- workspace Build;
- workspace Test;
- `parity-cli verify-m8`;
- cargo-deny dependency checks.

The verifier log explicitly reports M1–M7 semantic verifiers, 120 Git-blob-pinned fixture files, provenance/secret/URL scanning, guest-cookie cases and the Android API-24 package contract as passed. It separately states that source-rights release gates remain separate. cargo-deny reports advisories, bans, licenses and sources all `ok`.

### Android evidence

The complete current Android job log was retrieved (149,400 bytes). Generated header, ABI declarations and `BxgHostCallbacks` layout were verified. The two supported native ABIs, `arm64-v8a` and `x86_64`, passed JNI dynamic dependency inspection and AAR packaging. The R8-minified Release consumer's merged rules retained JNI callback names and the Kotlin Companion field. Emulator instrumentation passed:
- `minifiedReleaseConsumerPreservesAndInvokesEveryJniHostCallback`;
- `exactReleaseAarExportsAbiAndRunsCreateProfileAndClose`.

The log reports `OK (2 tests)` and `INSTRUMENTATION_CODE: -1`.

### iOS evidence

The complete current iOS job log was retrieved (68,644 bytes). Generated header, ABI declarations and `BxgHostCallbacks` layout were verified; `core-ffi` tests report 27 passed / 0 failed and `core-runtime` tests report 17 passed / 0 failed. The iOS 15 XCFramework was verified, and the simulator smoke reports PASS for ABI, ProfileJSON, Cancel and close/drain. Artifact upload completed successfully.

### Exact-run platform artifact metadata

Both artifacts are attached to Mobile Bindings run `48061740198`, branch `rotator/m8-full-audit-release-gates-20261208`, and exact head `ce07b83ea9eb59d271527229a5d1999ba1322518`. They were not expired when checked.

- Android AAR archive: artifact `16167653217`, `beixiaoguo-core-android-aar`, **2,031,172 bytes**, SHA-256 `1da0c834f8a54b0b6bb3a78020d49d798ccbe96f5d14ec0c82bc166bdb69d0ec`, expires `2026-12-22T12:45:47Z`.
- iOS 15 XCFramework archive: artifact `16168601867`, `beixiaoguo-core-ios15-xcframework`, **35,134,476 bytes**, SHA-256 `86e6c5651df23f1f85313d63a971f8af1c2bfbb6717a0ab26c227f0e6ac03607`, expires `2026-12-22T12:45:56Z`.

These SHA-256 values identify GitHub workflow ZIP archive bytes only. They are not hashes of extracted AAR/XCFramework payloads or final published Release assets.

## Remediation package submitted for independent re-review

The preceding independent audit report is `audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-audit-f833c385.md`, blob SHA `5a9e88a39e1b9a463c94be4ed9af4589c6e97c37`. It reviewed earlier code SHA `630aa127f06dcfa6b249791136454c0c27cb013f` and docs head `f833c38550c19212035f5996ac2e084ebbb92c94`, reporting P0=0, P1=2, P2=1:
- `AUD-M8-001` P1 — nested JSON URL escape bypass;
- `AUD-M8-004` P1 — JSON-escaped PEM private-key marker bypass;
- `AUD-M6-007` P2 — Go `Response.Cookies()` quote/whitespace parser mismatch.

The current implementation SHA `97ca3a392391449e572501e9412d7d97128b3a43` contains one consolidated remediation batch:
- `AUD-M8-001`: bounded scan of nested serialized JSON in string values/object keys (depth <= 8, scan input <= 1 MiB), decoded escape handling and fail-closed behavior for ambiguous encoded JSON-looking text. Regression tests cover nested escaped external URLs, reserved-host controls and depth overflow.
- `AUD-M8-004`: bounded decoded JSON string/key scanning for generic/encrypted/RSA/EC/DSA/OpenSSH PEM private-key labels, preserving public-key/certificate negative controls and existing bearer/GitHub/AWS marker checks.
- `AUD-M6-007`: guest `Set-Cookie` pair parsing aligned with the pinned Go 1.26.0 `net/http` parser behavior before allowlist, byte-cap and preservation checks. Synthetic vectors cover quote removal, quoted inner whitespace, leading value whitespace, trailing pair whitespace, attributes, invalid backslash octets and previous-value preservation.

The exact code-head Rust Fast and both Mobile jobs for `97ca3a392391449e572501e9412d7d97128b3a43` passed on earlier runs; the current docs-bearing head adds only the acceptance evidence file and was revalidated on all three exact-head jobs above. The 120-entry manifest is schema v2: 116 inherited fixture entries plus four M8 provenance supplements. The inherited Git blob identities and source map do not prove authorship or redistribution permission. Prior `AUD-M8-002` and `AUD-M8-003` corrections remain preserved.

## Retained findings, Reviewer items and rights gates

- Fresh independent re-review is required for `AUD-M8-001`, `AUD-M8-004` and `AUD-M6-007`; Developer test and CI claims do not close audit findings.
- `AUD-M7-018`: the API-24 alternative is implemented consistently (AAR and minified consumer minSdk 24; API-24 NDK linkers; README and verifier contract; packaged ABI inspection; minified Release emulator smoke). It remains for formal independent Reviewer disposition; do not silently rewrite the earlier Reviewer decision.
- `PM-FIXTURE-029_GLOBAL_AUDIT` remains OPEN pending independent fixture-by-fixture review of origin evidence and corpus contents. The 120-entry verifier and Git blob IDs establish bounded inventory/byte identity, not authorship or lawful reuse.
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. `docs/RELEASE_RIGHTS_INVENTORY.md` still records Go source/reuse, GPL technical-reference boundary, per-fixture origin, build/test tool license and NOTICE/attribution review, and maintainer authorization as pending.
- The root MIT license and successful Rust cargo-deny run do not grant upstream source/fixture rights and do not complete Android/Gradle build-tool notices.
- Local Rust/Cargo, Gradle and Xcode toolchains were unavailable to this Rotator execution node. No local command is claimed. CI is not physical-device, live-upstream, production credential/signing, DRM, performance/RSS or redistribution verification.

## Independent Auditor instructions

1. Re-read live main, rotator-state, PR #8 metadata, full current PR patch, exact code SHA `97ca3a392391449e572501e9412d7d97128b3a43`, docs head `ce07b83ea9eb59d271527229a5d1999ba1322518`, all exact-head CI jobs/steps/logs and artifact metadata. Do not rely solely on this handoff.
2. Independently reproduce the prior URL and PEM bypass vectors and verify the bounded nested JSON/key/value scanning, fail-closed behavior, positive reserved-host controls and all regression assertions.
3. Verify the guest-cookie parser against the pinned Go `net/http` contract, including matching quote removal, whitespace, attributes, invalid values, allowlist, 4096-byte cap and prior-value retention.
4. Reconcile all applicable KEEP rows, the unchanged parity matrix, M1–M7 semantic verifiers, all 120 manifest paths, the 116 inherited Git-blob identities, four M8 supplements, fixture provenance records, sizes/path coverage and source maps. Examine original source/origin evidence rather than treating Git identities or assertions as legal proof.
5. Independently inspect FFI/JNI/ABI, panic/ownership and callback lifecycle, concurrency/cancellation/bounds, Android API-24 package contract, iOS 15 XCFramework, workflow paths and resolved Cargo/Gradle/build-tool license/NOTICE obligations.
6. Review the open source-rights inventory and clean-room boundary. Do not infer legal rights or maintainer authorization. Keep `PM-FIXTURE-029` and `AUD-M0-002` open unless evidence and authorized disposition actually close them.
7. Report P0/P1/P2 with IDs, path/line, evidence, impact, reproduction and acceptance standard. If any P0/P1 remains, return one consolidated remediation batch to Developer on this same branch/PR. If P0/P1 are zero, write the independent report on rotator-state and hand off to a separate Reviewer. Do not merge, tag, publish or mark DONE from the Auditor role.

## Execution counters and authorization

Preserve existing counters exactly: `root_attempt_count=209`, `strategy_switch_count=36`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=208`. No new failure or infrastructure failure occurred during this exact-head CI refresh. M6/M7 remote refs remain retired merged historical refs; cleanup is deferred and not a gate. M8 is the sole active Milestone branch/PR.

- `merge_authorized=false`
- `release_authorized=false`
- `tag_authorized=false`
- `done_authorized=false`
- `background_worker=NONE`

Requested next role: **AUDITOR**.
