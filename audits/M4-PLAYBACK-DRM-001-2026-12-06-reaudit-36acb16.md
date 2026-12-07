# M4 Independent Re-audit — code SHA 36acb166

Audit date: 2026-12-06 local / 2026-12-07 UTC  
Work item: `M4-PLAYBACK-DRM-001`  
Repository: `xiaobei206/beixiaoguo-core-rust`  
Decision: **AUDIT_PASS_WITH_P2_FOLLOW_UPS** for the M4 code candidate.  
M4-scoped findings: P0=0, P1=0, P2=0. One pre-existing repository-governance P2 is recorded separately below. This is not Reviewer approval, not merge authorization, and not a claim that global M1–M8 or Release gates are closed.

## Exact revisions and CI evidence

- Live `main`: `fb664cc0aa7151a9e4f2dd15b89a9089330d4ddd`.
- Code-bearing candidate: `36acb166f3c40148f941440d512a6366c7cdbd56`.
- Current PR #4 head: `3f3c41b9422679f897fb4e181ab6d907602f35e8`.
- Existing development branch: `rotator/m4-playback-drm-20261206`; PR #4 is still open and draft, base `main`, and the API currently reports mergeable.
- `rotator-state` head at start of this audit: `62f69fd8b69fa95b7355d4ca61e2e645966f8268`.
- Pinned Go behavior reference: `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`. It was used as a behavioral reference, not a source-copy authorization.

