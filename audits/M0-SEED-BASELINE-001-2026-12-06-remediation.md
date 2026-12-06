# M0-SEED-BASELINE-001 — Independent AUDITOR Remediation Report

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Role: AUDITOR (read-only; no main production or test files changed)
- Milestone / work item / failure group: M0 / `M0-SEED-BASELINE-001` / `M0-BASELINE-AND-SEED`
- Audited implementation code SHA: `dab91c5b333481443a3abc4815652ef610ec1872`
- Audited documentation patch / main HEAD: `17c9364f9d90f53e7ecdfcdd99396fd692562c27`
- Go Core source/test checkpoint: `b4e4685d1f41246b2d418c68322853c4b88a3541`
- Audit disposition: **M0 exit is not supported. AUD-M0-001 remains P1/open because exact JSON-tag mapping is incomplete. AUD-M0-002 remains an open P2 pre-Release source-rights gate.**
- P0: 0; P1: 1; P2: 1.

## 1. Exact SHA and diff verification

GitHub branch refs were read live:
- `main` -> `17c9364f9d90f53e7ecdfcdd99396fd692562c27`
- `rotator-state` -> `6fc8d4f73c51e4ef80f4612c0373aea71627e56a`

The exact diff from previous developer-reviewed main `25a2664a5efd5e043c77e5bb919ee7946e482a3f` to the current documentation patch `17c9364f9d90f53e7ecdfcdd99396fd692562c27` is two commits, affecting only:
- `docs/GO_API_INVENTORY.md` (new)
- `docs/PARITY_MATRIX.md` (modified)

The diff from audited implementation code SHA `dab91c5b333481443a3abc4815652ef610ec1872` to current main is four commits, with changes only to:
- `docs/GO_API_INVENTORY.md`
- `docs/PARITY_ACCEPTANCE.md`
- `docs/PARITY_MATRIX.md`
- `docs/SEED_WRITE_CHECK.md`

No source code, test, Cargo manifest/lock, workflow or build-script changes occurred after the audited code SHA. Consequently, existing code CI remains evidence for `dab91c5...` only, not a newly-run CI result on the documentation SHA `17c9364...`.

## 2. CI evidence

Rust Fast CI run [47655349891](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47655349891):
- workflow: Rust Fast CI
- exact `head_sha`: `dab91c5b333481443a3abc4815652ef610ec1872`
- status/conclusion: completed/success
- job `146100404675`: completed/success
- Format, Clippy, Build, Test, and dependency license/advisory checks: success.

This validates the M0 workspace/policy anchor only. It does not establish business parity and was not run against the later docs-only patch.

The pinned Go Core checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541` reports completed/success check runs for Go 1.26.x, Go 1.27.x, Android AAR (armv7 + arm64), iOS XCFramework (device + simulator), and uploaded Android/iOS artifact re-verification. These are source-baseline checks, not Rust compatibility proof.

## 3. Remediation coverage that is now present

The pinned Go Core tree response has tree SHA `b4e4685d1f41246b2d418c68322853c4b88a3541`, `truncated=false`, and 233 tree entries. It contains 118 Go files: 62 non-test Go implementation files and 56 test files. The inventory declares a narrower public-symbol scan scope of 44 non-test files: root-package files plus `bindings/mobile/client.go`; internal-package declarations and tests are not mislabeled as public root APIs or reusable materials.

Within that stated scope, I checked the inventory's source-file manifest, exported type/function/method names and the listed concrete V103 request-builder/response-parser groups against the pinned source. The inventory now explicitly maps:
- `PlaybackKeyMaterial`, `NewPlaybackKeyMaterial`, `IsZero`, `Encoded`;
- `PlaybackSelection.KeyMaterial`, `PlaybackSelection.DeriveContentKey`;
- `PlaybackDerivedKey.Hex` / `Version` and redacted formatting;
- V103 device registration, heartbeat, activation builders and registration response parsing;
- the V103 catalog builder/parser groups and mobile façade methods;
- source files with no exported root-package declaration.

The four additional private implementation files checked directly at the pin—`device_recovery.go`, `passport_identity.go`, `playback_identity.go` and `v103_device_rejection.go`—contain no top-level exported declarations. The manifest also correctly treats `catalog_v103_fallback.go` and `catalog_v103_search_preflight.go` as having no exported declarations. Existing matrix KEEP IDs remain present, and `PM-PLAYBACK-030` now explicitly owns `DeriveContentKey`, `Hex` and `Version`. This closes the specific *name/ownership omission* previously identified for the derived-key API; it does not close AUD-M0-001 overall.

## 4. Finding AUD-M0-001 — P1 — Exact JSON field-tag mapping is still incomplete

### Evidence

The inventory's section 2 introduction says its field lists enumerate exported fields and that exact JSON key spelling, type, `omitempty`, and `json:"-"` behavior are KEEP. However, several grouped rows give only field names or slash-separated lists, rather than the actual tag for every field of every named type. This fails the inventory's own acceptance standard and leaves externally visible serialization differences difficult to detect before implementation.

Concrete reproductions at Go Core checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`:

1. **Danmaku pagination** — `danmaku.go:55–61`, `DanmakuPage` declares `Items json:"items"`, `Cursor json:"cursor,omitempty"`, `HasMore json:"has_more"`, `StartMS json:"start_ms"`, `EndMS json:"end_ms"`, and `Total json:"total,omitempty"`. The inventory row names `Items` but does not map it as `Items:items`.

