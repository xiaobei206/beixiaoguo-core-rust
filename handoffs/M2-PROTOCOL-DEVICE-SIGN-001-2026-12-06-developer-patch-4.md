# M2 Protocol / Device / Signing — DEVELOPER PATCH handoff to AUDITOR

Date: 2026-12-06

## Authoritative refs

- Live `main` HEAD: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate code/patch SHA: `8e3cd3b9474d7be26b474285934c87d8bff256cb`.
- PR #2: https://github.com/xiaobei206/beixiaoguo-core-rust/pull/2 — still open, draft, unmerged; base SHA is the current main SHA above.
- Pinned Go Core compatibility checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541` in `xiaobei206/beixiaoguo-core`.
- M2 allowed paths are respected. Candidate-vs-main diff lists only `crates/core-protocol/src/device.rs`, `crates/core-protocol/src/signing.rs`, `crates/core-protocol/src/transport.rs`, `crates/core-protocol/src/verify.rs`, and `fixtures/m2/signing_vectors.json`. All are within `allowed_paths`; no KEEP row was removed or downgraded.

## Fixes submitted for AUD-M2-004 through AUD-M2-008

1. HTTPS-only signing: the V103 signer rejects anything that does not parse as exact lowercase absolute HTTPS before calling the injected signing backend. The shared HTTP transport also rejects signed HTTP requests before any round-trip.
2. Strict, consistent URL parsing: route classification, timestamp query validation, and signer target comparison share the transport URL parser. Query text containing slash characters is kept in the query instead of being confused with the route path.
3. Canonical method handling: route classification accepts only exact `GET` and `POST`, matching the pinned Go route switch; lowercase/mixed-case methods are rejected.
4. ShortRank uniqueness: decoded `cell_id=7470092475068071998` must match exactly once before the route is selected as PlaybackV5.
5. Resource ceilings: `HttpClient::new` caps configurable request body size at 8 MiB and redirects at 10. Regression coverage checks accepted/rejected settings and request body size at exactly 8 MiB and 8 MiB + 1.

Added unit tests and four synthetic fixture cases cover these boundaries. No real credentials, tokens, signatures, identifiers, or key material were added. This handoff reports the developer's implementation, not a claim of independent audit approval. Keep AUD-M2-004 through AUD-M2-008 pending until a separate AUDITOR confirms the final SHA.

## Exact-head CI evidence

- Workflow: Rust Fast CI.
- Run: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47686694065
- Run ID: `47686694065`; event `pull_request`; exact `head_sha`: `8e3cd3b9474d7be26b474285934c87d8bff256cb`.
- Result: completed / success; required job `146199714723` completed / success.
- Verified workflow steps: release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks all succeeded. cargo-deny reported advisories, bans, licenses, and sources as OK.
- Test totals from the exact run log: core-model 17 passed; core-protocol 31 passed; parity-cli unit 1 passed; CLI integration 5 passed. Integration tests ran both default and explicit-fixture `verify-m1` and `verify-m2`; checked-in M2 fixtures passed. The new HTTPS, query slash, canonical method, duplicate ShortRank, and body/redirect ceiling tests are present in the 31 passing core-protocol tests.
- Validation limitations: CI uses synthetic fixtures and fake transport. No live-upstream or physical-device claim is made. The working environment did not provide a local Cargo binary; the required commands were executed by the verified GitHub Actions runner.

## Append-only failed-attempt record

These are engineering failures, not infrastructure failures. Preserve all historical counters and evidence:
- Run `47686496793`, candidate `2327b32bb249e19fa5be31bbfb9cf6dee01fdfaa`: Format failed on rustfmt-only diffs; corrected in the next commit.
- Run `47686581134`, candidate `c88a48c531d12c80c2c8bdd067275c045fec0856`: Format passed; Clippy found one `needless_borrow` at `signing.rs` route classification; corrected in the next commit.
- Run `47686694065`, candidate `8e3cd3b9474d7be26b474285934c87d8bff256cb`: exact-head CI fully passed.
- Active work-item counters to record: `root_attempt_count=19`, `strategy_switch_count=1`, `infra_failure_count=1`, `same_root_failure_streak=0`, `last_deep_replan_at_root_attempt_count=0`. Nothing is reset; two failed engineering attempts are added to the prior root count 17. Current failure streak returns to zero after the successful exact-head run.

## Gates and next role

- M2 acceptance is still PENDING until independent AUDITOR and REVIEWER approval.
- Prior report `audits/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-reaudit.md` at commit `2a049cac7d214be1eefccf328181e33ec291c358` audits SHA `3879864e5519ea9315f597d394e347f2d4318d88` only and must not be treated as approval for this candidate.
- Global `AUD-M0-002` remains a mandatory pre-Release source-rights gate. No merge, M2 acceptance, tag, or Release is authorized by this handoff.
- Next role: **AUDITOR / AUDIT**. Independently inspect the live diff and source at `8e3cd3b9474d7be26b474285934c87d8bff256cb`, verify each repair against pinned Go Core semantics, check all KEEP rows and MIT-only/license/source constraints, and re-verify the exact-head run/job/log. Do not modify production code or tests and do not read `lvguo-core`. If findings remain, hand the same work item back to DEVELOPER/PATCH; otherwise write a fresh audit report to `rotator-state` and hand off to REVIEWER.
