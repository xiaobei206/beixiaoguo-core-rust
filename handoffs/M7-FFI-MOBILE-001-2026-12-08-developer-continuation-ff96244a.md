# M7-FFI-MOBILE-001 — Developer continuation, final PR head ff96244a

- Checkpoint: 2026-12-08 UTC.
- Current role: DEVELOPER; next role: DEVELOPER until final-head CI passes.
- Main/base SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`.
- Implementation code SHA: `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`.
- Current PR head (documentation-bearing): `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`.
- PR #7: OPEN_DRAFT; 41 changed files; `docs/PARITY_MATRIX.md` unchanged.
- Acceptance blob: `f4394494bb7079c3ee7e842f9e502640e5688b09`.
- Rust workflow SHA: `c6b364018c39f2fa736d54aee4ccdba5152964d2`; Mobile workflow SHA: `dbf307759756924e66489bafa8b72ff249c5ab9f`.

## Completed implementation validation at code SHA

Rust Fast run `47976143085` / job `147173860619`: completed success, exact code SHA match. Release panic/unsafe policy, Format, Clippy, Build, Test and dependency/license/advisory checks all passed; total 247 passed / 0 failed, cargo-deny advisories/bans/licenses/sources all OK.

Mobile Bindings run `47976143070`, exact code SHA match, completed success:
- Android job `147173985361`: exact Release AAR built and used in emulator instrumentation; 1 test started/finished, Gradle task passed. Artifact ID `16130892227`, 1,978,727 bytes, SHA-256 `f91230342ec84f0f41412ea1567d51114bf6724d4db28707139f857e910b8029`.
- iOS job `147173985167`: iOS 15 device+simulator XCFramework built; simulator ABI/ProfileJSON/Cancel/close-drain smoke passed. Artifact ID `16130776720`, 34,810,948 bytes, SHA-256 `cb04895b74d340e407e8a869b736a0f8a81b2e9459662f1065f108d3f0876cb7`.
- Both artifact metadata records bind to run `47976143070` and code SHA `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`.

## Current final PR-head CI

The acceptance ledger was corrected to the live PR changed-file count of 41. Latest PR head is `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`; implementation code is unchanged from `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`. Because the overall PR diff still includes Core/bindings/fixtures paths, both path-filtered workflows were triggered on this documentation-bearing PR head:
- Rust Fast run `47977673575`, job `147179006900`; run is in progress, current step was Swatinem Rust cache (job steps then proceeded to Clippy).
- Mobile Bindings run `47977673561`; Android job `147179121182`, iOS job `147179120653`; run was in progress/pending setup at last read. Exact final head SHA must be checked on every job, step and artifact.
- Earlier docs-head runs on `805ff7e...` are superseded by this final head. The old docs-head Rust run `47977440257` passed, but does not substitute for `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`. The old docs-head Mobile run `47977440241` was still in progress at last check.

## Implementation response to previous audit
The previous audit (blob `d133434d1793fab046b0f01ad3d236d6a6f3eac9`) reviewed only old SHA `cc576c045a9f420fc5bf1b2e16a1f30a821a1a11` and returned P0=0, P1=2, P2=2. This new candidate implements:
- AUD-M7-009: strict Android/iOS target pairs and host-computed digest/byte-length/Core-version/ABI comparison, SDK façades, positive/negative tests and verifier integration.
- AUD-M7-010: client-level C ABI call admission/drain and bounded close sequence; raw ABI tests for ProfileJSON and ResetProfile.
- AUD-M7-011: actual guarded panic-boundary regression, error-envelope assertion and ABI string freeing.
- AUD-M7-012: Android emulator smoke consumes exact Release AAR.

Final implementation blobs: `lib.rs=8c89e7d3135ca9e990cc0a21004c500b651af0af`; `ffi.rs=e9e1fd766ac42af07c1f81aff98d0e9fe5e2126c`; `verify.rs=e02fa3bf92b9c27b036d80b19575f010fcabd571`; Kotlin `a9ad16080af65c4b5f262b0dc7b521e2384f3778`; Swift `d2b155ed799604bd829b6dd41a0b31c968d3b3d2`.

Counters: root_attempt_count=158; strategy_switch_count=22; infra_failure_count=1 (unchanged); same_root_failure_streak=0; last_deep_replan_at_root_attempt_count=158. The repeated Format root was addressed using exact rustfmt diagnostics; after the third failed candidate, tests were moved into the permitted FFI module, panic! replaced with resume_unwind, expect removed and barriers made failure-safe. These were engineering failures, not infrastructure issues.

## Next
1. Verify runs `47977673575` and `47977673561` fully complete/succeed on exact head `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`, and fetch every job/step plus exact-run artifacts/hashes.
2. If either fails, collect all failure logs and do one remediation batch on the same branch/PR; rerun on the new exact SHA.
3. After green final-head CI, refresh the whole PR diff, KEEP rows, fixture/source/provenance/license evidence and CI; then transfer to a fresh independent AUDITOR. The old audit cannot approve the new SHA.
4. No self-audit, self-approval, merge, tag or Release. PM-FIXTURE-029 and AUD-M0-002 remain open; AUD-M6-007 remains an M8 follow-up. Local Rust toolchain is unavailable; checks are GitHub Actions only. No background worker was started.
