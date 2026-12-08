# M7-FFI-MOBILE-001 — DEVELOPER to independent AUDITOR handoff

## Candidate identity and live refs

- Repository: xiaobei206/beixiaoguo-core-rust
- Milestone/work item: M7 / M7-FFI-MOBILE-001
- Main/base SHA: 94bfada8ee78ce58521bb6b51f028b1546f7f006
- Implementation code SHA: 822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997
- Current PR #7 head (docs-bearing): ff96244aa0d524b72a76b80c8a6c3939b7b87c82
- Branch: rotator/m7-ffi-mobile-bindings-20261207
- PR state: OPEN_DRAFT, base main, not merged.
- PR changed-file count: 41. All changed paths are in M7 scope; docs/PARITY_MATRIX.md is unchanged.
- Acceptance ledger: docs/PARITY_ACCEPTANCE.md, blob SHA f4394494bb7079c3ee7e842f9e502640e5688b09
- Rust workflow definition SHA: c6b364018c39f2fa736d54aee4ccdba5152964d2
- Mobile workflow definition SHA: dbf307759756924e66489bafa8b72ff249c5ab9f
- rotator-state parent SHA before this handoff: 73a3e6863c90fe4d1d1ffc5fd3f89479132bd868

PR body was updated after final verification. No code or PR-head changes occurred after CI.

## Prior audit and required independent review

Prior Auditor report path: audits/M7-FFI-MOBILE-001-2026-12-08-audit-cc576c04.md
Audit blob SHA: d133434d1793fab046b0f01ad3d236d6a6f3eac9.
That audit reviewed only old code SHA cc576c045a9f420fc5bf1b2e16a1f30a821a1a11 and found P0=0, P1=2, P2=2, returning the work to Developer. It is not approval of this candidate.

The independent AUDITOR must re-read live main, rotator-state, the full current PR diff and final exact-head CI. Independently re-evaluate:
- AUD-M7-009: strict supported platform/architecture targets and comparison of actual downloaded asset digest, byte length, Core version and ABI.
- AUD-M7-010: all non-Close raw C-ABI calls admitted under client-wide gate; Close stops admission, cancels, drains all admitted calls and runtime callbacks within one bounded deadline, then clears profile.
- AUD-M7-011: actual panic containment/error envelope and ABI allocation free path.
- AUD-M7-012: Android smoke uses the exact Release AAR produced by the workflow.
- All M7 KEEPs, baseline Go implementation/contracts, test fixtures/provenance/source rights/licenses, ABI layout/export/symbol checks, Rust ownership/panic/unsafe constraints, JNI and Swift FFI boundary/lifetime, concurrency/cancellation/timeout/resource/error semantics, Android/iOS minimum target/platform builds, exact-head CI and artifacts.
- Scope compliance and any unaddressed P2 or limitations.

The Auditor must write an independent report and a fresh handoff to rotator-state, then re-read and verify it. Do not edit candidate production code or tests as Auditor. If P0/P1 exists, return one consolidated remediation batch to Developer on this same branch/PR. If P0/P1=0 and audit approves, hand off to a separate REVIEWER; do not merge.

## Developer remediation included on implementation SHA

- AUD-M7-009: supported tuples Android arm64-v8a / x86_64, iOS arm64-device; lowercase SHA-256 syntax; VerifyUpdateAsset compares host-observed SHA-256, byte count, target, Core version and ABI against manifest/current ABI. Kotlin/Swift wrappers; positive and negative tests; verify-m7 invokes the comparisons. README documents host-side hashing and trusted manifest requirements. This is an integrity comparison, not publisher authentication.
- AUD-M7-010: ClientCallGate admits every non-Close C ABI call with RAII leases and Condvar drain. Close removes handle from future lookup, stops admission, marks closed, cancels playback/host/runtime/prefetch, drains admitted calls and Runtime callbacks under one capped grace deadline, then clears profile state. Deterministic raw ABI tests cover ProfileJSON and ResetProfile.
- AUD-M7-011: FFI guarded panic regression uses resume_unwind, asserts the panic error envelope and frees the response with bxg_free_string.
- AUD-M7-012: separate Android Release-AAR smoke app consumes beixiaoguo-core-release.aar built in the same job and runs emulator instrumentation.

