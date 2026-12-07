# M3-PROTOCOL-API-PARITY-001 — Independent AUDITOR re-audit

- Role: **AUDITOR**. This review is read-only against production code, tests, fixtures, the pull request, and main. Only this report, its handoff, and rotator-state/docs/ROTATOR_STATE.md are updated.
- Milestone / work item / failure group: **M3** / M3-PROTOCOL-API-PARITY-001 / M3-PROTOCOL-API-PARITY-001.
- Live main HEAD: **a8c33445e645b8b7800a0fcfee1990ec6f7598e2**.
- rotator-state HEAD before this audit: **4742f66ac40447a615f3def737feb15ccd30a8db**.
- Candidate code SHA audited: **bc3e674501736d8474cfd0d78c54b21ec2faf0cf**.
- PR #3: rotator/m3-catalog-api-parity-20261206, head **500f773c4f9b26a5b5a4be5bd538b21582751f3c**, base **a8c33445e645b8b7800a0fcfee1990ec6f7598e2**, open / draft / unmerged. Merge remains unauthorized.
- Go compatibility checkpoint: xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541.

## Independent scope and history checks

1. Re-fetched live refs. main is still a8c33445e645b8b7800a0fcfee1990ec6f7598e2; rotator-state was 4742f66ac40447a615f3def737feb15ccd30a8db at audit start.
2. Compared main...bc3e674: 89 commits ahead, 0 behind. Compared main...500f773 (the actual PR head): 90 commits ahead, 0 behind. PR #3 has 83 changed paths. Every path is within the current state allowlist: crates/core-protocol/**, crates/parity-cli/**, fixtures/m3/**, or the append-only docs/PARITY_ACCEPTANCE.md. No disallowed path, crate, workflow, manifest, lockfile, or license change was found.
3. Current M3 allowed crates are core-protocol and parity-cli; required workflow is Rust Fast CI. No lvguo-core source was consulted. The compatibility spot-check used only the pinned Go Core source.
4. The three commits from prior audited candidate e494157210bd8e0a579ad11c6e8aa82c1140bafb to bc3e674501736d8474cfd0d78c54b21ec2faf0cf change only danmaku.rs, verify.rs, the two new malformed-ID fixtures, and the append-only acceptance ledger. The last commit bc3e674... is a rustfmt-only correction to the verifier fixture-read expression.
5. Re-fetched PR #3: open, draft, unmerged; current PR head exactly 500f773c4f9b26a5b5a4be5bd538b21582751f3c. The acceptance ledger's newest M3 row binds the candidate to bc3e674... and run 47729117653, and leaves AUDITOR/REVIEWER decisions pending.

## AUD-M3-005 — VERIFIED FIXED

The pinned Go source confirms the expected wire contract:

- danmaku.go blob 754db1369a845a2f4294e4e55a0e1b4624ef9db1 stores comment_id as json.RawMessage. Its row loop calls v103WireString after the offset/text checks and skips only that row if conversion fails.
- catalog_v103.go blob 4fc4f6ed37cd8287e24fb63150d9858557aa1ded defines v103WireString: missing/empty/null becomes an empty string; strings and numeric JSON values are accepted; booleans, objects and arrays return an error.
- Rust wire_string at crates/core-protocol/src/catalog.rs has matching missing/null, string, number and unsupported-type categories. The prior parser used transpose()?, which propagated an unsupported comment_id type into a page-level error. The candidate now matches the Go row-level handling: Err(_) => continue.
- The new response fixture puts comment_id: {} in an otherwise valid row immediately before a valid numeric-ID row. The expected fixture contains only the valid adjacent row, including its parsed ID, text, offset, timestamp and counters. verify_m3_danmaku reads both fixtures, parses the response, and compares the complete serialized page to the expected JSON.
- Existing string/numeric/missing/null handling and ID length/control-character filtering remain unchanged. The candidate does not suppress malformed outer rows, typed text errors, or malformed nested typed fields; their existing validation remains in place.

Result: **AUD-M3-005 closed**. The targeted reproduction is now covered by a real checked-in fixture and the M3 verifier.

## AUD-M3-006 — VERIFIED FIXED

