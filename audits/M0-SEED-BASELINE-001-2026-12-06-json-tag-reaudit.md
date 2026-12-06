# M0-SEED-BASELINE-001 — Independent JSON-tag re-audit

- Role: AUDITOR (read-only on `main`; no production or test files changed)
- Milestone / work item / failure group: M0 / `M0-SEED-BASELINE-001` / `M0-BASELINE-AND-SEED`
- Exact implementation code SHA: `dab91c5b333481443a3abc4815652ef610ec1872`
- Exact documentation patch / current `main` HEAD: `3ed165acf4a6e013a5945bf64ca559e91f9c5b3e`
- Previous reviewed documentation baseline: `17c9364f9d90f53e7ecdfcdd99396fd692562c27`
- Pinned Go Core code/test checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`
- Disposition: **AUD-M0-001’s named JSON-tag coverage gap is verified fixed by the current documentation patch. AUD-M0-002 remains an open P2 pre-Release source-rights gate. M0 advancement still requires the independent REVIEWER decision.**

## Exact ref, diff, and CI evidence

GitHub live refs at audit time:
- `main` = `3ed165acf4a6e013a5945bf64ca559e91f9c5b3e`
- `rotator-state` was read at `a47b98ed4c68edebb227abf8a67a9e7be0bc621e` before this report write.

The GitHub compare from `17c9364f9d90f53e7ecdfcdd99396fd692562c27` to `3ed165acf4a6e013a5945bf64ca559e91f9c5b3e` reports exactly two commits and only these changed files:
- `docs/GO_API_INVENTORY.md`
- `docs/PARITY_MATRIX.md`

The inventory commit `2b622b1fa368e8ce526aeead8d6b9f3282896313` expands field-by-field DTO mappings and adds the required third-attempt RCA. The matrix commit `3ed165acf4a6e013a5945bf64ca559e91f9c5b3e` pins corresponding mappings into KEEP rows. No implementation, test, manifest, lockfile, workflow, build-script, or generated binding file changed. No KEEP row was removed, downgraded, or marked DROP.

Comparing the implementation code SHA to the documentation HEAD shows only documentation files across the intervening commits: `docs/GO_API_INVENTORY.md`, `docs/PARITY_ACCEPTANCE.md`, `docs/PARITY_MATRIX.md`, and `docs/SEED_WRITE_CHECK.md`. Therefore the existing code-CI evidence remains correctly attributed to the implementation SHA; this report does **not** claim CI ran on the documentation SHA.

GitHub Actions Rust Fast CI run [47655349891](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47655349891) was re-fetched:
- Exact `head_sha`: `dab91c5b333481443a3abc4815652ef610ec1872`
- Status/conclusion: `completed/success`
- Job `146100404675` (`Format, Clippy, Build, Test and License`): `completed/success`
- Format, Clippy, Build, Test, release-panic/unsafe-policy verification, and dependency license/advisory checks: success.

This validates the M0 workspace/policy anchor only; it does not prove business parity, live-upstream behavior, or physical-device acceptance.

## Source-by-source JSON-tag verification

The following source files were fetched at Go Core checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`. The retrieved Git blob SHAs match the developer’s pinned manifest:

| Source | Blob SHA | Audited declarations |
|---|---|---|
| `danmaku.go` | `754db1369a845a2f4294e4e55a0e1b4624ef9db1` | `Danmaku`, `DanmakuOptions`, `DanmakuPage` |
| `catalog_person.go` | `0d5ded522cf837cdec78c108cc6f761aa7cfed08` | `CatalogPerson`, `CatalogPersonWork`, `CatalogPersonWorksTab`, `CatalogPersonWorksResult`, `CatalogPersonWorksPage` |
| `catalog_rank.go` | `1d9cc55d6ff1fe18b0ff0a21c68251379913e35b` | `CatalogRankGroup`, `CatalogRankItem`, `CatalogRankPage`, `CatalogRankRowsOptions` |
| `catalog_short_rank.go` | `73aac665e1bae5defc942599f56b4b5133ca7ed1` | `CatalogShortRankOptions`, `CatalogRankContent`, `CatalogRankBoard`, `CatalogRankChange`, `CatalogShortRankItem`, `CatalogShortRankResponse`, `CatalogShortRankPage` |
| `playback.go` | `2125500ebe5ee60bd1fbfe813149bcefd169a7e3` | `PlaybackRequest`, `PlaybackStreamCandidate`, `PlaybackCandidate`, `PlaybackStream`, `Playback`, `PlaybackCapabilities`, `PlaybackOptions` |

The exact field names, Go types, JSON tags, and serialization markers in the corrected grouped inventory rows match the pinned declarations. In particular:

