# Independent audit — ROTATOR-OPS-P2-001 / PR #1

- Audit date: 2026-12-07 UTC
- Role: AUDITOR (read-only; no production source, test, PR, or ref mutation)
- PR: [#1](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/1), draft/open
- Exact audited PR head: `498998106d8d5ac44b4c2c1d4151dfd4060efcce`
- PR branch: `rotator/m2-transport-hardening-20261206`
- Merged M2 comparison baseline: `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`
- Pinned Go Core source checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`
- Exact-head CI: Rust Fast CI run [#47681645264](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47681645264), job `146183825849`; run `head_sha` exactly equals the audited PR head. Conclusion: **failure**. Format failed; Clippy, Build, Test and dependency checks were skipped.
- Scope: compare the four unique PR commits to the already-merged M2 implementation and verify the transport contract against the pinned Go source. This is source-level review only; no live-upstream or device claim.

## Decision

**AUDIT_REJECT_PR1_OBSOLETE_REDUNDANT_WITH_P1_FINDINGS**

The four-commit PR #1 is not a valid merge candidate. Its stated transport hardening and its device fixture constructor correction are already represented by the merged M2 code on `main`. The remaining branch copy is both unparsable and less strict than the merged transport implementation. Do not merge or attempt a production-code remediation on this branch. The independent Reviewer should make an explicit disposition, with the recommended outcome to close PR #1 as obsolete/redundant. Preserve its branch/history until that disposition is recorded and a safe ref-delete capability is available.

Finding counts: **P0 = 0, P1 = 2, P2 = 0**.

## Findings

### AUD-OPS-P2-001-001 — P1 — Duplicated Rust definitions make the PR head unparsable

**Evidence**

At the exact PR head `498998106d8d5ac44b4c2c1d4151dfd4060efcce`, `crates/core-protocol/src/transport.rs` is 2,835 lines and repeats the same transport helpers and test module four times:

- `validate_request`: lines 276, 921, 1558, 2203
- `parse_absolute_url`: lines 354, 999, 1636, 2281
- `resolve_redirect`: lines 437, 1083, 1719, 2365
- `mod tests`: lines 499, 1145, 1781, 2427

The exact-head CI job failed at **Format** with `error: unexpected closing delimiter: `)``; rustfmt reported it could not parse `crates/core-protocol/src/transport.rs`. The exact-head run had `head_sha=498998106d8d5ac44b4c2c1d4151dfd4060efcce`; subsequent Rust steps were skipped. This is direct CI evidence, not an inference from an older or neighbouring SHA.

**Impact**

The candidate cannot pass the repository's required preflight and cannot be safely merged. The duplicate module/function definitions would also remain invalid Rust after a mere formatting pass.

**Disposition / correction standard**

Treat this branch as obsolete rather than continuing incremental repair: the merged M2 implementation already contains the relevant transport hardening. If the Reviewer chooses to retain the work for archaeology, leave it unmerged and record that it is not an acceptable implementation candidate. Do not delete or rewrite the branch during this audit.

### AUD-OPS-P2-001-002 — P1 — PR copy regresses existing signed-transport and IPv6 validation

**Evidence**

The PR copy at `crates/core-protocol/src/transport.rs:276-303` validates method, URL presence/shape and headers, but does not reject a signed request whose parsed URL scheme is not HTTPS.

The merged M2 implementation on current `main` at `crates/core-protocol/src/transport.rs:293-307` explicitly returns `SignatureInvalid` when `request.signed && parsed_url.scheme != "https"`.

The PR copy's parser at `crates/core-protocol/src/transport.rs:379-388` accepts a bracketed host after locating `]` without validating that the bracket contents are an IPv6 literal. The merged M2 parser at `crates/core-protocol/src/transport.rs:397-401` validates the literal with `std::net::Ipv6Addr` before accepting it.

These are not optional enhancements: the PR branch's versions are weaker than the code already present on `main`.

**Pinned Go contract**

At Go Core checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`, `transport.go:110-137` rejects redirects for signed requests, allows only GET/HEAD, enforces same-origin, caps redirects, and charges each exchange to the request budget. The transport interface comments at `transport.go:12-30` also make redirect ownership explicit: a custom high-level transport must enforce the policy, and a RoundTripper must not follow redirects. The current merged Rust M2 implementation retains the stricter security checks while implementing this policy.

**Impact**

Merging or copying the PR implementation over the merged implementation could permit signed HTTP requests and accept malformed IPv6 authorities. That would weaken the existing request-security boundary.

**Disposition / correction standard**

Do not merge the PR copy. Any future transport change must preserve the current merged signed-HTTPS and IPv6 checks and pass the exact-head full Rust CI and PM-HTTP-SIGN-007 review. No source edit was made during this audit.

## Redundancy check against merged M2

The Merged M2 code at `9c3dece32bb0e1ff4367044a27662a4dc396f1fe` (and current main's transport source) already contains:

- method/header/HTTP(S) URL validation and signed-HTTPS enforcement;
- one checked deadline and request-body limit;
- bounded in-flight concurrency and per-exchange budget charging;
- rejection of transport adapters that follow redirects internally;
- redirect restrictions for signed, non-GET/HEAD, body-bearing, cross-origin and policy-denied requests;
- redirect-count limit and duplicate/empty Location rejection;
- same-origin comparison using normalized scheme/host/effective port;
- strict IPv6 literal parsing.

The device-only change in `crates/core-protocol/src/device.rs` is also already present on current main: the heartbeat fixture uses `V103DeviceProtocol::with_default_origins(FakeEnvelopeEncoder)` (main line 960). The corresponding PR branch line 956 has the same constructor correction. This part is redundant, not an outstanding M2 gap.

Therefore, PR #1 does not contain a remaining M2 KEEP that needs to be integrated. Its four unique commits are an obsolete duplicate of already-merged behavior, with the two P1 defects above.

## Governance and next action

At audit time, live inventory contained **8 branches**: `main`, `rotator-state`, and six other refs; there was **1 open PR**, this draft PR #1. The five already-merged/ancestor refs listed in ROTATOR_STATE remain candidates for deletion only through an authorized safe DELETE-ref operation. No such operation is exposed by the available GitHub connector. Force-moving refs is not an acceptable substitute.

The Reviewer should:
1. independently verify this report and the exact PR head/CI evidence;
2. make and persist an explicit PR #1 disposition (recommended: close as obsolete/redundant; do not merge);
3. keep all ref deletion blocked until a real safe DELETE-ref capability is authorized and available;
4. re-inventory live branches/open PRs after cleanup; create no M5 branch until the two-permanent-plus-at-most-one-active-branch invariant is restored.

No production files, tests, PR metadata, or refs were changed during this audit.
