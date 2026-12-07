# M5 AUDITOR → DEVELOPER remediation handoff

Date: 2026-12-07  
Work item / failure group: `M5-MEDIA-CENC-RANGE-001`  
Decision: `AUDIT_RETURN_TO_DEVELOPER` (P0=0, P1=1, P2=2)  
Current PR: #5, OPEN / DRAFT  
Branch to reuse: `rotator/m5-media-cenc-range-20261207`  
Base SHA: `e5c99a51d8f09bd0754a489dc82150191d47773b`  
Audited code SHA: `4cf596ab978900fed3a21f717a70a52ef1f5d6a6`  
Audited live PR-head SHA: `69d5a803e12c9eed1d93afb4d376a10db7e6d274`

## Batch required — do not split into sub-PRs/commits

1. **AUD-M5-001 (P1):** make `CencCipher::apply_at` overflow semantics explicit and safe before mutating bytes; cover unrepresentable `offset + bytes.len()`, AES counter exhaustion (including initial counter all-FF and 17-byte input), and `source_offset + sample_len` overflow with regression tests.
2. **AUD-M5-002 (P2):** add an independently generated 8-byte CENC IV vector, verify its exact bytes for non-aligned and cross-block ranges and random `CencReader` Seek, and wire it into `parity-cli verify-m5`. Keep the existing 16-byte oracle.
3. **AUD-M5-003 (P2):** add positive and negative MP4 box parser regressions for valid extended size, size-zero, UUID, `meta` FullBox child offset, metadata source cap, and parent bounds. Assert exact structure/offsets/lengths.

## Preserved gates and required next evidence

- Preserve RU-001, all Go KEEP entries and the existing M0–M4 behavior. Do not change acceptance criteria to fit the implementation.
- Keep all changes on current PR #5 and its existing branch. No replacement branch, extra PR, public Release, live-service claim, or real DRM material.
- Re-check the complete allowed-path diff and dependency license/source policy. Run the complete available local preflight once; the prior environment lacked `cargo`, `rustc`, and `rustfmt`, so do not invent local results.
- Commit the complete remediation batch once; record the new code SHA and current PR HEAD separately, then verify completed/success Rust Fast CI on each exact SHA and inspect job steps/logs. Update the acceptance ledger append-only with code SHA, documentation/head SHA, test/CI evidence and the new audit status.
- Do not approve or merge as DEVELOPER. Hand the complete new candidate to an independent AUDITOR; after that audit, a separate REVIEWER must decide.
- Keep `PM-CATALOG-017` for M6, `PM-FIXTURE-029` as a global fixture-audit gate, and `AUD-M0-002` as a mandatory pre-public-Release rights gate.
