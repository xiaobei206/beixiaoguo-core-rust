# M4 Developer Handoff — c041719

## Immutable candidate and CI evidence

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Milestone/work item: M4 / `M4-PLAYBACK-DRM-001`
- Existing PR: #4 (still open and draft; do not create a replacement PR)
- Existing activity branch: `rotator/m4-playback-drm-20261206`
- Current main SHA at handoff: `fb664cc0aa7151a9e4f2dd15b89a9089330d4ddd`
- Final consolidated code SHA: `c041719980f7e7bd02c4c2e1fdb8a0a8ae1a2c34`
- Current PR #4 head after the append-only acceptance-ledger sync: docs-only patch SHA `392b1b469c6f88d832d84d6718d9233601efb782`.
- The exact CI above is for code SHA `c041719980f7e7bd02c4c2e1fdb8a0a8ae1a2c34`; Actions returned no separate run for the docs-only patch. Do not claim CI on the docs-only PR head.
- The M4 developer-candidate row is appended in `docs/PARITY_ACCEPTANCE.md`; audit and reviewer columns deliberately remain PENDING. The docs-only patch itself also has exact PR-head CI success.
- Final candidate commit parent: `56151669782659dee65cd8139e595d8c7b64561c`
- Exact-head Rust Fast CI: [run 47749997271](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47749997271)
- Exact-head CI job: `146400393812`; completed/success, and its `head_sha` equals `c041719980f7e7bd02c4c2e1fdb8a0a8ae1a2c34`.
- Exact final PR-head Rust Fast CI after the append-only ledger patch: [run 47750339734](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47750339734), job `146401477830`; completed/success with exact `head_sha` `392b1b469c6f88d832d84d6718d9233601efb782`.
- Successful required steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory. Post-checkout cleanup also succeeded.
- Test totals from the exact run: core-model 17; core-playback 68; core-protocol 74; series-batch 10; series-detail 4; parity-cli unit 4; CLI integration 9 — **186 passed, 0 failed**.
- The M4 verifier is exercised by `parity_cli::tests::verifies_checked_in_m4_dynamic_dash_and_drm_fixtures`; this is synthetic/offline fixture verification, not live playback.

## Consolidated M4 code delivery

The implementation changes from this developer batch were consolidated into one commit on the existing M4 branch.

1. Passport activation now has a request-scoped 4,000 ms deadline, matching the pinned Go Core activation timeout. The V103 transport applies the request override but caps it at the transport's configured maximum. A zero timeout is rejected before signing/network I/O. The full resolver → Passport registration → activation HTTP 503 (best effort) → VideoTab 110001 → new registration → activation → same VideoTab Dynamic/DASH → protected-stream selection/Spade-key derivation E2E asserts 15,000 ms for registration and 4,000 ms for both activation calls.
2. Playback identity refresh now uses a parent-linked, independently cancelable child cancellation token. Owner operation cancellation propagates to its shared refresh flight; cache invalidation/close can cancel the child without canceling the caller's entire operation. Descendant propagation is covered. Waiter cancellation remains local to that waiter. A non-cooperative late provider result cannot publish after owner cancellation; invalidation and close retain their distinct error outcomes.
3. Existing M4 behavior retained: route priority/attempt ceilings, positive-unavailability-only fallback, terminal auth/rate/server statuses, request budget, fallback validation, Dynamic/DASH parsing, DTO null/omitempty contracts, per-stream key association, clear/protected selection, synthetic Spade derivation, and secret redaction.

## Source-to-test map for independent review

Pinned Go Core source checkpoint: `xiaobei206/beixiaoguo-core` at `b4e4685d1f41246b2d418c68322853c4b88a3541`. The reviewer must independently inspect the pinned Go source, current M4 PR diff, `docs/GO_API_INVENTORY.md`, `docs/PARITY_MATRIX.md`, `docs/PARITY_ACCEPTANCE.md`, and all relevant tests. Do not inspect or copy GPL/third-party implementation.

- **PM-PLAYBACK-023**: route order and attempt bounds in `core-playback/src/lib.rs` and `v103.rs`; resolver fallback, unavailability, request budget, auth/rate/server and identity-recovery coverage in `resolver.rs`; route × terminal-status coverage in `v103.rs`; bounded signing/HTTP and Dynamic/DASH E2E in `v103_transport.rs`; candidate/stream DTO fixture assertions in `parity-cli/src/main.rs`.
- **PM-PLAYBACK-024 / PM-PLAYBACK-030**: per-stream opaque key material, clear/protected isolation, two protected streams with distinct keys, invalid/oversized envelopes, explicit sensitive accessors, selected-stream-only derivation, synthetic Spade vector and Debug/JSON redaction in `core-playback/src/lib.rs`; end-to-end Dynamic/DASH selection and derivation are also asserted in `v103_transport.rs`.
- **PM-IDENTITY-025**: TTL/generation/single-flight/owner and waiter cancellation/invalidate/close/late-publication coverage in `identity.rs`; concrete Passport registration/activation parsing and best-effort behavior in `passport_identity.rs`; two-cycle provider/transport/resolver/route/key E2E in `v103_transport.rs`.

These are developer mapping notes, not an audit conclusion. The AUDITOR must verify every source mapping and KEEP independently against the exact current PR base diff, and may return findings to DEVELOPER.

## Open gates / non-claims (must remain explicit)

- The Passport provider remains opt-in. The native OS CSPRNG-backed entropy implementation exists, but Android/iOS app-host wiring and default-phone attachment are not proven in this core-only workspace.
- A production Legacy signer is not supplied. Legacy remains unavailable unless an explicit signer is injected; the test-only FakeLegacySigner is not a production implementation.
- No live upstream service, real Passport account, production credential, physical device, or physical playback was exercised.
- Global PM-FIXTURE-029 remains `PENDING_FIXTURE_AUDIT`.
- AUD-M0-002 remains a mandatory pre-Release source-rights gate. MIT licensing of this Rust repository does not relicense the pinned Go source.
- Existing obsolete M2/M3/staging branch refs and the old open draft PR #1 remain. The GitHub connector exposed no safe delete-ref operation; do not claim branch hygiene is compliant or discard unverified refs.

## Required next role

**Next role: independent AUDITOR / AUDIT.** Audit the exact `c041719980f7e7bd02c4c2e1fdb8a0a8ae1a2c34` candidate, current `fb664cc0aa7151a9e4f2dd15b89a9089330d4ddd` base and PR #4 complete diff. Verify the exact CI run/job above, source-to-test mapping, route/response/error matrix, identity cancellation/deadline semantics, JSON compatibility, DRM isolation/redaction, fixture provenance, and MIT-only/source-rights boundaries. Record an append-only report on `rotator-state`. If any required finding is open, return to DEVELOPER on the same PR #4 branch. If audit passes, hand to a separate REVIEWER. Do not self-review, update the acceptance row to PASS, mark M4 accepted, make the PR ready, merge, or start M5 until both independent roles have recorded their decisions.
