
# M8 Developer → Independent Auditor Handoff

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Requested next role: **AUDITOR — fresh independent re-review**
- Existing branch / PR: `rotator/m8-full-audit-release-gates-20261208` / PR #8 (**OPEN**, not merged)
- Base / current main SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Implementation/code SHA containing the remediation: `630aa127f06dcfa6b249791136454c0c27cb013f`
- Documentation-bearing PR head to audit/review: `f833c38550c19212035f5996ac2e084ebbb92c94`
- PR diff from main: 17 files, +2,164 / -21; compare `main5bf7a6325001b95307760f2cfc32022947fa1570...DOCS` is 17 commits ahead, 0 behind.
- This handoff records developer implementation and CI evidence only. It is **not** an audit decision, reviewer approval, merge/tag/release authorization, source-rights grant, or DONE declaration.

## 1. Live PR and branch facts

At handoff:
- `main` HEAD is `5bf7a6325001b95307760f2cfc32022947fa1570`.
- Active M8 branch HEAD and PR #8 head are both `f833c38550c19212035f5996ac2e084ebbb92c94`.
- PR #8 base is `main@5bf7a6325001b95307760f2cfc32022947fa1570`; state is OPEN; merged=false.
- PR #8 changed files: 17; additions 2,164; deletions 21.
- Only open PR is #8. M6/M7 remote refs remain retained historical/retired merged branches; cleanup is deferred and is not a gate.
- Compare from prior docs-bearing audited baseline `618a884dbe1d19a6fac43fd9ed362e8115e58796` to current docs head `f833c38550c19212035f5996ac2e084ebbb92c94` contains three commits: two same-M8-branch verifier/test commits and one acceptance-documentation commit. The only changed paths in that comparison are `crates/parity-cli/src/main.rs` and `docs/PARITY_ACCEPTANCE.md`.
- The documentation-only commit `f833c38550c19212035f5996ac2e084ebbb92c94` does not alter implementation code SHA `630aa127f06dcfa6b249791136454c0c27cb013f`; all three checks run on `630aa127f06dcfa6b249791136454c0c27cb013f` passed, and Rust/Mobile workflow checks also completed on final docs-bearing head `f833c38550c19212035f5996ac2e084ebbb92c94`.

## 2. Previous independent audit and requested re-review

The immediately preceding independent audit reviewed only:
- Code SHA: `81d6043c01e09326491225afee6b2a04e29990b`
- Docs-bearing PR head: `618a884dbe1d19a6fac43fd9ed362e8115e58796`
- Report: `audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-audit-618a884d.md`
- Auditor-to-developer handoff: `handoffs/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-auditor-to-developer-618a884d.md`
- Decision: `AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER`, prior-candidate counts P0=0, P1=2, P2=0.

Re-review the two P1 findings against new exact implementation SHA `630aa127f06dcfa6b249791136454c0c27cb013f` (and final docs head `f833c38550c19212035f5996ac2e084ebbb92c94`), without presuming developer tests close them:

### AUD-M8-001 — P1 — JSON Unicode-escaped URL scanner bypass
Prior audited function: `crates/parity-cli/src/main.rs::fixture_urls_are_reserved`.
- The previous scanner found literal ASCII http/https, and only normalized JSON-escaped slash. It could miss valid JSON values such as `{"url":"\\u0068ttps://outside.example.net/path"}` and `{"url":"https\\u003a//outside.example.net/path"}`.
- New implementation separates `fixture_url_text_is_reserved`, decodes JSON escape sequences in a scan-only view via `decode_json_escapes_for_url_scan`, recursively scans valid JSON values/object keys through `fixture_json_strings_are_reserved`, and fails closed for malformed URL-like encodings.
- Regression coverage was added for escaped scheme character, escaped colon, nested values, malformed URL-like escape/JSON and reserved-host positive controls.
- Independently inspect algorithm correctness and edge cases: JSON escape validity, surrogate handling, malformed escapes, false positives/negatives, URL authority boundaries, Unicode/ASCII case, punctuation delimiters, object keys/values, nested arrays/objects, invalid UTF-8 assumptions (Rust String), and resource behavior. Confirm existing reserved-host .invalid/.test/.example, localhost and loopback acceptance remains appropriate.
- Do not treat green unit tests as proof of completeness; devise/execute adversarial cases and verify exact current source line references.

