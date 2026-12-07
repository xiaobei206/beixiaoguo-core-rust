# M4 Developer Handoff — 2026-12-06

## Role and state

- Previous role: DEVELOPER
- Next role: DEVELOPER
- Mode: BUILD
- Milestone/work item/failure group: M4 / M4-PLAYBACK-DRM-001
- Main base SHA: `cb43301f2655d391210a92c4b8a24c63e6bcb60f`
- Current PR: [#4](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/4), open and draft; do not merge.
- Candidate branch: `rotator/m4-playback-drm-20261206`
- Candidate SHA at handoff preparation: `e3376e9117669daecf024219dc7c76cc9ff87d53` (must re-fetch before writing code or claiming CI).
- Global pre-Release gate: `AUD-M0-002` remains OPEN. M6 KEEP `PM-CATALOG-017` remains unchanged.

## Deep replan — triggered at cumulative root attempt 100

The durable counters were 84 root failures when the previous M4 assignment began. Twenty further engineering-root CI failures have occurred; cumulative `root_attempt_count=104`. Cancelled runs #208 and #209 are not engineering failures. Prior success #205 does not reset the cumulative count. The last deep-replan marker is now 100; next deep replan is due at 150. Preserve all counters and this work item's failure group.

A repeated single-file, monolithic resolver expansion led to repeated formatting churn and late lint discovery. The strategy has changed from extending one large resolver in repeated patches to **vertical M4 slices with separate module boundaries and exact-SHA gates**. Existing parser/model, identity cache and route-orchestration code is retained as candidate work; further protocol-adapter work must be a separate module and independently tested. CI failure logs are the evidence source; collect all findings for a slice, make one complete correction set, then let the exact-head workflow finish before another change.

Revised M4 work breakdown:

1. **M4A — Playback models, stream selection, Dynamic/DASH parsing and DRM envelope isolation.** Implemented in the current candidate; synthetic-only fixture and key derivation tests exist.
2. **M4B — Playback identity lifecycle.** Implemented in the current candidate: process-local identity separate from catalog profile, TTL/generation, single-flight refresh, invalidation/close and redaction tests. Verify owner cancellation semantics during the next review/development pass; an individual caller must not accidentally cancel a shared refresh needed by other waiters.
3. **M4C — Bounded route orchestration.** Implemented in the current candidate: ordered routes, shared request budget, response bounds, retry/fallback ceilings, explicit unavailability evidence, terminal auth/rate-limit/server failures, identity recovery and synthetic FakeTransport cases. Exact CI remains pending/needs repair.
4. **M4D — Concrete V103 playback protocol adapter.** Not yet implemented. Add a separate adapter module that maps Go Core's pinned V103 route requests, body/query/header/signing contracts to the existing `core-protocol` signing/transport interfaces. Do not change catalog profile persistence. Compare against Go Core at `b4e4685d1f41246b2d418c68322853c4b88a3541`; never copy Go source.
5. **M4E — Complete parity/acceptance closure.** Add deterministic request/response fixtures and end-to-end FakeTransport matrix through the real adapter, complete `verify-m4`, validate all KEEP rows and exact candidate CI; only then hand off to AUDITOR. No live service credentials or real DRM data.

This split changes the implementation route materially: protocol-specific wire mapping is separated from generic resolution and identity lifecycle; each sub-slice must pass exact-SHA CI before the next slice is layered on. It does not lower any acceptance or safety gate.

## Candidate implementation present

- Workspace adds `core-playback`; parity CLI includes `verify-m4`.
- `core-playback/src/lib.rs`: playback/stream/selection contracts, bounded V103 Dynamic/DASH parsing, separately preserved fallback candidate, protected stream-scoped KeyMaterial, synthetic Spade derivation, URL/input validation, serialization/Debug redaction.
- `core-playback/src/identity.rs`: process-local identity and TTL/generation/single-flight cache with close/invalidate cancellation and synthetic concurrency tests.
- `core-playback/src/resolver.rs`: generic protocol/transport contracts, route ordering, retry limits, request budget sharing, bounded response handling, fallback host/query policy, diagnostics and FakeTransport regression matrix.
- `fixtures/m4/*`: synthetic-only Dynamic/DASH and Spade golden fixtures.
- `docs/PARITY_ACCEPTANCE.md`: M3 final acceptance row appended; existing M3 evidence preserved.

## CI failure ledger for this M4 developer slice

All entries below are Rust Fast CI engineering failures (not infrastructure failures):

| Run | Candidate SHA | Primary failing step/root |
|---:|---|---|
| 47731526862 (#190) | `ffae77baf8906af16653a0650daf2a78bf55230d` | Format |
| 47731623939 (#191) | `eeac646725b5d4ec7b37d822aa58d9943cc71e2f` | Format |
| 47731787017 (#192) | `998fc1120845a1fe7c2d0e45115609499ea86d39` | Clippy/compile |
| 47731950693 (#193) | `0e856eeaab64ac006e86a683ebd4511d41bfe59f` | Test — invalid synthetic Spade vector |
| 47732106760 (#194) | `8b2388ea325a609ffa8a4d9c8925d1f0690f3279` | Test — invalid synthetic Spade envelope |
| 47732290516 (#195) | `6ddc3de0c9328da3a3a2219369d5e7efd8464e72` | Format |
| 47732526248 (#197) | `ddee66b40e3514b038e6dd8f3fb2aea43f855c10` | Format |
| 47732564598 (#198) | `cc610f68f709015e9d25d651167da4d57255d007` | Format |
| 47732745467 (#200) | `1b05f37b7ff54a5bd677688ac19cf537454addc4` | Format |
| 47732855107 (#201) | `c553c5e99f619e4f3e18a5cee560604e0572c317` | Format |
| 47732901245 (#202) | `b50b7bcc440d530ecff8a5274098402b854e67e9` | Clippy |
| 47733035426 (#203) | `c9353a450b1baad73d40faf11b7c595c85c20f95` | Clippy |
| 47733136023 (#204) | `0a01577ace520d02a355cdae98265e458a955834` | Format |
| 47733459046 (#206) | `cf4eac238151404d7359f4fdeb2b791f2d3285b6` | Format |
| 47733478959 (#207) | `c89cc656fba7dfef51675810e9de4af396266c2d` | Format |
| 47733558665 (#210) | `b2dcd7b0ac9687fa18c5ec9701efadd332846988` | Format |
| 47733679453 (#211) | `7932a4457ad774fd197695fb2a8654a2e988c671` | Format |
| 47733708885 (#212) | `d8568a15849c9b7552ce5a20cce7d5e7498b3b96` | Format |
| 47733763942 (#213) | `15748cbea725b5ffd5aa290dc8237e94813e00b7` | Format |
| 47733855705 (#214) | `0ec478bafc4fad25fc90eec8cb95210c9e6307ca` | Clippy — `question_mark` in optional V103 fallback-envelope parser |

Run #196 (`8538bf39bd59438ad382854545e89eb1a1e39642`), #199 (`f2ab56fbaa0f30343245e6fbd4e982c8b8ae1ec1`) and #205 (`16fe419e4a28679b078728082055490db38d4923`) were successful exact-head checkpoints but subsequent candidate commits changed the tree. Runs #208 and #209 were cancelled/superseded; they are not counted. Earlier success does not validate the current candidate.

Current repair after #214 changes the Option branch to `code.as_i64()?.to_string()`, commit `e8855ffa72efdb90c213abfff7f4bbd18ae04c7c`. Rust Fast CI #215 (run `47733969816`) was in progress at handoff preparation; confirm its exact `head_sha` and final job steps before recording success. Do not infer a pass.

## Next concrete tasks

1. Poll run #215 and inspect exact-head result. Fix all Clippy/build/test/license findings; do not report code validated until every required step passes on the exact latest PR head.
2. Add regression test that caller cancellation of one identity-cache owner does not invalidate a shared in-flight refresh for other waiters, or document a deliberately different cancellation contract with evidence. Invalidation/close must remain able to cancel publication.
3. Implement M4D V103 adapter as its own module, using Go Core source only as behavioral baseline and existing Rust signing/transport contracts. Add golden request construction checks for every enabled route (VideoTab, SingleV5, DynamicV5, MultiV5, NoSceneMultiV5, Legacy) and origin fallback.
4. Run full M4E FakeTransport/fixture parity, update parity acceptance only with actual evidence, then hand off the exact green candidate to AUDITOR. Developer must not self-audit.

## Guardrails

- Current role is DEVELOPER; do not self-audit or submit an approval review.
- Do not merge PR #4 or publish a Release.
- Keep MIT only. Preserve every KEEP, especially PM-CATALOG-017 and the global AUD-M0-002 rights gate.
- No live credentials, real identity material or production DRM blobs in fixtures/logs.
- No lvguo-core reads outside M0 clean-room. No source copy from Go Core.
- Main remains `cb43301f2655d391210a92c4b8a24c63e6bcb60f`; candidate PR branch is not main.


## Rotator checkpoint — 2026-12-06 17:56 America/Los_Angeles

- Role at checkpoint: DEVELOPER (verified from rotator-state).
- Main base SHA: `4c7a3b787b47dff8e3e92d0e7d6f8e7a69b70bd4`.
- Work branch head SHA: `d89ea680e65ffec85d6e9040dba9a69a40840b37`.
- PR #4 head SHA: `d89ea680e65ffec85d6e9040dba9a69a40840b37` expected; re-check before any merge.
- Latest CI run matching this exact head: #47736559635 (completed/failure).
- M4 production work present on branch: bounded PlaybackResolver, process-local identity cache/singleflight, V103 request protocol and response parser, Core V103Signer + bounded HttpClient/RoundTripper bridge, and resolver/transport fixture tests. No legacy signing algorithm is fabricated; Legacy remains disabled unless an explicit V103LegacySigner is injected.
- Acceptance: not yet independently audited or reviewer-approved. Do not merge or claim M4 complete until roadmap acceptance and independent role transition are satisfied.
- Failure accounting checkpoint: counted CI failure 47736559635 once; root=85, same-root streak=1. Latest CI diagnostics (when failed):

```
2026-12-07T02:35:25.5543797Z error: unused imports: `V103DeviceMetadata` and `V103PlaybackProfile`
2026-12-07T02:35:25.5584188Z error: unused import: `Signature`
2026-12-07T02:35:25.5587911Z error: unused import: `Mutex`
2026-12-07T02:35:25.8331479Z error: struct update has no effect, all the fields in the struct have already been specified
2026-12-07T02:35:25.8718830Z error: could not compile `core-playback` (lib) due to 4 previous errors
2026-12-07T02:35:25.9569886Z error[E0599]: no method named `build_playback_request` found for struct `v103::V103PlaybackProtocol<'a>` in the current scope
2026-12-07T02:35:25.9694621Z error[E0599]: no method named `build_playback_request` found for struct `v103::V103PlaybackProtocol<'a>` in the current scope
2026-12-07T02:35:25.9746232Z error[E0599]: no method named `build_playback_request` found for struct `v103::V103PlaybackProtocol<'a>` in the current scope
2026-12-07T02:35:25.9782486Z error[E0599]: no method named `build_playback_request` found for struct `v103::V103PlaybackProtocol<'a>` in the current scope
2026-12-07T02:35:26.2043211Z error: could not compile `core-playback` (lib test) due to 7 previous errors
2026-12-07T02:35:26.2099140Z ##[error]Process completed with exit code 101.
```

- Next action: continue DEVELOPER work only while rotator-state keeps this role; inspect the exact latest CI head and close any compile/clippy/test failures, then update evidence and hand off to the role prescribed by rotator-state. Preserve MIT-only licensing and all KEEP items.


## Developer checkpoint — 2026-12-06

- Role: DEVELOPER (re-read from rotator-state before this checkpoint).
- Main SHA: `4c7a3b787b47dff8e3e92d0e7d6f8e7a69b70bd4`; M4 branch SHA after the latest V103 transport test change: `37197eb33e1543c9103f3d993cc66da0b477664b`.
- PR #4 head: `37197eb33e1543c9103f3d993cc66da0b477664b`.
- Latest run for exact branch SHA: #47737108791 in_progress/pending.
- Added two transport regression tests: pre-cancelled operation short-circuits before signer/HTTP; oversized response is rejected at Core HttpClient boundary and the requested bound is forwarded.
- Existing V103 transport adapter covers V5 signing, body Some(empty) versus outbound None, gzip POST exact signing/transmission bytes, signature target restriction, duplicate/unsafe signature header rejection, redirect denial, concurrency bound, request deadline and response bound. Legacy remains explicitly injected only.
- M4 remains unaccepted pending exact-head CI green, independent audit, and reviewer acceptance. Do not merge on the basis of this developer checkpoint.
- Failure accounting: `root_attempt_count=85`, `same_root_failure_streak=1`; last run checkpoint `47737108791`.
