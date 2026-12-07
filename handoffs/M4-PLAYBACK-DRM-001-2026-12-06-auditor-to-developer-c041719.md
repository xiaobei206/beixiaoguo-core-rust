# M4-PLAYBACK-DRM-001 — AUDITOR → DEVELOPER handoff

- Result: **AUDIT_RETURN_TO_DEVELOPER**.
- Next role/mode: **DEVELOPER / PATCH**.
- Milestone/work item/failure group: **M4 / M4-PLAYBACK-DRM-001 / M4-PLAYBACK-DRM-001**.
- Continue only the existing branch `rotator/m4-playback-drm-20261206` and PR **#4**. Do not create a replacement branch/PR/work item.
- Audited code SHA: `c041719980f7e7bd02c4c2e1fdb8a0a8ae1a2c34`.
- Current PR head: `392b1b469c6f88d832d84d6718d9233601efb782`.
- Main/base SHA: `fb664cc0aa7151a9e4f2dd15b89a9089330d4ddd`.
- Audit report: `audits/M4-PLAYBACK-DRM-001-2026-12-06-audit-c041719.md`; report commit `10b1749e59aa4fa99d9b2db2f72d92b24ac1b2fa`.

## Mandatory batched remediation

Deliver all findings in one consolidated work batch, one atomic code-bearing commit, and one exact-SHA CI verification. Do not make remote slice commits or docs-only acceptance commits.

1. **AUD-M4-001 (P1) — preserve VideoTab origin failover after identity rotation.** In `crates/core-playback/src/resolver.rs`, do not unconditionally truncate the refreshed route to `attempts.min(1)`. Preserve the declared bounded attempts for VideoTab while keeping identity-profile caps for other multi-attempt routes. Add a same-path resolver→transport E2E: first identity registration, VideoTab 110001, re-registration, first post-refresh VideoTab origin returns positively classified 404/405, second origin succeeds. Assert host order, aggregate budget/diagnostics and selected route. Preserve terminal error policy.
2. **AUD-M4-002 (P1) — synchronize final M3 acceptance.** Append a new M3 final-acceptance row to `docs/PARITY_ACCEPTANCE.md` in the same consolidated M4 code-bearing commit. Pin:
   - accepted code SHA `bc3e674501736d8474cfd0d78c54b21ec2faf0cf`;
   - final M3 PR head `500f773c4f9b26a5b5a4be5bd538b21582751f3c`;
   - auditor report commit `20755e99fbeba2b5dc58b65bdae12c46a6369ebf`;
   - reviewer report commit `711d1fd6e2b516d28eaf713352d612127d186543`;
   - candidate CI #47729117653 and final PR-head CI #47729257993 (both exact-head completed/success);
   - PR #3 merge commit `cb43301f2655d391210a92c4b8a24c63e6bcb60f).
   Explicitly retain PM-CATALOG-017 / AUD-M3-003 as the M6-owned non-resettable batch-budget KEEP and AUD-M0-002 as mandatory pre-Release rights gate. Preserve existing historical PENDING rows; append only, do not edit history or rewrite KEEP statuses.
3. **AUD-M4-003 (P2) — define cancellation/publication linearization.** Resolve the narrow owner-cancel race in `identity.rs` between the child token cancellation check and cache publication. Add a deterministic race regression around the publication boundary. A cancellation observed before the chosen publication point must not publish a late identity. Preserve independent waiter cancellation, parent→child propagation, and invalidation/close semantics. If the implementation intentionally defines a different linearization contract, document it and provide explicit evidence for independent reviewer adjudication.
4. **AUD-M4-004 (P2) — add M4 fixture provenance.** Add `fixtures/m4/PROVENANCE.md` in the same batch. For all seven current fixture JSON files record SHA-256, synthetic-vs-derived status, pinned Go source file/line used only as a behavior reference, transformation/generation notes, and exact test/verifier command. State explicitly no Go fixture, live response, credential, or real DRM key was copied. This only documents this M4 fixture set; global PM-FIXTURE-029 remains open pending full inventory audit.

## Exact prior evidence to preserve (not a substitute for new CI)

- Code candidate `c041719...`: Rust Fast CI #47749997271, job 146400393812, exact `head_sha`, completed/success; required panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all green; 186 passed / 0 failed.
- Current PR head `392b1b...`: Rust Fast CI #47750339734, job 146401477830, exact `head_sha`, completed/success; same checks green; 186 passed / 0 failed.
- These runs prove only the prior SHAs. The consolidated remediation must have its own completed/success CI on its exact code SHA (and exact PR head if different).

## Scope and non-negotiable gates

- Keep the work inside M4 allowlist: `core-playback`, `parity-cli`, `fixtures/m4/**`, and necessary shared Cargo files / append-only acceptance ledger.
- Continue full PM-PLAYBACK-023, PM-PLAYBACK-024, PM-PLAYBACK-030 and PM-IDENTITY-025 KEEP review. Do not narrow terminal errors, route order, request budget, key isolation, null/omitempty semantics, or legacy signing restrictions.
- Legacy stays disabled unless a verifiable production signer is supplied. A fake test signer is not production proof.
- Native CSPRNG constructor does not prove Android/iOS host wiring. No live upstream, real Passport account or physical playback is claimed.
- PM-CATALOG-017 / AUD-M3-003 stays owned by M6. PM-FIXTURE-029 remains globally pending. AUD-M0-002 remains mandatory before Release. Do not claim legal clearance.
- Keep PR #4 draft. Do not merge, start M5, publish Release, or mark M4 accepted.

## Return criteria

Complete a full M4 diff/KEEP reconciliation and all four remediations in one batch; run one final local/preflight sweep; create one consolidated candidate commit on the existing branch; verify the exact commit and Actions run/job/log; append the new candidate evidence only after exact CI is known; then hand back to a fresh independent AUDITOR. Reviewer follows only after a passing audit.

This handoff is persisted on `rotator-state`; no production code or PR branch was changed by the AUDITOR. Failure counters remain unchanged: root_attempt_count=113, strategy_switch_count=9, infra_failure_count=1, same_root_failure_streak=0, last_deep_replan_at_root_attempt_count=100.
