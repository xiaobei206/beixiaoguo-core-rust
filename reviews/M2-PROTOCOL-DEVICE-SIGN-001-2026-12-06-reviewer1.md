# M2-PROTOCOL-DEVICE-SIGN-001 — REVIEWER independent decision #1

- Role: **REVIEWER**.
- Milestone / work item / failure group: M2 / `M2-PROTOCOL-DEVICE-SIGN-001` / `M2-PROTOCOL-DEVICE-SIGN-001`.
- Live main HEAD: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- PR #2: open, draft, unmerged; base SHA `261827bf45fe4e018c10a03d35f90d1c5f690f0e`; head SHA `859536daa0c48899ba9319ff8a72d5cfac17d3ba`.
- Compare: 14 commits ahead / 0 behind; exactly five changed paths:
  - `crates/core-protocol/src/device.rs`
  - `crates/core-protocol/src/signing.rs`
  - `crates/core-protocol/src/transport.rs`
  - `crates/core-protocol/src/verify.rs`
  - `fixtures/m2/signing_vectors.json`
- All five paths are inside the M2 allowlist. No KEEP row was removed, skipped, downgraded, or reclassified.

## Exact-head CI independently verified

Rust Fast CI run 47688021135:
- Event: `pull_request`; status/conclusion: `completed/success`.
- `head_sha` exactly equals candidate `859536daa0c48899ba9319ff8a72d5cfac17d3ba`.
- Required job 146203895267 completed/success.
- Release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory steps all completed/success.
- Job log: core-model 17 passed; core-protocol 32 passed; parity-cli unit 1 passed; CLI integration 5 passed. Cargo-deny reported advisories, bans, licenses, and sources OK.
- `verify_m1` and `verify_m2` fixture verification are invoked by the CLI integration tests. Evidence is limited to CI, synthetic fixtures, and Fake Transport; no live-upstream or physical-device verification is claimed.

## Previously reported M2 findings rechecked

On the exact candidate, the source and regression coverage support the fixes recorded for AUD-M2-001 through AUD-M2-009:
- decoded query-key/value routing and malformed/duplicate timestamp rejection;
- bracketed IPv6 literal validation;
- HTTPS-only signing plus HTTPS enforcement for signed transport;
- authority/path/query parsing shared by route classification and signature-target comparison;
- exact uppercase method dispatch;
- exactly-one decoded ShortRank pair matching;
- 8 MiB request-body and 10-redirect hard ceilings;
- PlaybackV5 minimum two query components, with one-component rejection and two-component acceptance, both represented in tests/fixture consumed by `verify_m2`.

No lvguo-core source was read. The Go compatibility source checked below is the pinned Go Core baseline only.

## AUD-M2-010 — P2 — percent-escaped URL paths are not decoded before route allowlisting — OPEN

**Affected Rust code**
- `crates/core-protocol/src/transport.rs:374-444`: `parse_absolute_url` stores the path substring directly in `ParsedHttpUrl.path` using `path.to_owned()`; it does not percent-decode the path.
- `crates/core-protocol/src/signing.rs:72-75`: `classify_signing_family` passes `parsed.path` directly to the exact route allowlist.

**Pinned Go baseline evidence**
- Go Core checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`.
- `v103_signer.go` blob: `5f22aaf1ed21d9200691bb5108ccc801e13e74ac`.
- `V103Signer.Sign` parses with `url.Parse` and dispatches endpoint families using `u.Path` (for example, `isV103CatalogGETPath(u.Path)`).
- Go `net/url.URL.Path` is the decoded path representation; `RawPath` / `EscapedPath()` preserve the encoded form. Official reference: https://pkg.go.dev/net/url#URL.

**Reproduction**
```text
GET https://api.example.invalid/reading/bookapi/search/cue/v%31/?ts=1796292672&_rticket=1796292672345
```
Go `url.Parse` yields decoded path `/reading/bookapi/search/cue/v1/`, so the pinned Go route allowlist selects the Legacy family and the valid terminal timestamp pair is accepted. Rust currently retains `/reading/bookapi/search/cue/v%31/` as `ParsedHttpUrl.path`; its exact `family_for_path` match fails and `classify_signing_family` returns `None`. The encoded and literal routes therefore diverge from Go Core behavior.

**Impact**
A valid Go-compatible request using percent-encoded path characters is rejected by Rust before signing. This is an observable endpoint-routing parity gap. It does not demonstrate an unsafe transport bypass, but M2 cannot be accepted while this KEEP behavior differs.

**Required repair**
- Parse and validate percent escapes in the URL path, and use the Go-compatible decoded path for endpoint-family matching and numeric route-shape checks.
- Preserve the original escaped path separately for the actual request/signature-target contract; do not double-decode and do not broaden the endpoint allowlist.
- Add regression tests proving the percent-escaped and literal route classify identically, malformed path escapes are rejected, and `verify_m2` consumes at least one relevant synthetic fixture.
- Run `parity-cli verify-m1` and `parity-cli verify-m2`, obtain Rust Fast CI on the exact new candidate SHA, then hand back to an independent AUDITOR.

## Decision

**RETURN_TO_DEVELOPER / PATCH.** P0=0; P1=0; new M2-scoped open P2=1 (`AUD-M2-010`). The audit5 report remains valid evidence for the previously audited checks but does not supersede this independently found path-decoding gap. M2 remains unaccepted; PR #2 must stay open/draft/unmerged. Do not update the M2 acceptance row to PASS, merge, tag, or release.

Global `AUD-M0-002` remains an open mandatory pre-Release source-rights gate.

## Counter and scope preservation

- root_attempt_count=20
- strategy_switch_count=1
- infra_failure_count=1
- same_root_failure_streak=0
- last_deep_replan_at_root_attempt_count=0
- Counters are carried forward unchanged; no reset, decrement, or artificial increment.
- No production code/tests were modified by REVIEWER.
- Next role: **DEVELOPER / PATCH**, same M2 work item and failure group.
