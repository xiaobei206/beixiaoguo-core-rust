# Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001 — 7c455aa

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role checkpoint: DEVELOPER; current candidate committed; exact-SHA CI has started but remains in progress. This is not an AUDITOR handoff.
- Timestamp: 2026-12-08T22:52:00Z
- Main/base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Active branch: `rotator/release-pipeline-gates-20261208`
- PR #9: OPEN / DRAFT / unmerged, base `main`
- Exact current candidate: `7c455aa750d55b6a0a2a3015892d30716c5a45d6`
- Compare: 37 commits ahead, 0 behind; 8 paths. No additional PR/branch created.
- Updated code blob SHAs:
  - `bindings/scripts/collect-gradle-license-inventory.py`: `c13a1aa56df47d9570aabcc0bc92dae38f35fb7d`
  - `bindings/scripts/test-gradle-license-inventory.py`: `99ccafe08eac0c40ec72e456ac6b70e4050d8b63`
  - Retained workflow path `.github/workflows/release.yml`: `6daced485023a0609a4dd11f136376f533b6b15e`
  - Retained rights inventory `docs/RELEASE_RIGHTS_INVENTORY.md`: `8f18290c4c5e4b52f0c6f27839a5d04f21cc1580`

## Batch implementation

- RGL-017 remains closed by the earlier independent Auditor and retained: 128 MiB per archive, 512 MiB per component, ZIP central-directory preflight, 4,096 member ceiling.
- RGL-018: `archive.read(info)` replaced with bounded `archive.open(info, "r")` chunked reads. Each requested chunk is <=64 KiB; actual decompressed output is capped at 512 KiB + 1 byte; actual streamed size must match the declared size; reading through EOF checks CRC. Declared zero-sized entries are read and verified instead of skipped before opening.
- RGL-019: unreadable candidate LICENSE/NOTICE members generate bounded omission detail, set incomplete/truncated status, and stop that archive's candidate scan. Alongside the ZIP/OS/key/runtime/value/EOF cases, codec errors `zlib.error` and `lzma.LZMAError` are now explicitly caught and classified so corrupted DEFLATE/LZMA inputs do not abort before recording unresolved evidence.
- RGL-020: removed unbounded `sorted(version_dir.rglob(...))` archive-path materialization. Deterministic depth-first traversal sorts bounded per-directory listings; global cache entries cap at 16,384 and archive paths cap at 256/component. Enumeration/cap errors fail closed.
- Regression tests currently include forged zero-size metadata on an 8 MiB compressed member, valid LICENSE plus encrypted NOTICE, cap overflow with empty archive files, and a corrupted DEFLATE LICENSE member that must be recorded unresolved. Previous per-file 512 KiB, aggregate 2 MiB, 24-file, and 16 diagnostic-sample limits remain.

## RCA and counter handling

- Superseded SHA `62c357b8bbc965ed43483182c136ca78e4e62cb3` had same-root Gradle collector failure at step 22 in Release PR run `48178082403` / job `147873368875` and Release push run `48178071098` / job `147873334481`. Both logs identify over-escaped ZIP signature byte literals in the fixture offset search, causing local-header offsets of -1 / no central offsets.
- Recovery switched fixture strategy to parsed ZIP structures: `ZipInfo.header_offset`, `ZipFile.start_dir`, and central-directory entry lengths. This strategy remains in the current tests. Two workflow manifestations are counted as one engineering root attempt; it was not an infrastructure failure.
- The prior candidate `639f642cea9a6720233ab85fce6c5bc8565f4110` had most CI green, including Rust Fast CI, Release PR/push verification, Release push AAR+XCFramework and freeze/bundle validation; Mobile Bindings Android passed. Mobile Bindings iOS smoke and Release PR platform build were not yet complete when static review discovered that corrupt DEFLATE/LZMA errors also needed explicit classification. That refinement produced the new candidate `7c455aa750d55b6a0a2a3015892d30716c5a45d6`; all old SHA runs/artifacts are superseded and cannot satisfy current exact-head CI.
- Counters preserved: `root_attempt_count=218`, `strategy_switch_count=36`, `infra_failure_count=3`, `same_root_failure_streak=0`. No current candidate failure or infrastructure fault has been observed. The codec-error refinement was a proactive static-review extension, not a CI failure; no additional counter increment was inferred.

## Exact-head CI — new candidate `7c455aa750d55b6a0a2a3015892d30716c5a45d6`

Every current run below was returned by GitHub with exact `head_sha=7c455aa750d55b6a0a2a3015892d30716c5a45d6`:

- Rust Fast CI PR run `48180736801`, job `147882680264`: in progress at last check.
- Release Core SDK PR run `48180736837`, verify job `147882680418`: in progress; publish-only job `147882682975` skipped by PR guard.
- Mobile Bindings CI PR run `48180736866`: pending at last check; no jobs were assigned yet.
- Release Core SDK push run `48180728513`, verify job `147882653410`: in progress; publish-only job `147882655771` skipped by non-tag guard.
- No failed job/step has been observed on this new SHA at checkpoint time. All four workflows and their final jobs/steps must be checked again before passing to AUDITOR.
- The prior exact-SHA 639f candidate's workflow-validated bundle was artifact `16226925591`, size 36,570,381 bytes, digest `sha256:20539b8922f927607c5b06f3f9660407f39f3a1671c4456bec30d74ddc4c1eec`; it binds to old SHA 639f only and is not the current candidate artifact. The previous freeze job validated SHA256SUMS for 20 release payloads, but does not transfer as current-SHA CI.

## Audit and external authorization status

- Previous Auditor report blob `f50aecdd088ac4da1b35143244445e3954e3cf47` covers only `0d3293be122bae6d8369cc3aa294f97ee35ea8a1`; it is not a review of `7c455aa750d55b6a0a2a3015892d30716c5a45d6`.
- A fresh independent Auditor review of exact final SHA `7c455aa750d55b6a0a2a3015892d30716c5a45d6` is required only after all current-SHA CI jobs pass. No self-audit/approval/merge is claimed.
- Four canonical external gates remain OPEN: `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, and `NOTICE_ATTRIBUTION_GATE`. Retained RGL-001 (upstream source redistribution), RGL-002 (fixture provenance), and RGL-004 (build-tool licensing/NOTICE) remain open.
- Main still has no `docs/RELEASE_RIGHTS_APPROVAL.md` or `docs/RELEASE_LICENSE_DISPOSITION.json`. No merge, tag, public release, publication or DONE authorization. PR #9 stays DRAFT.
- Retired merged M6/M7/M8 refs are `CLEANUP_DEFERRED`, not a gate. Local Rust/Cargo/Gradle/Xcode execution unavailable; no local tool results are claimed. No background worker was started.

## Next task

Next invocation remains DEVELOPER: check current exact-head run IDs `48180736801`, `48180736837`, `48180736866`, `48180728513`; collect all final job/step conclusions and relevant logs; verify build artifacts only against this exact SHA. If any current-head failure appears, gather every failing step/log, fix in one batch on the same branch/PR, and rerun exact-head CI. If every required current-head CI/build/freeze job succeeds, write the final Developer checkpoint with `next_role: AUDITOR` and hand off this exact SHA for independent review. Do not merge, publish or tag.
