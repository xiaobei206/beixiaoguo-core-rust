# M5 Developer → independent AUDITOR handoff — AUD-M5-004

Date: 2026-12-07  
Repository: `xiaobei206/beixiaoguo-core-rust`  
Work item / failure group: `M5-MEDIA-CENC-RANGE-001`  
Decision to re-audit: prior AUDIT_RETURN_TO_DEVELOPER (P0=0, P1=0, P2=1)  
Keep branch: `rotator/m5-media-cenc-range-20261207`  
Keep PR #5: OPEN / DRAFT / unmerged  
Base: `main` at `e5c99a51d8f09bd0754a489dc82150191d47773b`  
Current code SHA: `fdabe1771221a6404d69f6b14a2b04a84c2f4559`  
Current PR / acceptance-ledger HEAD: `3f0a32926214f9afa0ddb3310c61d029544416bb`

## Live refs and branch governance

- Live branch inventory: only `main`, `rotator-state`, and the one active M5 branch above.
- PR inventory: only PR #5 is open, and it remains Draft. Do not create a replacement M5 branch/PR.
- Main HEAD is `e5c99a51d8f09bd0754a489dc82150191d47773b`.
- M4 PR #4 is already closed and merged at `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`; independent M4 Auditor and Reviewer already passed. Do not reopen or replace M4.

## Exact SHA CI evidence

1. Code SHA `fdabe1771221a6404d69f6b14a2b04a84c2f4559`: Rust Fast CI #47806518079 / job 146585737144, Actions API confirms exact `head_sha`, completed/success. Release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory all succeeded. Workspace test binaries report **198 passed / 0 failed**. cargo-deny advisories/bans/licenses/sources all `ok`.
2. Current PR HEAD `3f0a32926214f9afa0ddb3310c61d029544416bb` (append-only acceptance ledger update): Rust Fast CI #47806894750 / job 146587030697, Actions API confirms exact `head_sha`, completed/success. Setup, panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory, and cleanup succeeded. This is the exact current PR-head run, not a historical substitute.
3. First implementation commit `ad9d164d8455e9446e6832779022d72062b869c0` had a Format-only failure in #47806387254/job 146585293400. Logs identified four rustfmt layout diffs; all were corrected in the current code SHA `fdabe177...`. No Clippy/build/test/license failure occurred on that failed run because dependent steps were skipped.
4. Earlier exact M5 candidate and PR-head CI are historical, already captured in the acceptance ledger and prior state. Do not use them to replace the two current runs above.
5. Local container had no `cargo`, `rustc`, or `rustfmt`; developer did not claim local Rust preflight.

## AUD-M5-004 remediation to independently verify

The prior audit finding was that `verify-m5` only checked `test_ranges` were arrays. Empty arrays silently skipped byte-range decryption and random-seek assertions. Empty MP4 byte arrays and empty expected structure lists could also weaken parser checks vacuously.

Current code candidate changes in `crates/parity-cli/src/main.rs` and `fixtures/m5/encrypted_sample.json`:

- Introduces mandatory, exact 7-entry range contracts for both IV modes, with non-empty and bounded positive ranges.
- Requires the full sample range, at least one non-aligned offset, and an AES-block-crossing range; the 16-byte-IV fixture now covers the full 143-byte sample.
- Retains all seven 8-byte-IV points, including starts 3, 15, 16 and 29.
- Rejects empty plaintext, ciphertext, source and MP4 box fixture bytes; rejects an empty parsed box tree.
- Requires top-level structural assertions to include `ftyp` and `moov`, and nested assertions to include `mvhd`, `trak`, `mdia`, and `hdlr`, in addition to the prior comparisons.
- Adds a negative regression test proving complete coverage passes while empty, missing and undersized range arrays fail.

Please inspect the complete exact PR diff and independently determine whether this genuinely closes AUD-M5-004 without weakening previous M5 requirements. Also verify that the new required-range contract, fixture assertions, test ordering, and exact PR-head workflow evidence are coherent. Developer did not self-audit, self-approve, or merge.

## Mandatory governance gate — do not bypass

Live main `docs/PARITY_MATRIX.md` still marks RU-001 as `PLANNED`. That file is outside the current M5 `allowed_paths/shared_write_allowlist`, so it was intentionally not modified. This is an external acceptance-sync blocker:

- Keep RU-001 PLANNED / open unless an authorized matrix update or explicitly approved equivalent disposition is provided.
- Do not declare M5 fully accepted or merge PR #5 while this gate is unresolved.
- Your report must explicitly distinguish technical AUD-M5-004 closure from the separate RU-001 governance blocker.

Preserve these KEEP / release gates:
- `PM-CATALOG-017` remains an M6 KEEP.
- `PM-FIXTURE-029` remains pending the global Fixture audit.
- `AUD-M0-002` remains mandatory before public Release.
- Production Legacy signing and host CSPRNG wiring remain unproven.
- CI is offline/synthetic only. No live-upstream, real commercial DRM key, physical-device or actual playback claim.

## Next role

**AUDITOR** — independently re-audit the full current PR #5 diff and exact PR-head CI. Record P0/P1/P2 and whether AUD-M5-004 is closed. Keep PR #5 Draft/unmerged. If technical audit passes, hand off to the separate REVIEWER, but Reviewer must still treat RU-001 as an unresolved merge gate until authorized disposition is recorded.