The stale verify_m3 comment now describes the fixture-backed catalog/search, discovery/category/ranking, series detail/batch, person/filter and Danmaku coverage. The invocation of verify_m3_danmaku and all verifier assertions remain present. The change is documentation-only and does not weaken test coverage.

Result: **AUD-M3-006 closed**.

## Earlier audit findings and retained KEEP gates

- **AUD-M3-001 — FIXED, unchanged since prior re-audit:** prior independent audit ef82417cf7567b72a2bff4187103ba20dad37d9a verified typed-row/nested-object/text behavior and all six negative fixtures. The current three-commit delta does not alter that parser logic or those fixtures.
- **AUD-M3-002 — FIXED:** current PR acceptance ledger includes an append-only M3 evidence row bound to the current code SHA and exact CI. It does not pre-award audit or reviewer approval.
- **AUD-M3-004 — FIXED:** PR body has been refreshed to describe the real M3 surface, exact candidate SHA and CI, synthetic/offline evidence limits, and the retained M6/global release gates.
- **AUD-M3-003 — OPEN P2, retained as an M6 integration gate:** PM-CATALOG-017 remains **KEEP**. A request-budget tracker primitive and unit coverage are not proof that one non-resettable operation budget is wired across device preflight, every chunk, and every fallback attempt. M6 must connect the same tracker through that complete operation and add a Fake-Transport integration test proving the limit across the entire call. M3 does not claim that end-to-end enforcement is already implemented.

No KEEP item was removed, skipped, downgraded, or relabeled.

## License, fixture and security boundary checks

- Cargo.toml on the baseline declares license = "MIT"; root LICENSE is the full MIT License. The candidate/PR diff introduces no second license, dependency, manifest, lockfile or workflow change.
- The new malformed-ID fixture contains synthetic IDs/text and no real credentials. The prior full M3 fixture audit found the fixture set synthetic/de-identified and no live cookie, token, private signing key or real DRM KeyMaterial. This patch adds no such material.
- Global **AUD-M0-002 source-rights review remains OPEN as a mandatory pre-Release gate**. This M3 audit makes no legal/re-licensing determination and does not authorize a public release.

## Exact CI evidence

**Candidate code SHA bc3e674501736d8474cfd0d78c54b21ec2faf0cf:**
- Rust Fast CI run **47729117653**, event pull_request, top-level head_sha exactly equals the candidate code SHA.
- Job **146334134934** completed / success. Release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all completed / success.
- Job log confirms 17 core-model, 74 core-protocol, 10 series-batch, 4 series-detail, 1 parity-cli unit and 7 CLI integration tests: **113 passed, 0 failed**. The M3 verifier unit test and default/explicit M3 CLI integration tests passed.

**Actual PR documentation head 500f773c4f9b26a5b5a4be5bd538b21582751f3c:**
- Rust Fast CI run **47729257993** has head_sha exactly equal to the current PR head.
- Job **146334598507** completed / success with the same required steps and **113 passed, 0 failed**.

The earlier intermediate implementation SHA 69ba357a6b93e2161c1a3d61e78a4b0d9412b605 had a Format-only failure; it was corrected by bc3e674... and is not used as passing evidence. The failure remains in the historical state; counters are not reset. All CI evidence is offline/synthetic and does not claim live-upstream or physical-device verification.

## Result and handoff

- P0: **0**
- P1: **0**
- Closed findings: **AUD-M3-005, AUD-M3-006** (prior AUD-M3-001/002/004 remain fixed).
- Open P2: **AUD-M3-003 only**, explicitly owned by M6 and preserving PM-CATALOG-017 as KEEP.
- Audit result: **AUDIT_PASS_WITH_P2_FOLLOW_UPS; READY_FOR_INDEPENDENT_REVIEWER_DECISION**. M3 progression is now eligible for independent REVIEWER decision subject to the explicit M6 gate. This report does not merge PR #3 and does not authorize release.
- Next role: **REVIEWER**, mode **REVIEW**. Independently re-fetch and verify this report, current main/state, code SHA, PR head, both exact-head CI runs, and the unchanged M6/global release gates. Keep PR #3 open/draft/unmerged until that decision.
- Preserve counters exactly: root_attempt_count=84, strategy_switch_count=4, infra_failure_count=1, same_root_failure_streak=0, last_deep_replan_at_root_attempt_count=50. No audit failure was recorded; no counter was incremented or reset.
