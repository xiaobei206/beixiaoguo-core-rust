# M8 Independent Auditor → Developer Handoff

- Repository: xiaobei206/beixiaoguo-core-rust
- Work item / failure group: M8-FULL-AUDIT-RELEASE-GATES-001
- Requested next role: **DEVELOPER — one consolidated remediation batch**
- Existing branch / PR: rotator/m8-full-audit-release-gates-20261208 / PR #8 (**OPEN**, not merged)
- Base / main SHA: 5bf7a6325001b95307760f2cfc32022947fa1570
- Audited implementation/code SHA: 630aa127f06dcfa6b249791136454c0c27cb013f
- Audited documentation-bearing PR head: f833c38550c19212035f5996ac2e084ebbb92c94
- Audit report: audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-audit-f833c385.md

The exact final PR-head Rust Fast and Android/iOS Mobile Bindings workflows passed. This handoff returns the candidate because two P1 verifier bypasses remain and the previously retained M6 cookie parity P2 has a concrete residual edge case. No candidate source/test/fixture/workflow/PR change or merge was made by the Auditor.

## Required same-branch batch

1. **AUD-M8-001 — P1 — nested JSON URL escape bypass.** In crates/parity-cli/src/main.rs:1203-1212 and 1214-1242, the current recursion scans decoded JSON arrays/objects but does not decode or parse a JSON document contained within a JSON string. Add a bounded nested-JSON-string scan or a fail-closed equivalent. Regression input:
   
   {"payload":"{\"url\":\"\\u0068ttps://outside.example.net.evil/path\"}"}

   Must reject the non-reserved external URL after nested JSON decoding, while accepting a nested JSON-string reserved-host control. Retain direct Unicode/uppercase/escaped-slash/wrapper/malformed tests and bounds.

2. **AUD-M8-004 — P1 — JSON-escaped PEM marker bypass.** In crates/parity-cli/src/main.rs:1286-1293 and verify_m8 call site 1437-1442, the secret predicate scans only raw bytes. The valid JSON string below parses to a standard RSA private-key header but contains no raw PEM delimiter:
   
   {"key":"\u002d\u002d\u002d\u002d\u002dBEGIN RSA PRIVATE KEY\u002d\u002d\u002d\u002d\u002d\nMII...synthetic-marker-only\n"}

   Scan decoded JSON strings/object keys with bounded work or fail closed on these encodings. Add escaped variants for all supported private-key labels; retain PUBLIC KEY/CERTIFICATE controls and existing bearer/GitHub/AWS checks. Do not include real keys or print secret content.

3. **AUD-M6-007 — P2 — cookie parser semantic mismatch.** In crates/core-runtime/src/lib.rs:1299-1304, raw Set-Cookie splitting/trimming does not match the pinned Go Response.Cookies() behavior for a quoted value. For Set-Cookie: ttreq="quoted-value"; Path=/, Go supplies Cookie.Value = quoted-value (without quotes), while the current Rust code stores the quote delimiters. Implement compatible parsing and add synthetic tests for quoted/unquoted values, whitespace, attributes, invalid values and preservation.

## Retained fixes and gates

- Preserve AUD-M8-002 and AUD-M8-003 fixes.
- Preserve the exact 116 inherited fixture bytes and all KEEP assertions; keep the four M8 provenance supplements clearly separate from the inherited base set.
- AUD-M7-018's API-24 alternative was technically verified by the Auditor: AAR and minified Release consumer minSdk 24, API-24 linkers, README/verifier contract, package inspection and Android emulator smoke. Record this for the next Reviewer; do not silently change the historical reviewer disposition.
- PM-FIXTURE-029_GLOBAL_AUDIT remains OPEN.
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION.
- Do not merge, tag, publish an AAR/XCFramework, create a public Release or mark DONE.

## Verification and next handoff

After completing the batch on this existing branch/PR:
- run the available local Format/Clippy/Build/Test/verifier/dependency checks; accurately record any toolchain unavailability;
- update the single candidate atomically and verify the exact resulting PR head;
- re-run Rust Fast plus both Android and iOS Mobile Bindings workflows on that exact PR head and inspect each job/step/log/artifact;
- update acceptance evidence, then request a fresh independent AUDITOR review of the exact new code SHA and documentation-bearing head.

Preserve counters: root_attempt_count=205, strategy_switch_count=34, infra_failure_count=1, same_root_failure_streak=0, last_deep_replan_at_root_attempt_count=204. No infrastructure failure was observed by this audit. No background worker exists.
