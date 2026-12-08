# M7 Developer → Independent Auditor Handoff

- Work item: `M7-FFI-MOBILE-001`
- Branch: `rotator/m7-ffi-mobile-bindings-20261207`
- PR: [#7](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/7) — OPEN_DRAFT, not merged.
- Base SHA: `94bfada8ee78ce58521bb6b51f028b1546f7f006`
- Implementation/code SHA: `19cfd8abc2a3b01d32d03ac7323a22fd8406770a`
- Current PR head: `fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f`
- The single commit after the implementation SHA changes only `docs/PARITY_ACCEPTANCE.md`; the complete PR diff is 41 paths (35 added, 6 modified, 0 deleted; 7,600 additions / 20 deletions). `docs/PARITY_MATRIX.md` is unchanged.
- Main remains at `94bfada8ee78ce58521bb6b51f028b1546f7f006`. The existing M7 branch is the only active Milestone branch. M6 PR #6 is closed/merged at `cc506ea971d3c4599c87c7f04a8f02de94a52d37`; its retained branch ref is historical and cleanup is deferred, not a gate.

## Exact current PR-head CI

Both required workflows completed successfully on the exact current PR head `fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f`.

| Workflow / job | Run / job ID | Result |
|---|---|---|
| Rust Fast CI | [47990588091](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47990588091) / `147221619509` | completed/success; panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all succeeded; 250 passed / 0 failed |
| Mobile Bindings — Android | [47990588277](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47990588277) / `147221620735` | completed/success; header verification, M7 Rust tests + `verify-m7`, Release AAR build/inspection and exact Release AAR emulator smoke all succeeded |
| Mobile Bindings — iOS 15 | [47990588277](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47990588277) / `147221620267` | completed/success; header verification, M7 Rust tests + `verify-m7`, iOS 15 device/simulator XCFramework build/inspection and simulator ABI/client lifecycle smoke all succeeded |

Artifacts reported by GitHub for run `47990588277` (the metadata binds each artifact to exact head `fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f`):
- Android AAR archive: artifact `16137590353`, 2,026,022 bytes, archive digest `sha256:e00de32362cef3bc211767dcdd4411e4b6979a7c964b2b2d98f29b4da675247e`, expires 2026-12-22.
- iOS 15 XCFramework archive: artifact `16137281152`, 35,085,388 bytes, archive digest `sha256:003777cb1dd75391ec6896abc49f2674fa5a3acc532839b3d38706490949370b`, expires 2026-12-22.

The local Rust toolchain is unavailable in this execution environment. No local cargo command is claimed; the listed results are exact-head CI evidence.

## Previous audit and developer remediation claims

The prior independent report `audits/M7-FFI-MOBILE-001-2026-12-08-audit-ff96244a.md` (blob `98f91741f1d3f5269523fcea50d94da0cc8891e1`) reviewed the older head `ff96244aa0d524b72a76b80c8a6c3939b7b87c82`, with P0=0, P1=1, P2=1:
- `AUD-M7-013` (P1): synchronous foreign host lifecycle callbacks could outlive/bypass Close's grace deadline.
- `AUD-M7-014` (P2): same-client lifecycle re-entry could deadlock.

The implementation changes are in code SHA `19cfd8abc2a3b01d32d03ac7323a22fd8406770a`; the later acceptance-ledger-only commit advances the PR head to `fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f`. The developer reports the following remediation and regression coverage, which remains **pending independent verification**:
- `AUD-M7-013`: lifecycle notifications are dispatched on a dedicated worker; Core-owned cancellation is signaled before queuing host cancellation; Close waits only for the remaining shared grace deadline; the host context remains retained until the close callback returns. Added blocked-`cancel_all` and blocked-`close` tests covering bounded return, timeout, context lifetime and exactly-once close.
- `AUD-M7-014`: same-client lifecycle re-entry is rejected through nonblocking lifecycle admission with a `concurrency_limit` result. Added a regression through the production `ReplaceDeviceProfile` registration-encoder callback.
- Do not mark either finding closed based on this developer handoff. Re-open the full current diff and independently confirm the code, test paths, behavior and edge cases.

## Mandatory independent review scope

Review the exact full PR diff and M7 scope, not only the remediation hunks:
- KEEP rows `PM-MOBILE-026`, `PM-MOBILE-027`, `PM-MOBILE-028`; pinned Go API inventory and public method/JSON parity.
- `core-ffi` C ABI, header generation, JNI/Swift wrappers, ownership/freeing, panic containment, pointer/length/UTF-8 validation, handles and thread/re-entry rules.
- Host callback lifecycle ordering, context ownership after timeout, cancellation, Close deadline semantics, concurrency/resource bounds and error mapping.
- M7 fixtures/provenance, `parity-cli verify-m7`, update-manifest target and host-observed asset validation, dependency/license/source boundaries.
- Android AAR ABI/package inspection and emulator smoke; iOS 15 device/simulator XCFramework build and simulator smoke. These are CI emulator/simulator results, not physical-device verification.

Retained gates: `PM-FIXTURE-029_GLOBAL_AUDIT`, `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, and `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED`. CI does not establish live-upstream parity, production signing/credentials, DRM playback, publisher authentication, physical-device operation, or production RSS/performance.

## Decision requested

Perform a fresh independent audit of exact PR head `fbf94af0c1d8c1e5359bc5a29830d33625bb0c6f`. If P0/P1 is nonzero, return one complete remediation batch to DEVELOPER on this same branch/PR. If P0/P1=0, write the audit report and hand the exact reviewed SHA to an independent REVIEWER. No self-approval, merge, tag, Release, or DONE status is authorized by this handoff.