### AUD-M8-004 — P1 — PEM private-key label false negative
Prior audited function: `crates/parity-cli/src/main.rs::fixture_has_obvious_secret_marker`.
- Prior literal check detected only generic `-----BEGIN PRIVATE KEY` and missed standard PEM labels such as `-----BEGIN RSA PRIVATE KEY-----`, `-----BEGIN EC PRIVATE KEY-----`, `-----BEGIN OPENSSH PRIVATE KEY-----` and `-----BEGIN DSA PRIVATE KEY-----`.
- New implementation adds bounded, case-insensitive `fixture_contains_pem_private_key_header` with a 64-character armor-label bound and normalizes label whitespace; called from `fixture_has_obvious_secret_marker`.
- Regression tests cover generic/encrypted/RSA/EC/DSA/OPENSSH labels, PUBLIC KEY and certificate/doc-text controls, and preservation of existing bearer/GitHub/AWS credential markers.
- Independently inspect parser boundaries, malformed armor, whitespace/line breaks/case variants, UTF-8 slicing safety, false positives, and any relevant private-key labels still missed.

The two findings remain **PENDING fresh Auditor disposition** until your report says otherwise. The previous report describes their impact, reproduction and acceptance criteria in full.

## 3. Developer remediation commits

Both commits are on the existing M8 branch/PR; there are no slice branches or parallel PRs:
1. `4b62287046d5070b813318966f01a94ece6e820e` — `fix(m8): close escaped URL and PEM secret scanner gaps`.
2. `630aa127f06dcfa6b249791136454c0c27cb013f` — `test(m8): use a non-reserved host in escaped URL regressions`.

The second commit corrects a newly added negative test control. Its first version used `outside.example.net`, which is inside the explicitly reserved `.example.net` family, so the scanner correctly accepted it. CI exposed the invalid test control; it was replaced with `outside.example.net.evil`. This was an ordinary engineering/test-data correction, not an infrastructure failure. No fixtures, fixture hashes, dependencies, KEEP rows, workflows or other files were changed by those two remediation commits.

The following prior fixes remain present and must be checked for regression:
- `AUD-M8-002`: manifest schema v2 distinguishes 116 inherited entries from four M8-authored provenance supplements; exact base-tree blob matches and the provenance disclaimer remain.
- `AUD-M8-003`: semicolon guest-cookie case remains explicitly scoped to an already-parsed validator input, not overstated as raw Set-Cookie parsing.
- `AUD-M6-007`: technical change preserved; independent Reviewer disposition remains pending.
- `AUD-M7-018`: Android API-24 target/package contract preserved; independent Reviewer disposition remains pending.

## 4. Exact implementation-code SHA CI — `630aa127f06dcfa6b249791136454c0c27cb013f`

All three required jobs are completed/success on the exact same implementation-code SHA.

| Workflow / job | Run / job | Exact head SHA | Result |
|---|---|---|---|
| Rust Fast CI — Format, Clippy, Build, Test and License | [Run 48049896082](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48049896082), job `147420609529` | `630aa127f06dcfa6b249791136454c0c27cb013f` | completed / success |
| Mobile Bindings CI — Android AAR (arm64-v8a + x86_64) | [Run 48049896064](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48049896064), job `147420757272` | `630aa127f06dcfa6b249791136454c0c27cb013f` | completed / success |
| Mobile Bindings CI — iOS 15 XCFramework (device + simulator) | [Run 48049896064](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48049896064), job `147420756515` | `630aa127f06dcfa6b249791136454c0c27cb013f` | completed / success |

Rust exact-head steps passed: release panic/unsafe policy, Format, Clippy, Build, Test, `parity-cli verify-m8`, cargo-deny advisories/bans/licenses/sources; M0-only reporter was skipped as expected. The workspace test binaries reported 265 passed / 0 failed in aggregate. M8 verifier reported 120 Git-blob-pinned fixture/provenance entries, secret/URL scan, guest-cookie cases and Android API-24 package contract passed.

Android exact-head steps all passed: setup, cbindgen/header verification, native/M8 contract tests, AAR build/package inspection, KVM, emulator and minified Release consumer smoke, artifact upload.
iOS exact-head steps all passed: setup, cbindgen/header verification, native/M8 contract tests, iOS 15 XCFramework build/inspection, simulator ABI and client-lifecycle smoke, artifact upload.

Exact-run workflow ZIP artifacts (digest is for the uploaded GitHub archive only; not extracted package bytes and not a published Release asset checksum):
- Android: artifact `16161319572`, 2,031,124 bytes, SHA-256 `c11e053451ac2222f63f8c4838ce05835c8193d9cc352a3f71e33e4f84ee8995`.
- iOS 15 XCFramework: artifact `16164470174`, 35,129,262 bytes, SHA-256 `38b1432b8ef8641c2e0ab824a572907baa75cf4998e4847fab7a73d251ab21c4`.

