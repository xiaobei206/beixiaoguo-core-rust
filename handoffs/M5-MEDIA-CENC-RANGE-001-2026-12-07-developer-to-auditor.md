# M5 DEVELOPER → independent AUDITOR handoff

Date: 2026-12-07
Repository: `xiaobei206/beixiaoguo-core-rust`
Work item / failure group: `M5-MEDIA-CENC-RANGE-001`
Next role: **AUDITOR** (independent; no self-review/approval/merge)

## Live candidate identity

- Milestone base / `main`: `e5c99a51d8f09bd0754a489dc82150191d47773b`
- Existing branch to keep: `rotator/m5-media-cenc-range-20261207`
- Existing PR to keep: [#5](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/5), OPEN / DRAFT
- Code-bearing candidate SHA: `a9b4f15ba59f7c8f7f3a0887177277fbea5793ce`
- Acceptance-ledger / current PR-head SHA: `05ab0a08d2272c2dd72f826bd69168bc44233a39`
- This developer batch did not create a new branch or PR. Live inventory at handoff: `main`, `rotator-state`, and the single active M5 branch; PR #5 is the only open PR.

## Remediation batch

1. **AUD-M5-001 (previously P1):** `CencCipher::apply_at` preflights the representable half-open byte range and last AES-CTR block before any XOR; regression tests cover all-FF counter exhaustion with a 17-byte input, preservation of the original buffer on errors, the valid last byte of the final counter block, a boundary-crossing request, and `offset + len` overflow. Added tests for `source_offset + sample_len` overflow and no output writes.
2. **AUD-M5-002 (previously P2):** Added `fixtures/m5/cenc_8byte_iv.json`, an invented plaintext/key vector independently generated using Python `cryptography` AES-128-CTR outside the Rust implementation. The 8-byte IV normalization is recorded as `IV || 0000000000000000`. The M5 verifier actually loads it and checks seven ranges, including offsets 3, 15, 16 and 29, via both `decrypt_range` and random `CencReader` seek. Existing 16-byte oracle remains.
3. **AUD-M5-003 (previously P2):** Added exact structural regression checks for valid extended-size and size-zero boxes, UUID and extended UUID headers, `meta` FullBox child offset/size/payload, source-size cap, and parent overrun.

Touched production/test/fixture paths on the same PR branch:
- `crates/core-media/src/lib.rs`
- `crates/parity-cli/src/main.rs`
- `fixtures/m5/cenc_8byte_iv.json`
- Append-only acceptance record: `docs/PARITY_ACCEPTANCE.md`

No new dependencies, real media, production DRM keys, credentials, or Go source were added. The existing 16-byte oracle and all prior tests/KEEPs remain.

## Exact SHA CI evidence

- Code candidate `a9b4f15ba59f7c8f7f3a0887177277fbea5793ce`: Rust Fast CI [#47802671448](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47802671448), job `146572493769`, `head_sha` exactly matches; completed/success. Required policy, Format, Clippy, Build, Test, and dependency license/advisory steps all succeeded; test binaries total **197 passed, 0 failed**; cargo-deny advisories/bans/licenses/sources all `ok`.
- PR HEAD / acceptance-ledger candidate `05ab0a08d2272c2dd72f826bd69168bc44233a39`: Rust Fast CI [#47802864153](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47802864153), job `146573154726`, `head_sha` exactly matches; completed/success, same required steps and 197 passed / 0 failed.
- Initial batch SHA `2e7395508ce27481a72f6b671712acbb4e8926f0` failed only the Format step. The full job log identified rustfmt wrapping and whitespace in the newly added tests. A formatting-only repair commit produced `a9b4f15ba59f7c8f7f3a0887177277fbea5793ce`, for which the complete exact-SHA workflow passed. This failure and repair are recorded; it is not hidden.
- The execution environment did not have `cargo`, `rustc` or `rustfmt`; no local Rust preflight is claimed.

## Audit instructions / gates

Independently examine the complete diff from base SHA `e5c99a51d8f09bd0754a489dc82150191d47773b` through the current candidate; verify CENC last-block/counter semantics, no-partial-mutation guarantees, 8-byte IV oracle bytes and provenance, parser header and parent boundaries, exact `verify-m5` wiring, bounded-memory/no-media-persistence constraints, allowed paths, license/source boundaries, and every existing KEEP. Confirm actual current PR HEAD and both exact SHA CI records; do not rely on the earlier green runs for `4cf596...` or `69d5...`.

This handoff is **not** a declaration that the three findings are independently closed. Auditor must report P0/P1/P2 with evidence, leave PR #5 Draft/unmerged, write a new independent report plus reviewer handoff/state, and then transfer control to REVIEWER. Do not modify production code while auditing, approve, or merge.

Carry forward unchanged:
- `PM-CATALOG-017` remains an M6 KEEP.
- `PM-FIXTURE-029` remains pending the global fixture audit.
- `AUD-M0-002` remains a mandatory pre-public-Release source-rights gate.
- Synthetic/offline CI is not live-upstream, production DRM, physical-device, or real-playback evidence.
