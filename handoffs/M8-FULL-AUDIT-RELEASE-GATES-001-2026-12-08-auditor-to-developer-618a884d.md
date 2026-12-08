# M8 Independent Auditor → Developer Handoff

- Work item / failure group: M8-FULL-AUDIT-RELEASE-GATES-001
- Decision: **RETURN_TO_DEVELOPER — two P1 verifier blockers; one complete remediation batch required**
- Existing branch / PR: rotator/m8-full-audit-release-gates-20261208 / PR #8 (OPEN, not merged)
- Base SHA: 5bf7a6325001b95307760f2cfc32022947fa1570
- Audited implementation/code SHA: 81d6043c01e09326491225afee6b2a04e29990b5
- Audited documentation-bearing PR head: 618a884dbe1d19a6fac43fd9ed362e8115e58796
- Independent audit report: audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-audit-618a884d.md
- Findings on the current M8 candidate: P0=0, P1=2, P2=0
- This handoff is not a Reviewer decision, merge authorization, legal rights grant, or release authorization.

## Required remediation batch

1. **AUD-M8-001 — P1 — JSON Unicode-escaped URL scheme bypass**
   - Affected: crates/parity-cli/src/main.rs:1008–1035, fixture_urls_are_reserved.
   - The guard normalizes escaped slashes but scans raw bytes. Valid JSON strings {"url":"\u0068ttps://outside.example.net/path"} and {"url":"https\u003a//outside.example.net/path"} decode to external HTTPS URLs but can pass the raw scanner.
   - Inspect decoded JSON string values recursively or implement equivalent complete escape decoding. Fail closed on malformed/ambiguous URL-like encodings. Add negative regressions for both escaped forms and positive reserved-host equivalents while retaining all current URL tests.

2. **AUD-M8-004 — P1 — PEM private-key marker false negative**
   - Affected: crates/parity-cli/src/main.rs:1082–1089, fixture_has_obvious_secret_marker.
   - The current literal -----begin private key misses standard PEM labels such as -----BEGIN RSA PRIVATE KEY-----, -----BEGIN EC PRIVATE KEY-----, -----BEGIN OPENSSH PRIVATE KEY----- and -----BEGIN DSA PRIVATE KEY-----.
   - Detect standard private-key armor labels case-insensitively with a bounded label parser/pattern. Add regression tests for generic PRIVATE KEY plus RSA/EC/DSA/OPENSSH labels, and a clean non-private-key/public-key control. Preserve existing bearer/GitHub/AWS checks.

## Findings already corrected in this candidate

- AUD-M8-002 is closed by the revised manifest schema/source_map and provenance wording: 116 inherited base entries plus four M8-authored supplements; the four supplement paths were absent at base and added by bootstrap commit 1a2876b276c724b79175cd80b82055d9e4f52c24, whose parent is the exact base SHA.
- AUD-M8-003 is closed by explicitly labelling the semicolon case as a validator-level test for an already-parsed cookie value, not raw Set-Cookie parsing.
- AUD-M6-007's technical remediation is verified against the pinned Go captureAnonymousGuestCookies semantics; keep it pending the independent Reviewer's formal disposition.
- AUD-M7-018's technical remediation is verified: library + smoke consumer minSdk 24, API-24 NDK linkers, README/verifier alignment and exact Android CI smoke. Keep it pending the independent Reviewer's formal disposition.

## Revalidation after the batch

- Keep all work on the existing M8 branch and PR #8. Do not create internal slice work items, additional commits/PRs for separate pieces, or a new milestone branch.
- Preserve all current fixture bytes/hashes, previous M1–M7 semantic verifiers, KEEP entries, API-24 package contract and source-rights non-claims.
- Run the required available preflight as possible; local toolchain is currently recorded unavailable, so do not claim local Cargo tests. Push one atomic remediation batch and verify exact new PR-head Rust Fast and both Mobile Bindings workflows, including all jobs, steps, emulator/simulator smoke and artifact uploads.
- Then request independent AUDITOR re-review of the exact new code SHA and complete PR diff. Do not hand directly to REVIEWER while either P1 remains.

## Retained gates and counters

- PM-FIXTURE-029_GLOBAL_AUDIT remains OPEN until the verifier findings and fixture-by-fixture source/origin review are independently accepted.
- AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE remains OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION. No root MIT or Git blob hash inference may substitute for source, fixture, dependency, NOTICE/attribution and maintainer authorization evidence.
- AUD-M6-007 and AUD-M7-018 remain pending independent Reviewer disposition.
- No merge, force update, tag, public AAR/XCFramework, GitHub Release or DONE authorization.
- Preserve counters unchanged: root_attempt_count=204, strategy_switch_count=34, infra_failure_count=1, same_root_failure_streak=0. No new infrastructure failure was observed.