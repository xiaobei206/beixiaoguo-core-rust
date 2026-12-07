# M6 Developer → Independent Auditor Handoff

Date: 2026-12-07  
Repository: xiaobei206/beixiaoguo-core-rust  
Work item: M6-RUNTIME-RPC-001  
Requested next role: independent AUDITOR

## Live GitHub snapshot

- main HEAD: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
- rotator-state HEAD before this handoff commit: 6942ec43a535e435792ff5b964911ad8882a51b4
- Active development branch: rotator/m6-runtime-rpc-20261207
- Active PR: #6, state OPEN, base SHA ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc, exact current PR HEAD 516caca19f0f56db717b34391c55dab14d47aaa9
- PR changed-file count: 15; the full cumulative PR diff remains the audit subject.
- Remote branches at handoff: main, rotator-state, rotator/m6-runtime-rpc-20261207. No branch was deleted, force-updated or repointed.
- Candidate code SHA: 3dfab0ef403f4f5431074613487085cad763b3a8
- Acceptance ledger blob SHA: 5312f08b8d3c6fafbc6e1dc5c3605edec4efd6ed
- Final docs-bearing PR HEAD: 516caca19f0f56db717b34391c55dab14d47aaa9

## Developer work delivered

The remediation changes in this role are confined to:

1. crates/core-runtime/src/lib.rs
2. docs/PARITY_ACCEPTANCE.md (append-only candidate evidence)

The runtime now classifies v1.0.3 device rejection responses using the existing core-protocol helper before SeriesBatch response parsing. It returns a typed rejected-chunk outcome rather than interpreting the empty/missing row envelope as successful data. A rejection discards partial rows, invokes host-mediated identity recovery at most once, re-preflights the replacement profile and restarts the complete logical batch from chunk zero. The same non-resettable CatalogSeriesBatchOperation request-budget object remains in force across registration, activation, all chunks, retry and fallback.

A public SeriesBatchDeviceLifecycleHost contract makes the host-owned lifecycle explicit. prepare_profile lets the host retain ProfileStore persistence, heartbeat due/attempt policy and activation reuse; recover_rejected_profile requires an atomic compare against the currently persisted identity so concurrent rotations do not trigger redundant registration. Runtime-supplied Register, Heartbeat and Activate callbacks carry out the actual protocol requests through the same operation budget. The host is responsible for persisting the heartbeat-attempt timestamp before the request and success timestamp afterwards, and for serializing identity transitions without holding a global profile lock across network I/O.

Registration, heartbeat and activation response handling now merges only the allowlisted Set-Cookie values ttreq, store-region and store-region-src into the returned DeviceProfile. Other cookie names are ignored; values are length/control-character checked and the profile is validated after merge.

## New deterministic tests

- Both BaseResp.StatusCode rejection values, 263175 and 263176, trigger exactly one identity replacement and a successful full-batch retry.
- A second device rejection after the one recovery attempt is terminal.
- Request-budget exhaustion during replacement/re-preflight/retry cannot replenish the budget or issue a request beyond the cap.
- Guest-cookie allowlist values survive registration and are returned in the result profile; an unrelated cookie is not persisted.
- A host-scheduled heartbeat records attempt/success timestamps and uses the bounded callback.
- A previously activated unchanged identity is not activated again on a subsequent batch.
- Existing SeriesBatch fallback and aggregate-budget integration tests remain in place and use the new host contract.

## Exact CI evidence

Code candidate:
- SHA: 3dfab0ef403f4f5431074613487085cad763b3a8
- Rust Fast CI run: 47870755747
- Job: 146809238739
- Result: completed / success; exact run head_sha equals the code SHA.
- Required steps passed: release panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory.
- Workspace test binaries: 221 passed / 0 failed.
- cargo-deny: advisories, bans, licenses and sources all ok.

Final PR head including the append-only acceptance ledger:
- SHA: 516caca19f0f56db717b34391c55dab14d47aaa9
- Rust Fast CI run: 47871065709
- Job: 146810358152
- Result: completed / success; exact run head_sha equals the final PR HEAD.
- The same required steps passed; workspace test binaries reported 221 passed / 0 failed; cargo-deny advisories/bans/licenses/sources all ok.

Local cargo/rustc/rustfmt/clippy preflight is not claimed because the local Rust toolchain is unavailable. CI is the only Rust toolchain execution evidence.

Two intermediate candidate CI failures were investigated rather than classified as infrastructure:
- SHA 3358c03ec977c29305bb5723d42aa973c366bc1f, run 47869924653: Format only. The rustfmt diff was applied exactly.
- SHA 8fd9f28a3df152a473de86b32b228dd63b0223ad, run 47870260391: Format passed; Clippy exposed duplicate fake-response branches and rejection-code fixture values typed as u16 even though 263175/263176 exceed that range. The fake branches were consolidated and the synthetic rejection-code type corrected to u32. The corrected code SHA and final PR HEAD both passed the full workflow above.
No infrastructure failure is added for these engineering failures.

## Audit request and boundaries

Please independently fetch the complete current PR #6 diff at exact HEAD 516caca19f0f56db717b34391c55dab14d47aaa9, verify the code SHA 3dfab0ef403f4f5431074613487085cad763b3a8, acceptance ledger and both exact-SHA CI records. Re-review all existing M6 KEEP scope and all files in the PR, not only the latest code hunk.

Specifically re-evaluate:

- AUD-M6-006 (prior P1): rejection precedence before the catalog parser; both codes; discard of partial chunk rows; at-most-once recovery; complete-plan restart; identity compare/replace behavior; repeated rejection; request-budget non-reset across preflight/recovery/retry/fallback.
- AUD-M6-007 (prior P2): Set-Cookie parsing and allowlist; guest-cookie propagation; host contract for heartbeat due/attempt persistence; activation reuse for unchanged identity; concurrency expectations and profile-validation behavior.
- Existing AUD-M6-001, AUD-M6-004 and AUD-M6-005 closures and their KEEP mappings.
- RPC capability/origin/Host behavior, fixture provenance, dependency/license/source rights, bounded resources, cancellation, error semantics and all applicable workspace/FFI boundaries.
- Confirm any remaining gap as P0/P1/P2 with path/line, evidence, impact, reproduction and correction standard. Do not infer live upstream compatibility from synthetic Fake-RoundTripper tests.

The new lifecycle trait is a host contract, not a production durable ProfileStore implementation. Actual atomic persisted recovery, heartbeat cadence and timestamp persistence, guest-cookie storage and activation state remain host integration obligations. No live upstream request, production account, real heartbeat cadence, physical device or playback was tested.

The append-only acceptance entry is developer evidence only. AUD-M6-006/007 are not independently marked closed. PM-FIXTURE-029 global fixture audit and AUD-M0-002 pre-public-release source-rights gate remain open. No merge, tag or Release is authorized.

## Role transition

DEVELOPER remediation batch and required CI evidence are complete. Next role is independent AUDITOR on the exact final PR #6 HEAD above. If independent audit finds any P0/P1, return the complete finding set to DEVELOPER for one remediation batch on this same branch/PR. Only after P0/P1 are independently zero may a separate REVIEWER decide acceptance. Do not merge or start a next Milestone from this handoff.
