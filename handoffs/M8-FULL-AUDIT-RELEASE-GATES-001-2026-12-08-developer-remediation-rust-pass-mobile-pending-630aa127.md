# M8 Developer Progress Handoff — Remediation Candidate 630aa127

- Work item / failure group: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Role: DEVELOPER; next role remains DEVELOPER because platform CI for the current exact head has not completed.
- Branch / PR: `rotator/m8-full-audit-release-gates-20261208` / PR #8 (OPEN, not merged).
- Base / main SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`.
- Current code and PR head SHA: `630aa127f06dcfa6b249791136454c0c27cb013f`.
- Documentation-bearing parent SHA: `618a884dbe1d19a6fac43fd9ed362e8115e58796`; the current two remediation commits modify only `crates/parity-cli/src/main.rs` after that docs head.
- Remediation commits, in order:
  - `4b62287046d5070b813318966f01a94ece6e820e` — implement JSON escape-aware URL validation, PEM private-key label parsing and regression coverage.
  - `630aa127f06dcfa6b249791136454c0c27cb013f` — correct the negative URL regression fixtures to use `outside.example.net.evil`. The earlier test used `outside.example.net`, which is in the verifier's explicitly reserved `example.net` domain family and therefore was not a valid negative control.
- Diff since the prior docs head: one path only, `crates/parity-cli/src/main.rs`; no fixture bytes, KEEP entries, Cargo dependencies, CI workflows, or other paths changed.

## AUD-M8-001 — URL scanner Unicode escape bypass
- The scanner now checks raw text, a JSON-escape-decoded scan view, and recursively decoded JSON string values/object keys.
- Added coverage for escaped scheme character `\\u0068`, escaped colon `\\u003a`, nested JSON values, malformed escape/JSON URL-like forms, plus positive escaped reserved-host controls (`.invalid`, `.test`, localhost).
- Existing raw/uppercase/escaped-slash/wrapper/malformed-separator tests remain.
- Candidate CI caught an invalid negative test host (reserved `example.net`), not a production-code assertion failure. That control was corrected to the non-reserved `outside.example.net.evil` host and is now on the current candidate SHA.

## AUD-M8-004 — PEM private-key label false negative
- Added a bounded, case-insensitive PEM armor-label parser for generic/encrypted PRIVATE KEY and RSA/EC/DSA/OPENSSH PRIVATE KEY labels.
- Added private-key detection regressions, PUBLIC KEY/certificate/documentation controls, and preservation checks for existing bearer/GitHub/AWS markers.

## Exact-SHA CI
- Initial post-remediation Rust Fast run `48049571148`, job `147419461676`, head `4b62287046d5070b813318966f01a94ece6e820e`: completed FAILURE at the negative URL test because `outside.example.net` is a reserved fixture domain. Format, Clippy and Build passed; the test job failed; M8 verifier and dependency checks were skipped. This was an engineering/test-control correction, not an infrastructure failure.
- Current Rust Fast run `48049896082`, job `147420609529`, exact head `630aa127f06dcfa6b249791136454c0c27cb013f`: completed SUCCESS. Release panic/unsafe policy, Format, Clippy, Build, Test, M8 fixture provenance/Android package verifier and dependency license/advisory checks all passed. The final workflow cleanup steps succeeded; the M0-only reporting step was skipped as expected.
- Current Mobile Bindings run `48049896064`, exact head `630aa127f06dcfa6b249791136454c0c27cb013f`: still queued/in progress at this checkpoint. Android job `147420757272` has completed setup, checkout, Rust toolchain, Java, Android SDK/NDK/CMake and Gradle setup; pinned header generator is in progress. Header-symbol verification, native/M8 contract tests, AAR build/package inspection, emulator/minified Release consumer smoke and artifact upload are pending. iOS 15 job `147420756515` is queued with no steps started. Pending steps are not failures.
- A superseded Mobile Bindings run `48049571117` for the earlier SHA `4b62287046d5070b813318966f01a94ece6e820e` was cancelled after the PR head advanced; its Android setup/header/native steps had succeeded and AAR build had been cancelled. It is not evidence for current code SHA.

## Remaining work / gates
1. Continue to re-read PR #8, active branch HEAD and exact-head Mobile Bindings run `48049896064`; inspect every Android/iOS step and exact-run artifacts.
2. On exact all-pass, append the new code SHA, exact Rust/Mobile run/job/step evidence and current artifact IDs/sizes/archive SHA-256 to `docs/PARITY_ACCEPTANCE.md` in a docs-only commit; keep workflow ZIP hashes explicitly distinct from extracted/published package hashes.
3. Re-read the resulting PR head and any applicable workflows; prepare a fresh independent AUDITOR handoff covering exact code SHA `630aa127f06dcfa6b249791136454c0c27cb013f` and the documentation-bearing PR head.
4. If current platform CI fails, retrieve all failing logs and remediate on this same M8 branch/PR; rerun exact-SHA Rust Fast and both platform jobs.
5. Do not merge, tag, publish or mark DONE. Keep `AUD-M8-002`/`AUD-M8-003` fixes, `AUD-M6-007)/`AUD-M7-018` Reviewer dispositions pending, `PM-FIXTURE-029_GLOBAL_AUDIT` open, and `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` open. Release/tag/DONE remain unauthorized.
6. No local Rust toolchain was available; no local Cargo commands are claimed. No infrastructure failure is counted. No background worker exists.