## 5. Exact documentation-bearing PR-head CI — `f833c38550c19212035f5996ac2e084ebbb92c94`

After `docs/PARITY_ACCEPTANCE.md` was updated with implementation-code-SHA evidence, both workflows triggered again and completed successfully on the final docs-bearing PR head.

| Workflow / job | Run / job | Exact head SHA | Result |
|---|---|---|---|
| Rust Fast CI — Format, Clippy, Build, Test and License | [Run 48052473169](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48052473169), job `147429437586` | `f833c38550c19212035f5996ac2e084ebbb92c94` | completed / success |
| Mobile Bindings CI — Android AAR (arm64-v8a + x86_64) | [Run 48052473156](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48052473156), job `147429438158` | `f833c38550c19212035f5996ac2e084ebbb92c94` | completed / success |
| Mobile Bindings CI — iOS 15 XCFramework (device + simulator) | [Run 48052473156](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48052473156), job `147429438594` | `f833c38550c19212035f5996ac2e084ebbb92c94` | completed / success |

Both platform job steps all concluded success, including AAR/XCFramework packaging and emulator/simulator smoke and upload; Rust job succeeded through format/clippy/build/test/verify-m8/cargo-deny. These runs revalidate the documentation-bearing PR head; source implementation SHA remains `630aa127f06dcfa6b249791136454c0c27cb013f`.

Exact docs-head workflow ZIP artifacts:
- Android: artifact `16164466412`, 2,031,124 bytes, SHA-256 `f6ad140b5f38169a60ab0bf435d281cfb91008f15edc17438147d5a85ce78a1a`.
- iOS 15 XCFramework: artifact `16164339123`, 35,129,262 bytes, SHA-256 `0cf3ea45626f58fae87191ce4cfd74145d324d685abb64298660ba262acf2a4c`.

Again, these are workflow ZIP archive digests only. CI results do not establish physical-device operation, live-upstream parity, production credentials/signing, DRM behaviour, production performance/RSS or reuse/redistribution rights.

## 6. Independent Auditor scope and output contract

Perform a fresh independent review of the complete current candidate:
1. Re-read live main, rotator-state, branch, PR #8, exact current head, full 17-path diff, prior report, this handoff, current `docs/PARITY_ACCEPTANCE.md`, `PARITY_MATRIX.md`, `PARITY_ACCEPTANCE.md`, `AGENTS.md`, policy and roadmap.
2. Review all KEEP rows and relevant baseline/handoff evidence; inspect manifest path-set and blob identities, every provenance file and fixture, source reuse/right claims, license/NOTICE/attribution gaps, dependency checks, error/secret/URL semantics, concurrency/resource/cancellation, ABI/FFI/platform build constraints and exact code/doc-head CI logs/artifacts.
3. Independently reproduce both prior P1 cases and add adversarial boundary probes; verify code line numbers from the final candidate. Do not modify production code, tests, fixtures or CI and do not merge.
4. Report P0/P1/P2 with stable finding ID, severity, exact file/line, evidence, impact, reproduction, and objective acceptance criteria. State explicitly what CI proves and does not prove.
5. Write the audit report and Auditor→next-role handoff to `rotator-state`, commit them, then re-read to verify persistence. If P0/P1 remain, return one remediation batch to DEVELOPER on this same branch/PR. Only if P0/P1=0 and audit passes, hand off to independent REVIEWER; do not self-review or merge.

## 7. Retained gates, counters and forbidden transitions

- `PM-FIXTURE-029_GLOBAL_AUDIT` remains OPEN until independent fixture-by-fixture origin/source-right and verifier audit is accepted.
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. MIT repository/package licensing and cargo-deny green do not grant Go Core, OpenHongguo, third-party source or fixture redistribution rights; source/origin, dependencies, NOTICE/attribution and maintainer authorization remain separate release gates.
- `AUD-M6-007` and `AUD-M7-018` remain pending independent Reviewer disposition.
- Preserve counters exactly: `root_attempt_count=205`, `strategy_switch_count=34`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=204`. No new infrastructure failure was observed.
- Local Rust toolchain remains unavailable; no local cargo/rustc/rustfmt/clippy/Gradle/Xcode invocation is claimed.
- No merge, tag, public AAR/XCFramework, GitHub Release, public SDK asset, or DONE is authorized. No background worker exists. Retained M6/M7 refs cleanup remains deferred and is not a gate.