- `DanmakuPage`: `Items []Danmaku json:"items"`; `Cursor string json:"cursor,omitempty"`; `HasMore bool json:"has_more"`; `StartMS int64 json:"start_ms"`; `EndMS int64 json:"end_ms"`; `Total int64 json:"total,omitempty"`.
- `CatalogPersonWorksResult`: `Items []CatalogPersonWork json:"items"`; `HasMore bool json:"has_more"`; `NextCursor string json:"-"`. `CatalogPersonWorksPage`: `Items []CatalogPersonWork json:"items"`; `HasMore bool json:"has_more"`; `Cursor string json:"cursor,omitempty"`. `CatalogPersonWorksTab.Tab/Sub` are both `int` with `json:"tab"` / `json:"sub"`.
- `CatalogRankPage`: `Items []CatalogRankItem json:"items"`; `HasMore bool json:"has_more"`; `NextOffset int json:"next_offset,omitempty"`. `CatalogRankRowsOptions.CellID/Offset` have no JSON tags, as the source confirms.
- `CatalogShortRankResponse`: `Contents json:"contents"`, `Items json:"items"`, `NextOffset json:"-"`, `HasMore json:"has_more"`, `SessionID json:"-"`, and `Version json:"version,omitempty"`, with source-matching types. `CatalogShortRankPage` has `Contents json:"contents"`, `Content json:"content"`, `Board json:"board"`, `Version json:"version,omitempty"`, `Items json:"items"`, `HasMore json:"has_more"`, and `Cursor json:"cursor,omitempty"`, with source-matching types.
- `PlaybackStreamCandidate`: all 14 fields and tags match, including required `Protected bool json:"protected"` (not omittable) and `KeyMaterial PlaybackKeyMaterial json:"-"`. `PlaybackCandidate`: all 8 fields and tags match, including `FallbackAPI string json:"-"`. `PlaybackStream`: all 13 exported fields and tags match; its `keyMaterial PlaybackKeyMaterial` member is unexported and has no JSON tag in source, and the inventory states both facts.
- The other types grouped in the same five inventory rows were also checked, not inferred from sibling DTOs: their fields/types/tags are explicitly described, and no-tag fields are marked as such where relevant (`PlaybackRequest`, `PlaybackCapabilities`, `PlaybackOptions`, `CatalogRankRowsOptions`, and `CatalogShortRankOptions`).

The corrected `docs/GO_API_INVENTORY.md` is blob `58e26b15fdb83646de5e5ec8e93308cdef5e3dfc`. The current `docs/PARITY_MATRIX.md` is blob `4f6c53663be14783db4a6b817b907e7a9d887051`. Corresponding KEEP rows retain and explicitly pin the relevant mappings:
- `PM-CATALOG-013` — `CatalogRankPage`
- `PM-CATALOG-014` — `CatalogShortRankResponse` and `CatalogShortRankPage`
- `PM-CATALOG-020` — person-work tab/result/page contracts
- `PM-DANMAKU-022` — `DanmakuPage`
- `PM-PLAYBACK-023` and `PM-PLAYBACK-024` — stream/candidate serialization and secret exclusions
- `PM-PLAYBACK-030` — `PlaybackSelection.DeriveContentKey` and `PlaybackDerivedKey.Hex/Version`, including synthetic-only key tests and redaction requirements.

No remaining shorthand was found in these relevant grouped inventory rows that obscures the nine named DTOs’ concrete field/tag mappings. The third-attempt RCA in inventory §9 correctly records the prior gap, why earlier attempts were insufficient, the non-repeating corrective strategy, and the source checkpoint/blob evidence. This independent re-audit reproduced the stated fields against source rather than accepting the developer’s proposed statement.

## Findings and release gate

### AUD-M0-001 — P1 — named exported DTO JSON-tag coverage
**Disposition: VERIFIED FIXED at documentation SHA `3ed165acf4a6e013a5945bf64ca559e91f9c5b3e`, pending independent REVIEWER confirmation.** All nine named DTOs and all fields in their relevant grouped rows match the pinned Go source. The associated KEEP rows preserve rather than weaken the contracts. No new P0/P1 finding was identified within this scoped re-audit.

### AUD-M0-002 — P2 — source-rights status not established
**Disposition: KEEP OPEN as a pre-Release gate.** The captured Go Core baseline does not establish a license/permission to copy its implementation or tests. The current Rust documentation changes copy no Go implementation, tests, or fixtures. Do not copy them unless rights are established; if unresolved at Release, transition to `BLOCKED_ON_RIGHTS`.

## Summary

| Severity | Open count | IDs |
|---|---:|---|
| P0 | 0 | — |
| P1 | 0 | — |
| P2 | 1 | AUD-M0-002 |

This report is an AUDITOR conclusion only. The REVIEWER must independently verify the live refs, exact diff, this report, and applicable CI before deciding whether M0 may advance. No Release is authorized by this audit.
