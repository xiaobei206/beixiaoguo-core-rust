# M4 Developer → Auditor Handoff

Repository: `xiaobei206/beixiaoguo-core-rust`
Milestone: M4 — Playback / DRM
Work item: `M4-PLAYBACK-DRM-001`
Date: 2026-12-06

## Exact references

- Main HEAD: `fb664cc0aa7151a9e4f2dd15b89a9089330d4ddd`
- Active branch: `rotator/m4-playback-drm-20261206`
- PR #4: open, draft, base `main`
- Implementation code SHA: `8cb90f0d46cdb04a6ee89ccd5068561b28dab4c4`
- PR head / append-only acceptance-ledger patch SHA: `56151669782659dee65cd8139e595d8c7b64561c`
- Compare `8cb90f0d46cdb04a6ee89ccd5068561b28dab4c4..56151669782659dee65cd8139e595d8c7b64561c`: exactly one docs-only commit touching `docs/PARITY_ACCEPTANCE.md`; no code changed after the tested code SHA.

Do not create a replacement M4 branch or PR. Keep PR #4 draft until independent audit and Reviewer acceptance.

## Exact-SHA CI evidence

Rust Fast CI [#47747905180](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47747905180) completed **success** with `head_sha == 8cb90f0d46cdb04a6ee89ccd5068561b28dab4c4`. Job `146393841104` completed success. Verified required steps:

- Release panic/unsafe policy: success
- Format: success
- Clippy: success
- Build: success
- Test: success
- Dependency license/advisory checks: success

Test logs show **184 passed / 0 failed**:
- core-model: 17
- core-playback: 66
- core-protocol: 74
- series-batch: 10
- series-detail: 4
- parity-cli unit: 4
- CLI integration: 9

The `parity-cli verify-m4` verifier is covered by its unit test `verifies_checked_in_m4_dynamic_dash_and_drm_fixtures` and two CLI integration paths. CI is synthetic/offline; it does not prove real upstream or physical-device acceptance.

## Batched implementation delivered

The final code candidate accumulates the following changes on the existing M4 work item:

1. Native OS CSPRNG via `getrandom`, exposed through opt-in `PassportMiniReelIdentityProvider::system()`; native-only cfg avoids a generic wasm32 getrandom dependency. No weak fallback.
2. Zeroizing wrappers/drop cleanup for DRM derived/material buffers and Passport transient entropy, key, plaintext, registration and ephemeral identifier data.
3. Strict Base64 boundary vectors and per-stream protected/unprotected KeyMaterial isolation.
4. Passport phone-profile wire assertions and best-effort activation-timeout behavior.
5. Race regression: a non-cooperative stale identity provider completing after invalidation cannot replace the newer generation.
6. Dynamic/DASH resolver → transport → response parser → selected protected stream E2E.
7. Synthetic six-route × five-terminal-status matrix for 401/403/429/500/503, checking route attribution, request counts and no route downgrade.
8. Cargo manifest/lock updates for `getrandom 0.2.17` and `zeroize 1.9.2`; existing MIT license allowlist unchanged.

Synthetic route tests use the explicit fake legacy signer only to exercise Legacy terminal semantics. Production Legacy remains gated behind its existing signer interface and is not enabled by test code.

## KEEP reconciliation target for independent audit

Read current `main` versions of `PARITY_MATRIX.md`, `PARITY_ACCEPTANCE.md`, `docs/GO_API_INVENTORY.md`, and pinned Go Core source/test checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`. Independently compare the complete M4 PR diff, not just this summary.

- **PM-PLAYBACK-023:** validate each resolver route, attempt ceiling, empty/malformed/unavailable/terminal response, fallback transition, request-budget behavior, diagnostics and Go-compatible JSON null/omitempty. New route matrix covers terminal HTTP classes; it does not replace audit of every parse/empty/fallback branch.
- **PM-PLAYBACK-024 / PM-PLAYBACK-030:** validate selected-stream-only key association, protected/clear invariants, accessors, malformed/oversized envelopes, derived key semantics, redaction across all public outputs/diagnostics and zeroizing lifetime assumptions.
- **PM-IDENTITY-025:** validate singleflight, shared owner/waiter cancellation, close, invalidate, generations, stale completion and concrete Passport registration/activation/parser behavior. Native system entropy construction exists; this candidate does not prove Android/iOS app-host integration or automatic default-phone attachment.
- **Passport activation deadline:** test proves best-effort behavior when exchange reports timeout. Independently decide whether the pinned Go four-second activation-specific deadline is required for M4 parity; a synthetic timeout response is not proof that provider enforces this deadline.
- **PM-FIXTURE-029:** only M4 synthetic fixture subset is inventoried. The global row intentionally remains `PENDING_FIXTURE_AUDIT`.
- **AUD-M0-002:** source-rights/provenance gate remains open and mandatory before public Release.

The acceptance ledger row was appended in docs patch `56151669782659dee65cd8139e595d8c7b64561c`. Audit and reviewer columns remain PENDING; do not change them without independent report/disposition commits.

## CI recovery trail

Ordinary failures were repaired without weakening tests or license policy:

- #47747032217 on `4aca7104d066391a3f97cbcff2a97e25925a06a2`: Format plus malformed Cargo.lock checksum; exact rustfmt fixes and checksum repair.
- #47747364872 on `bfd746ecec6ea9411bd2e753bdc63277f201cd7d`: cfg export ordering; corrected from exact rustfmt output.
- #47747491538 on `d08fc53874eeaa2f423285c4a5fa62f8f9c954ac`: test constant scope and Clippy type-complexity; fixed via qualified constant and named type alias.
- #47747638618 on `49f44f2938c846c2ae0c6c36efca3196175877d5`: grouped import formatting; strategy switched to `super::MAX_KEY_ENCODED`.
- #47747747384 on `5e882db09b58e49f68072423b67f3bffc6bd9775`: clear-stream test clone retained DRM material; synthetic test now explicitly clears it.
- #47747905180 on `8cb90f0d46cdb04a6ee89ccd5068561b28dab4c4`: all required checks passed.

State counters at handoff: root attempts 110; strategy switches 8; same-root failure streak 0; infra failures 1. Preserve cumulative counters.

## Branch hygiene discrepancy

The live repo has more than two resident branches plus the single active M4 branch. Extra refs include merged M2/M3 branches, open draft PR #1 on `rotator/m2-transport-hardening-20261206` (four unique commits ahead of its merge base and 23 behind main), `rotator/m2-go-parity-fixes-20261206`, and stale `rotator-m2-payload-staging` (fully behind main). Do not discard PR #1's unique commits or delete refs without independently determining whether they contain unreconciled KEEP. The available GitHub connector has no delete-ref/delete-branch operation. Record and resolve this policy discrepancy explicitly; keep M4 branch unchanged.

## Auditor tasks and exit

1. Independently read live main, rotator-state, PR #4, full base-to-PR diff, code SHA, docs-only patch, exact run/job/log, M4 matrix/acceptance rows, relevant Go baseline contracts and fixtures.
2. Create an independent append-only audit report on rotator-state with finding IDs/severity/disposition. Verify no KEEP removal, no forbidden source/test/credential copied, dependency license policy preserved, and code/CI/fixture evidence match exact SHA.
3. Return to Developer for any unresolved M4-scoped P0/P1 or required P2. Do not self-resolve findings. If audit passes, hand exact reviewed candidate to independent REVIEWER.
4. Reviewer independently verifies audit, acceptance criteria, exact SHA CI and full diff. Do not merge before explicit Reviewer approval.
5. Only after audit + Reviewer acceptance may PR #4 be merged and post-merge main SHA/CI verified. Then create M5 work item. Do not begin M5 now.

This is a handoff for independent audit only. M4 is not accepted or merged.
