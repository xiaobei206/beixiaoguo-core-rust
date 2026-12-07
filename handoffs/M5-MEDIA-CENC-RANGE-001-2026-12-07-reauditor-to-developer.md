# M5 AUDITOR → DEVELOPER handoff — verifier coverage finding

Date: 2026-12-07  
Work item / failure group: M5-MEDIA-CENC-RANGE-001  
Decision: AUDIT_RETURN_TO_DEVELOPER (P0=0, P1=0, P2=1)  
Keep branch: rotator/m5-media-cenc-range-20261207  
Keep PR #5: OPEN / DRAFT / unmerged  
Base: e5c99a51d8f09bd0754a489dc82150191d47773b  
Current code SHA: a9b4f15ba59f7c8f7f3a0887177277fbea5793ce  
Current PR/ledger HEAD: 25c5b6b3b78c1f58b41c204cf91ddb717b062b7a

## Rechecked exact-SHA evidence

- Code CI: Rust Fast CI #47802671448 / job 146572493769, exact head a9b4f15ba59f7c8f7f3a0887177277fbea5793ce, completed/success.
- Current PR-head CI: Rust Fast CI #47803595461 / job 146575650917, exact head 25c5b6b3b78c1f58b41c204cf91ddb717b062b7a, completed/success.
- Both runs passed panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory; each recorded 197 passed / 0 failed.
- Prior AUD-M5-001/002/003 are fixed on the current code candidate. Independent Python cryptography AES-128-CTR recomputation exactly matched the 143-byte 16-byte-IV and 108-byte 8-byte-IV synthetic ciphertexts.

## One batched remediation

AUD-M5-004 (P2): Strengthen crates/parity-cli/src/main.rs so verify-m5 cannot succeed with empty/incomplete Fixture coverage. Current test_ranges arrays are only type-checked; empty arrays skip range and random-seek verification. The expected MP4 structural arrays can also be empty and weaken the parser check.

Require non-empty plaintext/ciphertext and boxes, non-empty expected structure assertions, and explicit range coverage (full sample, non-aligned offset, AES block boundary crossing); retain all seven 8-byte-IV points and add negative regression proving empty/missing/undersized ranges fail. Keep existing assertions. Treat this as one M5 batch, no sub-PR or incremental remote commits. Perform all available preflight honestly; local Rust toolchain was not available in the current audit environment. Submit one candidate and verify exact code-SHA and exact PR-head CI, then return to independent AUDITOR. Developer must not self-audit, approve or merge.

## Separate open acceptance gate

Live docs/PARITY_MATRIX.md continues to mark RU-001 PLANNED. That path is outside current M5 allowed_paths/shared_write_allowlist. Do not edit it or broaden authorization. Do not call M5 fully accepted or merge-ready until an authorized matrix update or explicitly approved equivalent resolution is recorded.

Preserve PM-CATALOG-017 as M6 KEEP, PM-FIXTURE-029 as the global fixture audit gate, and AUD-M0-002 as mandatory before public Release. CI is offline/synthetic evidence only, not live-upstream, production DRM, physical-device or actual playback proof.
