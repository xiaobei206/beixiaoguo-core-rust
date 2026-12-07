# M5 DEVELOPER → independent AUDITOR handoff

Date: 2026-12-07
Repository: `xiaobei206/beixiaoguo-core-rust`
Work item / failure group: `M5-MEDIA-CENC-RANGE-001`
Next role: **AUDITOR** (independent; no self-review/approval/merge)

## Live candidate identity

- Main/base SHA: `e5c99a51d8f09bd0754a489dc82150191d47773b`
- Existing branch to keep: `rotator/m5-media-cenc-range-20261207`
- Existing PR to keep: [#5](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/5), OPEN / DRAFT / unmerged
- Code-bearing candidate SHA: `a9b4f15ba59f7c8f7f3a0887177277fbea5793ce`
- Current acceptance-ledger / PR HEAD SHA: `25c5b6b3b78c1f58b41c204cf91ddb717b062b7a`
- Exact code CI: [Rust Fast CI #47802671448](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47802671448), job `146572493769`, exact code SHA, completed/success.
- Exact current PR-head CI: [Rust Fast CI #47803595461](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47803595461), job `146575650917`, `head_sha` exactly `25c5b6b3b78c1f58b41c204cf91ddb717b062b7a`, completed/success.
- Intermediate acceptance-ledger snapshot `05ab0a08d2272c2dd72f826bd69168bc44233a39` separately passed exact-head CI [#47802864153](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47802864153), job `146573154726`; the follow-up is preserved append-only.
- Both current code and current PR-head runs passed policy, Format, Clippy, Build, Test and dependency license/advisory steps; each reported **197 passed / 0 failed**, with cargo-deny advisories/bans/licenses/sources all `ok`.
- Live inventory is exactly `main`, `rotator-state`, and the single active M5 branch; PR #5 is the only open PR. This work created no replacement branch or PR.

## Batched remediation candidate

1. **AUD-M5-001 (previously P1):** `CencCipher::apply_at` preflights representable half-open byte range and final AES-CTR block before any XOR; tests cover an all-FF counter with a 17-byte input, preservation of original bytes on counter/range errors, the valid final counter byte, boundary-crossing request, `offset + len` overflow, and `source_offset + sample_len` overflow/no output writes.
2. **AUD-M5-002 (previously P2):** `fixtures/m5/cenc_8byte_iv.json` is an invented plaintext/key oracle independently generated using Python `cryptography` AES-128-CTR outside this Rust implementation. The fixture records 8-byte IV normalization as `IV || 0000000000000000`. `verify-m5` loads it and checks seven ranges (including offsets 3, 15, 16 and 29) using `decrypt_range` and random `CencReader` seeks. The existing 16-byte oracle remains.
3. **AUD-M5-003 (previously P2):** positive structural tests cover extended-size and size-zero boxes, UUID and extended UUID headers, `meta` FullBox child offsets/sizes/payload, configured source-size cap, and parent-bound rejection.

Touched active-branch paths:
- `crates/core-media/src/lib.rs`
- `crates/parity-cli/src/main.rs`
- `fixtures/m5/cenc_8byte_iv.json`
- append-only evidence in `docs/PARITY_ACCEPTANCE.md`

No new dependencies, real media, service credentials, production DRM keys, or Go source were added. Existing tests and all KEEP constraints remain.

## Open parity-matrix scope gap (must not be silently closed)

At live main SHA `e5c99a51d8f09bd0754a489dc82150191d47773b`, `docs/PARITY_MATRIX.md` still has RU-001 status `PLANNED`. The active M5 work-item `allowed_paths` permits `crates/core-media/**`, `crates/parity-cli/**`, and `fixtures/m5/**`; its shared-write allowlist includes `docs/PARITY_ACCEPTANCE.md` but **does not include `docs/PARITY_MATRIX.md`**. This developer node therefore did not edit the matrix or broaden authorization. The acceptance ledger and PR body disclose this limitation. The candidate is not to be called fully parity-accepted while the RU-001 matrix row remains PLANNED. As an independent gate, explicitly disposition this mismatch in the audit report; do not mutate the matrix. Require a properly authorized future update or other governance-approved resolution before M5 is treated as fully accepted. If this is a blocker, return the work item instead of approving it.

## Audit instructions / limitations

Audit the full diff from base `e5c99a51d8f09bd0754a489dc82150191d47773b` through code SHA `a9b4f15ba59f7c8f7f3a0887177277fbea5793ce`, plus the current PR/ledger head `25c5b6b3b78c1f58b41c204cf91ddb717b062b7a`. Re-check live PR HEAD and the exact CI evidence above; do not substitute historical runs for `4cf596...`, `69d5...`, or the intermediate head.

Inspect CENC last-block/counter semantics and no-partial-mutation guarantees; 8-byte IV vector bytes and provenance; range/random-seek integration; parser header/parent/source limits and nesting; bounded memory and no media persistence; allowed paths; license/source boundaries; all KEEP. Report P0/P1/P2 with evidence without editing production code. The three findings are **not** declared independently closed by this developer handoff. Keep PR #5 Draft/unmerged, write a separate audit report and Reviewer handoff/state atomically, and transfer control to REVIEWER only after independent audit.

Carry forward unchanged:
- `PM-CATALOG-017` remains an M6 KEEP.
- `PM-FIXTURE-029` remains pending the global fixture audit.
- `AUD-M0-002` remains a mandatory pre-public-Release source-rights gate.
- Synthetic/offline CI is not live-upstream, production DRM, physical-device, or real-playback evidence.