The candidate CI is tied to the exact code SHA: [Rust Fast CI #47753015330](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47753015330), job `146409991525`, `head_sha=36acb166f3c40148f941440d512a6366c7cdbd56`, completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory steps all succeeded. Recorded suite totals: 187 passed, 0 failed.

The current PR HEAD was separately re-queried rather than inferred from the code run: [Rust Fast CI #47753147625](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47753147625), job `146410400520`, `head_sha=3f3c41b9422679f897fb4e181ab6d907602f35e8`, completed/success with the same required steps green and 187 passed, 0 failed. The two SHA scopes are not conflated.

The live PR file list is 21 paths, scoped to the M4 playback crate/dependency lock, M4 parity CLI/verifier/tests, append-only acceptance ledger and synthetic M4 fixtures/provenance. The post-`c041719` remediation comparison to code SHA `36acb16` covers five changed paths: `identity.rs`, `resolver.rs`, `v103_transport.rs`, `docs/PARITY_ACCEPTANCE.md`, and new `fixtures/m4/PROVENANCE.md`.

## Independent KEEP review

### PM-PLAYBACK-023 — route, response, errors, budget and DTO JSON

The pinned inventory explicitly maps the public playback route/request/candidate/stream/selection/diagnostic/extension-interface signatures and their JSON tags. The Rust matrix retains the six-route ordering contract and field-level JSON requirements: optional fields use the specified `omitempty` behavior; `protected` remains present; candidate `KeyMaterial` and `FallbackAPI` are excluded; the runtime stream's wrapped key remains private with no JSON property. The current source has route-order/attempt-ceiling coverage, positive-unavailability-only route advance, a 404-without-adapter-evidence terminal test, terminal authentication/rate-limit/server tests and a V103 terminal-status matrix. A generic 404/405 is not by itself accepted as route-unavailable evidence.

The M4 verifier reads checked-in candidate and stream null fixtures, compares serialized values with the expected JSON, exercises the Dynamic/DASH response through parsing and selection, and compares the derived synthetic key/version against its expected fixture. Current CI includes both the verifier unit test and default/explicit `verify-m4` CLI integration cases.

### AUD-M4-001 — VideoTab retry policy after identity refresh: FIXED

The resolver now re-evaluates the configured maximum after a refreshed identity is committed. VideoTab retains the configured bounded two-origin failover; other identity-profile routes remain capped at one recovery attempt. The concrete Passport-to-resolver E2E scripts activation HTTP 503, VideoTab `110001`, a second synthetic registration/activation, origin B HTTP 404, then origin A HTTP 200. It asserts selected VideoTab route, exact seven-request/shared-budget accounting, diagnostic classification of the first origin as `RouteUnavailable`, success on attempt two, and reuse of one refreshed identity across both origin attempts. This does not relax terminal-status semantics.

### AUD-M4-002 — append-only M3 acceptance evidence: FIXED

The M3 final Reviewer result and its accepted code SHA, final PR head, audit/reviewer report references, two exact CI runs, test totals and merged-main SHA are present in the acceptance ledger. The Markdown table header was repaired without rewriting historical evidence rows. PM-CATALOG-017 remains assigned to M6; no M3/M6 KEEP was downgraded.

### AUD-M4-003 — owner-cancellation/publication boundary: FIXED

The cache documents the state-locked cancellation decision as its publication linearization point. The deterministic test hook pauses after provider return and before that decision; cancellation at the barrier produces `Canceled` and the cache remains empty. Neighboring tests cover parent-to-child cancellation propagation, owner cancellation, waiter-only cancellation without canceling the owner's refresh, invalidation, close, a late non-cooperative provider, generation reuse, TTL and redacted Debug output. No shared catalog/device profile is mutated by playback identity rotation.

### AUD-M4-004 — M4 synthetic-fixture provenance: FIXED

`fixtures/m4/PROVENANCE.md` lists all seven fixture files, generation boundaries, pinned Go compatibility-reference locations and verification commands, and explicitly keeps the global fixture audit open. I independently recomputed SHA-256 over the exact UTF-8 text fetched from the current branch for all seven files; all seven values match the provenance table. The fixtures and media URLs are synthetic/`.invalid` and make no live-service claim. No real credential or production DRM key was found in the inspected M4 fixture set.

### PM-PLAYBACK-024 / PM-PLAYBACK-030 — protected-key association, lifetime and redaction

The playback tests cover derived key output from the synthetic Dynamic/DASH fixture, clear-versus-protected association, two protected streams retaining different key material, no material crossing stream selections, DTO serialization exclusions, explicit secret-bearing accessors and redacted formatters. `verify-m4` checks the synthetic Spade Hex/Version expectation and asserts the sentinel envelope/key do not appear in serialized or Debug playback output. The successful test result is evidence for offline synthetic behavior only.

### Other standing constraints retained

- PM-IDENTITY-025 remains KEEP; invalidation/close and stale-result rejection are covered.
- PM-FIXTURE-029 remains `PENDING_FIXTURE_AUDIT` globally; M4 provenance does not close the audit of every Go test/fixture.
- PM-CATALOG-017 remains an M6 KEEP.
- AUD-M0-002 source-rights/relicense review remains mandatory before public Release.
- The production Legacy signer is not present/verified; the Legacy route stays gated when no explicit pre-signing backend is provided.
- Android/iOS app-host OS-CSPRNG wiring is not proven by this platform-neutral crate CI.
- No live-upstream, account, physical-device or physical-playback assertion is made.

## Repository-governance follow-up (P2; outside M4 code diff)

The strict two-permanent-plus-one-active-branch layout is not yet clean. The live branch listing contains `main`, `rotator-state`, the M4 branch, and stale M2/M3/staging refs. Draft PR #1 for `rotator/m2-transport-hardening-20261206` remains open even though M2 PR #2 merged; a live compare against current `main` shows four unique commits and changes in `crates/core-protocol/src/device.rs` and `transport.rs`. It is therefore not safe to delete that branch or close/discard its PR merely by age/name. The available GitHub connector exposes no safe delete-ref operation. I left these refs and PR #1 untouched.

**Owner:** repository maintainer / Reviewer.  
**Target:** before opening an M5 development branch (and re-check before M8 release review).  
**Required method:** review PR #1's four unique commits for any work that must be preserved, then use an authorized GitHub ref-management path to close/retain the PR deliberately and remove only refs proven to have no unique work; re-query the live branch and open-PR lists afterwards. The Reviewer must explicitly decide whether this known governance issue blocks merging PR #4; it must not be silently treated as resolved.

## Execution limits

The execution container has no `cargo` or `rustc`, so I did not claim a local Rust preflight. The exact SHA-matched GitHub Actions runs above are the machine-test evidence. This report is only the audit decision; a separate independent Reviewer must still inspect this report, the live PR/state, the current SHA-bound CI and the acceptance ledger. No merge or M5 start is authorized by this audit.
