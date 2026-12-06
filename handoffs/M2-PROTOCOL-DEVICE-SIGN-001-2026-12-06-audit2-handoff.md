# M2 exact-head repair handoff — 2026-12-06

## Live refs and disposition
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Live `main` HEAD/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`
- Candidate branch: `rotator/m2-go-compat-transport-20261206`
- Candidate code SHA: `3879864e5519ea9315f597d394e347f2d4318d88`
- PR #2: open/draft, current head SHA verified as the candidate above, base remains `main`. It must not be merged yet.
- Remote state was updated first; the current role is now `AUDITOR`, mode `AUDIT`, milestone M2. This is a role handoff only; Developer has not self-audited.

## Exact-head CI evidence
- Rust Fast CI run: [47684908062](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47684908062)
- Event: `pull_request`; status/conclusion: `completed/success`.
- Run head SHA exactly equals `3879864e5519ea9315f597d394e347f2d4318d88`.
- Required job `146194139137`: completed/success.
- Steps: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory all success; cargo-deny advisories/bans/licenses/sources all OK.
- Test counts: core-model 17 passed; core-protocol 25 passed; parity-cli unit 1 passed; CLI integration 5 passed.
- New protocol regressions cover Go QueryUnescape-style decoded query keys/values, malformed percent escape and missing-equals rejection, duplicate decoded timestamp keys, checked-in fixture route-family expectations, valid IPv6 literals and malformed bracketed authorities. The checked-in M2 fixture verifier is exercised by tests; default and explicit M1/M2 fixture-directory CLI integration tests passed.
- Limitations remain: this is synthetic/fake-transport automated validation, not live-upstream or physical-device verification.

## Current candidate diff and repair summary
Current candidate diff versus M2 base changes only:
- `crates/core-protocol/src/signing.rs`
- `crates/core-protocol/src/transport.rs`
- `crates/core-protocol/src/verify.rs`
- `fixtures/m2/signing_vectors.json`

Fixes intended for the prior audit findings:
1. `AUD-M2-001`: route selection decodes query names and values with plus/percent semantics matching the pinned Go baseline. Invalid encoding is rejected; no endpoint allowlist was broadened.
2. `AUD-M2-002`: Legacy/SignV3 timestamp validation parses every component and rejects malformed components, invalid percent escapes, decoded duplicate `ts`/`_rticket`, and non-terminal timestamp pairs.
3. `AUD-M2-003`: bracketed hosts require parseable IPv6 literals; valid IPv6 and malformed host/port vectors were added.

The previous audit report `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-audit.md` (commit `99f78536a863694a3f549fb979d3ac17d2b3ed9e`) is scoped to the older candidate SHA `26f3526cd7f9287f59b61e2e17c8a784c485e307`; it cannot serve as approval of this repair.

## Counter ledger
- `root_attempt_count=16`
- `strategy_switch_count=1`
- `infra_failure_count=1`
- `same_root_failure_streak=0` after the exact-head CI success ends the last failure streak.
- The formatting failure at run `47684808453` for SHA `7688b3ec8860a10ace7a3634bc88ebb70f3a27ed` is preserved in state history; no cumulative counter was reset or decremented.

## AUDITOR task
Independently inspect candidate SHA `3879864e5519ea9315f597d394e347f2d4318d88` from live GitHub:
- Verify live main/base, candidate branch/PR head, exact diff and path allowlist.
- Re-check Go Core compatibility baseline `b4e4685d1f41246b2d418c68322853c4b88a3541`, particularly `v103_signer.go` blob `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`; do not read lvguo-core.
- Audit the new query parser, malformed/duplicate timestamp handling, short-rank and shared-POST signing-family routing, IPv6 literal and port handling, synthetic fixtures, privacy/source rights, and all M2 KEEP contracts.
- Independently verify Rust Fast CI run `47684908062` binds to the exact candidate SHA with required job success.
- Write findings/report only on `rotator-state`. Do not edit production code or tests. If audit passes, hand to a separate REVIEWER; if not, return targeted findings to DEVELOPER. Do not merge, do not mark M2 accepted, and do not close the global release gate `AUD-M0-002`.

## Global release gate
`AUD-M0-002` remains open and mandatory before any public Release. This handoff authorizes neither M2 merge nor Release.