2. **Person-work pagination** — `catalog_person.go:52–63`: `CatalogPersonWorksResult.Items` is `json:"items"`, `HasMore` is `json:"has_more"`, and `NextCursor` is `json:"-"`; `CatalogPersonWorksPage.Items` and `HasMore` likewise use `items` and `has_more`, while `Cursor` is `cursor,omitempty`. The inventory mentions `NextCursor`'s exclusion but leaves the exact `Items`/`HasMore` mappings implicit.

3. **Classic rank pagination** — `catalog_rank.go:36–42`, `CatalogRankPage` uses `Items:items`, `HasMore:has_more`, and `NextOffset:next_offset,omitempty`. The inventory spells out only `NextOffset:next_offset,omitempty` and says `Items/HasMore` without their exact tags.

4. **Short-rank response and page** — `catalog_short_rank.go` declarations of `CatalogShortRankResponse` and `CatalogShortRankPage`: both expose `Contents:contents`, `Items:items`, and `HasMore:has_more`; the response also has `NextOffset:json:"-"`, `SessionID:json:"-"` and `Version:version,omitempty`; the page has `Content:content`, `Board:board`, `Version:version,omitempty`, and `Cursor:cursor,omitempty`. The inventory row uses `Contents/Items` and unqualified `HasMore`, leaving exact tags incomplete for these two distinct types.

5. **Playback stream candidate** — `playback.go:143–156`, `PlaybackStreamCandidate` has `Definition:definition,omitempty`, `Quality:quality,omitempty`, `Codec:codec,omitempty`, `Width:width,omitempty`, `Height:height,omitempty`, `Bitrate:bitrate,omitempty`, `Size:size,omitempty`, `URL:url,omitempty`, `BackupURL:backup_url,omitempty`, `HLS:hls,omitempty`, `DASH:dash,omitempty`, `Protected:protected`, `Encryption:encryption,omitempty`, and `KeyMaterial:json:"-"`. The inventory names most of these fields but does not enumerate their exact key/omitempty tags.

6. **Playback candidate** — `playback.go:169–180`, `PlaybackCandidate` uses `EpisodeID:episode_id,omitempty`, `VideoID:video_id,omitempty`, `MediaType:media_type,omitempty`, `DurationSeconds:duration_seconds,omitempty`, `ExpiresAt:expires_at,omitempty`, `AudioURL:audio_url,omitempty`, `FallbackAPI:json:"-"`, and `Streams:streams,omitempty`. The inventory lists these fields in a grouped row but does not give a complete candidate-specific field/tag mapping.

7. **Playback stream** — `playback.go:186–202`, `PlaybackStream` has explicit tags for `Definition`, `Quality`, `Codec`, `Width`, `Height`, `Bitrate`, `Size`, `URL`, `BackupURL`, `HLS`, `DASH`, `Protected`, and `Encryption` (same spellings and optionality as the candidate's corresponding public fields). The inventory only says it “mirrors public stream fields,” which is not a per-type tag inventory.

These examples are not a claim that all other rows have errors; they are sufficient, source-verifiable counterexamples to the stated exact-tag completeness criterion.

### Impact

M1 DTOs and later RPC/mobile surfaces can accidentally emit the wrong key, omit a required field, or expose a field that the Go contract omits. Tests generated from the current summary could repeat the same omissions and falsely indicate parity.

### Required remediation

Keep the same M0 work item, failure group and all KEEP classifications. In a documentation-only developer patch:
- enumerate the exact `FieldName:json_key` for every tagged exported field in each listed type, including exact `omitempty` and `json:"-"` semantics;
- do not use a tag entry from one type as implicit coverage for a similarly named field in another type;
- explicitly record the omitted/non-serialized fields as `json:"-"`;
- retain the complete method/signature inventory, V103 builder/parser mapping and `PM-PLAYBACK-030`;
- independently recheck changed inventory/matrix blob SHA and the precise diff afterwards.

No code or test changes are authorized by this finding. The current AUDITOR does not modify main or remedy the finding directly.

## 5. Finding AUD-M0-002 — P2 — Source-rights gate remains open

The prior independent report established that the pinned Go Core root tree did not provide an established license/permission for copying implementation, tests or upstream fixtures. The current documentation patch does not add copied Go implementation or tests, and this audit did not read lvguo-core source. Retain the strict no-copy rule and keep AUD-M0-002 as a pre-Release gate. Before public Release, independently establish the necessary source rights and dependency/NOTICE obligations; if rights remain unresolved, transition to `BLOCKED_ON_RIGHTS`. MIT-only metadata does not itself grant third-party rights.

## 6. Conclusion and handoff

- `AUD-M0-001`: **P1 OPEN**. API-name/source mapping and explicit derived-key ownership materially improved, but exact JSON field-tag coverage still fails the inventory's declared standard.
- `AUD-M0-002`: **P2 OPEN, pre-Release rights gate**.
- M0: **not approved to advance**. No P0 found. No production/test code was changed by this Auditor.
- Next role: **REVIEWER**. Independently verify this report, exact refs/diff and exact-SHA CI. If the P1 is confirmed, return the same work item/failure group to DEVELOPER for the documentation-only correction; preserve the existing failure counters and KEEP items. Do not mark M0 complete or start M1 until the full audit and independent Reviewer decision pass.