Key implementation blob SHAs:
- crates/core-ffi/src/lib.rs: 8c89e7d3135ca9e990cc0a21004c500b651af0af
- crates/core-ffi/src/ffi.rs: e9e1fd766ac42af07c1f81aff98d0e9fe5e2126c
- crates/core-ffi/src/verify.rs: e02fa3bf92b9c27b036d80b19575f010fcabd571
- Kotlin wrapper: a9ad16080af65c4b5f262b0dc7b521e2384f3778
- Swift wrapper: d2b155ed799604bd829b6dd41a0b31c968d3b3d2
- Binding README: 78a91895d10784647f95470e0f31e9672913cb35
- Android Release AAR smoke Gradle: 8c478ff65c5de372db74b944c41420cc594ef998
- Android Release AAR smoke instrumentation: 225a5efd2ede91bd23a5225dc1bf8724e0f4648e

## CI — all checks passed on exact final PR head

All exact-head assertions were re-fetched against ff96244aa0d524b72a76b80c8a6c3939b7b87c82. PR head, branch head, every run head SHA and artifact workflow metadata matched.

Rust Fast CI:
- Run 47977673575; job 147179006900; completed/success.
- Release panic/unsafe policy, Format, Clippy, Build, Test, dependency/license/advisory checks all succeeded.
- Workspace test binaries: 247 passed, 0 failed.
- cargo-deny: advisories=ok, bans=ok, licenses=ok, sources=ok.

Mobile Bindings CI:
- Run 47977673561; completed/success.
- iOS job 147179120653: every step successful; iOS 15 device+simulator XCFramework build; simulator ABI, ProfileJSON, Cancel and close/drain smoke passed; upload succeeded.
- Android job 147179121182: every step successful; Android AAR build, KVM, exact Release AAR emulator smoke (one test started and one finished; Gradle build successful), upload succeeded.
- M7 verifier passed in both jobs, including fixture provenance hashes, mobile API inventory, supported-target and actual asset digest/size/version/ABI comparisons.

Final-head artifacts (both metadata records bind to run 47977673561 and exact PR head ff96244aa0d524b72a76b80c8a6c3939b7b87c82):
- Android AAR artifact ID 16131697389; size 1978727 bytes; digest sha256:9c347e7f5214f2c6a1b47a5f380027a360b71df10fea4fd1c5cfcb8e879463b2.
- iOS 15 XCFramework artifact ID 16132270078; size 34810942 bytes; digest sha256:734dec98df3abcbc6b9e1a5936d3023ba2050cfb1a96f1dfe90d831f1bf0b2af.

Earlier implementation-code-SHA checks also passed on 822816c0a4f7f98ba49b7bc2ef4bbf3ee515c997 (Rust run 47976143085; Mobile run 47976143070) with distinct artifact IDs/digests in docs/PARITY_ACCEPTANCE.md. Do not mix those artifacts with final-head artifacts above.

## Acceptance boundaries and retained gates

- Acceptance ledger is developer evidence, not an acceptance decision.
- CI covers GitHub-hosted builds and synthetic/emulator/simulator smoke only. No physical-device test is claimed.
- Does not establish live upstream parity, production update-channel trust, publisher authentication, DRM credentials/behavior, signing-key security or production performance/RSS.
- PM-FIXTURE-029 global fixture audit remains open.
- AUD-M0-002 source-rights/NOTICE/license gate remains mandatory before public Release.
- AUD-M6-007 remains a follow-up for M8.
- No merge, tag or Release is authorized. PR remains draft/open pending independent Auditor and Reviewer.

## Counters and failure RCA

Preserved monotonic counters: root_attempt_count=158; strategy_switch_count=22; infra_failure_count=1 (unchanged); same_root_failure_streak=0; last_deep_replan_at_root_attempt_count=158.

Earlier failed candidates were engineering failures: Format on 56d41ab2... / run 47975363150; repeated Format on a658d98a... / run 47975594503; Clippy test-policy failures on 7c2e4973... / run 47975800297; final Format layout on 0b1d88af... / run 47976030609. Switched to exact rustfmt CI diagnostics after repeated Format failure. After the third failed candidate, substantive RCA moved raw ABI tests into the FFI module, changed panic test to resume_unwind, removed expect and made barriers release before assertions. No infrastructure failure was counted.

## Next role

DEVELOPER work is complete for this candidate. Next role is an independent AUDITOR. No self-audit or self-approval. No background worker has been started.