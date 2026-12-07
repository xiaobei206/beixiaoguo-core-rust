# ROTATOR-OPS-P2-001 — Reviewer to Auditor Handoff

Date: 2026-12-07 UTC  
Repository: `xiaobei206/beixiaoguo-core-rust`  
Role transition: **REVIEWER / GOVERNANCE_CLEANUP → AUDITOR / GOVERNANCE_CLEANUP_AUDIT_PR1**

## Live repository state

- `main`: `e5c99a51d8f09bd0754a489dc82150191d47773b`
- `rotator-state` before this atomic handoff: `4d7357a88f4c3f9dc6c81873557dd8358a066312`
- PR #4 is already closed and merged; do not reopen or recreate it.
- PR #1 is the only open PR and remains draft.
- Live refs: eight total; two permanent branches plus six stale/active milestone refs.

## M4 is complete — verified, not reopened

- Code SHA: `36acb166f3c40148f941440d512a6366c7cdbd56`; Rust Fast CI #47753015330 / job #146409991525, exact `head_sha`, completed/success.
- Reviewed PR #4 HEAD: `3f3c41b9422679f897fb4e181ab6d907602f35e8`; Rust Fast CI #47753147625 / job #146410400520, exact `head_sha`, completed/success.
- Both jobs report success for release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks. The acceptance ledger records 187 passed / 0 failed.
- Independent AUDITOR report commit: `7404234c9ecece985c79b48abe5decd4f5ff9265`; M4-scoped P0/P1/P2 = 0.
- Independent REVIEWER report commit: `d248b914ad3fe7b73b15baaece7a9589f6f93ff3`.
- PR #4 merged at `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`; exact merge CI #47754815380 / job #146415662662 passed. Lockfile reconciliation `6909d726887ec2860bd75f3ee8322996a22a0bcd` passed #47754837935 / job #146415892753.
- Current main is a later docs-only acceptance append. PM-CATALOG-017 remains an M6 KEEP; global PM-FIXTURE-029 remains pending; AUD-M0-002 remains mandatory before public Release. Production Legacy signing and native Android/iOS host CSPRNG wiring remain unproven. All M4 evidence is synthetic/offline, not live-service or physical-device playback evidence.

## Branch and PR inventory

Current live branch refs:

| Ref | HEAD | Disposition |
|---|---|---|
| `main` | `e5c99a51d8f09bd0754a489dc82150191d47773b` | permanent |
| `rotator-state` | prior HEAD `4d7357a88f4c3f9dc6c81873557dd8358a066312` | permanent; this handoff advances it atomically |
| `rotator/m2-go-compat-transport-20261206` | `9c3dece32bb0e1ff4367044a27662a4dc396f1fe` | PR #2 exact merged head; safe-delete candidate |
| `rotator/m2-go-parity-fixes-20261206` | `261827bf45fe4e018c10a03d35f90d1c5f690f0e` | ancestor of merged PR #2 head; safe-delete candidate |
| `rotator/m2-transport-hardening-20261206` | `498998106d8d5ac44b4c2c1d4151dfd4060efcce` | PR #1 unique work; preserve and audit |
| `rotator/m3-catalog-api-parity-20261206` | `500f773c4f9b26a5b5a4be5bd538b21582751f3c` | PR #3 exact merged head; safe-delete candidate |
| `rotator/m4-playback-drm-20261206` | `3f3c41b9422679f897fb4e181ab6d907602f35e8` | PR #4 merged; same tracked paths as main and no code-file blob differences; safe-delete candidate |
| `rotator-m2-payload-staging` | `bfe3a1dd9a4709091c02caded254eef028930a6a` | ancestor of merged M2 work; safe-delete candidate |

PR #1 is open/draft, head `498998106d8d5ac44b4c2c1d4151dfd4060efcce`. Its four unique commits relative to merged M2 are:

- `28265a85457252118166e196cda5f091c9246f6f`
- `c83618f69f6c9bf0c4966c3565a4f7ed55a1196d`
- `7c43f343bc1d80f5099d97423068c55b85f8549d`
- `498998106d8d5ac44b4c2c1d4151dfd4060efcce`

They modify `crates/core-protocol/src/device.rs` and `crates/core-protocol/src/transport.rs`; visible transport additions include HTTP request method/URL/header validation, checked deadlines, charging the request budget after obtaining an in-flight slot, restricted redirect replay, ambiguous Location rejection, URL resolution, and adversarial tests. The PR1 head compares as four commits ahead / fifteen behind main and is not redundant with merged PR #2. The merged PR #2 branch is 23 commits ahead / four behind the PR1 branch in the relevant comparison. Do not discard PR #1 by branch-name or age.

Merged PR evidence:
- PR #2 merged at `09389e7eba680838db6587e457ea9b970df9bbb4`.
- PR #3 merged at `cb43301f2655d391210a92c4b8a24c63e6bcb60f`.
- PR #4 merged at `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`.

## Tooling boundary and safe next action

The connected GitHub actions expose read, create/update-ref and Git object writes, but no safe DELETE-ref action. No refs were deleted, force-updated, or repointed; PR #1 was not closed. Do not emulate deletion by force-updating a ref or use an unsupported endpoint.

The five refs above are candidates for deletion only after an authorized safe ref-management capability becomes available. First, independently audit PR #1's four unique commits against the merged M2 implementation and report concrete findings. AUDITOR must not modify production code, close/merge PR #1, or delete its branch. Then REVIEWER decides whether to merge/close/preserve PR #1. Only after the stale refs are safely removed and the branch/open-PR inventory is rechecked may M5 start.

No M5 branch has been created. Next M5 work, when unblocked, must be one branch / one PR / one batched milestone, using latest main; maintain all existing KEEP and source/license gates.
