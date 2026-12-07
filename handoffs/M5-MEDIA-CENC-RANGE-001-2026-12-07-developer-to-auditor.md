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
- Current acceptance ledger blob SHA: `b213643f2359d0b96f72ec362d57212a6a40edf1`
- Current exact code CI: [Rust Fast CI #47802671448](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47802671448), job `146572493769`, exact `head_sha` `a9b4f15ba59f7c8f7f3a0887177277fbea5793ce`, completed/success.
- Current exact PR-head CI: [Rust Fast CI #47803595461](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47803595461), job `146575650917`, exact `head_sha` `25c5b6b3b78c1f58b41c204cf91ddb717b062b7a`, completed/success.
- The intermediate ledger snapshot `05ab0a08d2272c2dd72f826bd69168bc44233a39` also passed its exact-head run [#47802864153](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47802864153), job `146573154726`; the append-only follow-up records that evidence. The current PR HEAD was re-tested again after the follow-up.
- All three current refs are exactly `main`, `rotator-state`, and the single M5 branch; PR #5 is the only open PR. No replacement branch or PR was created.

## Batched remediation

1. **AUD-M5-001 (previously P1):** `CencCipher::apply_at` preflights the representable half-open byte range and last AES counter block before XOR; tests cover an all-FF counter with a 17-byte input, preservation of original bytes on counter/range error, the valid final counter byte, a boundary-crossing range, unrepresentable `offset + len`, and `source_offset + sample_len` overflow/no output writes.
2. **AUD-M5-002 (previously P2):** `fixtures/m5/cenc_8byte_iv.json` is an invented plaintext/key oracle independently generated with Python `cryptography` AES-128-CTR outside this Rust implementation. It records 8-byte IV normalization as `IV || 0000000000000000`. The M5 verifier loads the fixture and checks seven byte ranges, including offsets 3, 15, 16 and 29, with both `decrypt_range` and random `CencReader` seeks. Existing 16-byte-IV coverage remains.
3. **AUD-M5-003 (previously P2):** positive structural tests cover extended-size and size-zero boxes, UUID and extended UUID headers, `meta` FullBox child offsets/sizes/payload, configured source-size cap, and parent-bound rejection.

Implementation/test/fixture paths:
- `crates/core-media/src/lib.rs`
- `crates/parity-cli/src/main.rs`
- `fixtures/m5/cenc_8byte_iv.json`
- append-only evidence in `docs/PARITY_ACCEPTANCE.md`

No new dependencies, real media, service credentials, production DRM keys, or Go source were added. Existing tests, the independent 16-byte oracle, and KEEP contracts remain.

## CI and test result

The code SHA workflow and current PR-head workflow both passed every required step: panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory checks. Each reported the same **197 passed / 0 failed** across the workspace. cargo-deny reported advisories/bans/licenses/sources all `ok`. The current-head job and exact logs were checked live; these are not claims inferred from historical run names.

Initial batch SHA `2e7395508ce27481a72f6b671712acbb4e8926f0` failed only Format. The job log showed rustfmt wrapping/whitespace in the added tests; a formatting-only repair produced code SHA `a9b4f15ba59f7c8f7f3a0887177277fbea5793ce`, and its full exact-SHA CI passed. This failure and repair remain recorded. Local `cargo`, `rustc` and `rustfmt` were unavailable, so no local Rust command is claimed.

## Independent audit instructions

Audit the complete diff from base `e5c99a51d8f09bd0754a489dc82150191d47773b` through code SHA `a9b4f15ba59f7c8f7f3a0887177277fbea5793ce`, plus the current PR/ledger head `25c5b6b3b78c1f58b41c204cf91ddb717b062b7a`. Re-check the live PR HEAD and the two exact SHA CI runs rather than relying on earlier green runs for `4cf596...`, `69d5...`, or the intermediate doc head `05ab...`.

Inspect CENC counter/block semantics and no-partial-mutation behavior; independent 8-byte IV vector arithmetic/provenance and range/seeking; parser header semantics, parent/source limits and nesting; exact `verify-m5` wiring; bounded-memory/no-media-persistence behavior; dependency/license/source gates; all KEEP and allowed-path constraints. Report P0/P1/P2 and evidence without modifying production code. Findings are **not** declared independently closed by this handoff. Keep PR #5 Draft/unmerged, write an independent audit report and Reviewer handoff/state atomically, and transfer control to REVIEWER only after audit.

Carry forward unchanged:
- `PM-CATALOG-017` remains an M6 KEEP.
- `PM-FIXTURE-029` remains pending the global fixture audit.
- `AUD-M0-002` remains a mandatory pre-public-Release source-rights gate.
- Synthetic/offline CI is not live-upstream, production DRM, physical-device, or real-playback evidence.
