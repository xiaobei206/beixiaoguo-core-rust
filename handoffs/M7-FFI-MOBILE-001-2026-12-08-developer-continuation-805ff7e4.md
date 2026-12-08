# M7-FFI-MOBILE-001 — Developer handoff, final docs-bearing PR head awaiting CI

Checked 2026-12-08 UTC. Role remains DEVELOPER; next role is DEVELOPER until final PR-head CI evidence is checked.

## Live refs
- Main/base: `94bfada8ee78ce58521bb6b51f028b1546f7f006`.
- Code implementation SHA: `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`.
- PR #7 branch: `rotator/m7-ffi-mobile-bindings-20261207`.
- Current PR HEAD / docs-bearing SHA: `805ff7e406b4f603a49f690123a4de761e76e732`.
- PR state: OPEN_DRAFT; base `main`.
- M7 acceptance document blob SHA: `423b25e142438af93d3dc13b3d8f8d06b5f5f278`.
- Rust workflow definition SHA: `c6b364018c39f2fa736d54aee4ccdba5152964d2`.
- Mobile workflow definition SHA: `dbf307759756924e66489bafa8b72ff249c5ab9f`.

## Remediation status
Prior independent audit of `cc576c045a9f420fc5bf1b2e16a1f30a821a1a11` returned P0=0, P1=2, P2=2 (audit blob `d133434d1793fab046b0f01ad3d236d6a6f3eac9`). On the new code SHA `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`, developer remediation was implemented for AUD-M7-009 through AUD-M7-012:
- AUD-M7-009: strict platform/architecture tuples and host-observed digest/length/version/ABI checks, with Kotlin and Swift wrappers and positive/negative tests.
- AUD-M7-010: client-level admission/drain around all non-Close C-ABI calls; close blocks new admissions, cancels active work, drains admitted calls/runtime callbacks under one deadline, then clears profile state; raw C-ABI concurrency tests cover ProfileJSON and ResetProfile.
- AUD-M7-011: actual FFI panic boundary regression verifies envelope and releases owned string.
- AUD-M7-012: Android sample app consumes the exact Release AAR and runs emulator instrumentation.

Key final code blobs:
`lib.rs=8c89e7d3135ca9e990cc0a21004c500b651af0af`;
`ffi.rs=e9e1fd766ac42af07c1f81aff98d0e9fe5e2126c`;
`verify.rs=e02fa3bf92b9c27b036d80b19575f010fcabd571`;
Kotlin `a9ad16080af65c4b5f262b0dc7b521e2384f3778`;
Swift `d2b155ed799604bd829b6dd41a0b31c968d3b3d2`;
workflow `dbf307759756924e66489bafa8b72ff249c5ab9f`.

The PR's live changed-file inventory contains 40 M7-authorized paths and excludes `docs/PARITY_MATRIX.md`. No KEEP rows were changed.

## Completed code-SHA CI and artifacts
Exact implementation code SHA `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`:
- Rust Fast run `47976143085`, job `147173860619`, completed/success. All policy/Format/Clippy/Build/Test/cargo-deny steps passed; 247 tests passed, 0 failed; advisories/bans/licenses/sources all `ok`.
- Mobile Bindings run `47976143070`, completed/success. Android job `147173985361`: Release AAR build, exact Release-AAR emulator smoke, artifact upload all passed. Gradle reported one test started and one finished, and the connectedDebugAndroidTest task succeeded. iOS job `147173985167`: iOS 15 device+simulator XCFramework build, simulator ABI/ProfileJSON/Cancel/close-drain smoke and artifact upload all passed.
- Android artifact ID `16130892227`, size 1,978,727 bytes, digest `sha256:f91230342ec84f0f41412ea1567d51114bf6724d4db28707139f857e910b8029`.
- iOS artifact ID `16130776720`, size 34,810,948 bytes, digest `sha256:cb04895b74d340e407e8a869b736a0f8a81b2e9459662f1065f108d3f0876cb7`.
- Both artifact records explicitly bind to run `47976143070` and code SHA `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`.

## Final PR-head CI after acceptance-ledger docs commits
Acceptance evidence was committed separately from implementation code. Code SHA remains `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`; final PR head is docs-bearing `805ff7e406b4f603a49f690123a4de761e76e732`. The docs file blob is `423b25e142438af93d3dc13b3d8f8d06b5f5f278`.
- The initial ledger commit `d9acd36b0a6c23e1fd264b33ffdb4e32e8268314` was followed by correction commit `805ff7e406b4f603a49f690123a4de761e76e732` because GitHub PR path filters apply to the overall changed PR file set (the PR still includes bindings/core files). The latest runs were queued against the final PR head:
  - Rust Fast run `47977440257`.
  - Mobile Bindings run `47977440241`.
- Both must finish on the exact PR head `805ff7e406b4f603a49f690123a4de761e76e732`; fetch all jobs, steps and artifact metadata. The earlier code-SHA runs remain valid evidence of implementation code `822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997`, but they do not substitute for this docs-bearing PR-head check.
- Do not alter docs again after these runs without reassessing workflow triggers and exact head.

## RCA and preserved counters
Engineering CI failures before the green code SHA:
- `56d41ab2c41fff1c1ee500ca974ac82ba7b4e0c9` / run `47975363150`: Format.
- `a658d98ae8f181fae6c020f43d8261409ebdc511` / run `47975594503`: repeated Format root.
- `7c2e49730c7b3abcb6f593deb041404cd0beb763` / run `47975800297`: Clippy unsafe/panic/expect test-policy violations.
- `0b1d88af992cf69a77c8bc35aea1b9ee4a91f01a` / run `47976030609`: remaining rustfmt layout.

After repeated Format failure, switched to exact rustfmt diagnostics. After the third failed candidate, did substantive RCA/replan: moved raw ABI tests into the dedicated FFI module, used `resume_unwind`, removed `expect`, and ensured synchronization barriers are released before assertions. Current code-sha CI passes. No infrastructure failure was established.
- root_attempt_count 158
- strategy_switch_count 22
- infra_failure_count 1 (unchanged)
- same_root_failure_streak 0
- last_deep_replan_at_root_attempt_count 158

## Next work
1. Verify Rust run `47977440257` and Mobile run `47977440241` both complete/success against exact PR head `805ff7e406b4f603a49f690123a4de761e76e732`. Check Android Release AAR emulator smoke, iOS simulator lifecycle smoke and artifact upload metadata.
2. If either fails, collect complete failure logs and fix in one batch; rerun relevant CI on the new exact SHA.
3. Once final-head CI is green, refresh the full PR diff, KEEPs, source/provenance/license and fixture evidence; then transfer to a fresh independent AUDITOR for audit of the new exact PR head. The prior audit does not close findings on this SHA.
4. Do not self-audit, self-approve, merge, tag or release. PR #7 remains draft/open pending independent Auditor and Reviewer decisions. PM-FIXTURE-029 and AUD-M0-002 remain open; AUD-M6-007 is retained as M8 follow-up.

Local Rust tooling unavailable here; all Rust checks stated above are GitHub Actions evidence. No background worker was started.
