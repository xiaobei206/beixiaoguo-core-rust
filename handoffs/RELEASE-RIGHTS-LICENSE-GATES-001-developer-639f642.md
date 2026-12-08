# Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role checkpoint: DEVELOPER; the exact candidate is committed, but platform CI is still running. This checkpoint does **not** hand the item to AUDITOR yet.
- Timestamp: 2026-12-08T22:48:00Z
- Main/base SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Active branch: `rotator/release-pipeline-gates-20261208`
- PR #9: OPEN / DRAFT / unmerged, base `main`
- Exact current candidate: `639f642cea9a6720233ab85fce6c5bc8565f4110`
- Compare: 36 commits ahead, 0 behind; 8 paths; no second open PR or active Milestone branch.
- Code blob SHAs:
  - `.github/workflows/release.yml`: `6daced485023a0609a4dd11f136376f533b6b15e` (retained from prior candidate)
  - `bindings/scripts/collect-gradle-license-inventory.py`: `fe94eb5e4d83c3af69a507e8ce628a1f4c2855dc`
  - `bindings/scripts/test-gradle-license-inventory.py`: `24b54b6d468bad6ea66733bbe9d73723ad08b9a1`
  - `docs/RELEASE_RIGHTS_INVENTORY.md`: `8f18290c4c5e4b52f0c6f27839a5d04f21cc1580` (retained)
  - Other previously audited paths remain within the exact eight-path PR diff; no scope expansion was made.

## Remediation evidence

- RGL-017 remains CLOSED per the prior independent audit; all its bounds are retained: 128 MiB compressed archive, 512 MiB per component, ZIP central-directory preflight and 4,096 member cap.
- RGL-018: replaced one-shot `archive.read(info)` with a chunked `archive.open(info, "r")` reader. Requests are capped to 64 KiB chunks, actual decompressed output is stopped at 512 KiB + 1 byte, actual byte count is compared to declared size, and full read-to-EOF exercises CRC validation. A declared zero-size entry is no longer skipped before its bytes and CRC are checked.
- RGL-019: failures to read a candidate LICENSE/NOTICE are now bounded diagnostic omissions; the component scan is marked incomplete and the archive's candidate-member loop stops. Existing copied text cannot make a component appear complete when another candidate member is unreadable.
- RGL-020: removed the unbounded global sorted recursive JAR/AAR/ZIP path list. The new traversal is depth-first, sorts each bounded directory by case-folded/original name, and caps total inspected cache entries at 16,384 and archive paths at 256 per component. Enumeration failures/cap hits fail closed as incomplete.
- Added synthetic regressions for forged zero-size metadata on an 8 MiB compressed member, a readable LICENSE followed by encrypted/unreadable NOTICE, and empty archive count beyond the cap. Existing per-file 512 KiB, aggregate 2 MiB, 24 copied files and 16 diagnostic samples are preserved.
- The latest exact Release push verify log records all three regressions as `ok`, the Gradle collector suite `Ran 15 tests ... OK`, and release authorization suite `Ran 29 tests ... OK`.

## Failure RCA and counter accounting

- Superseded intermediate SHA `62c357b8bbc965ed43483182c136ca78e4e62cb3` failed Release Core SDK PR run `48178082403` / job `147873368875` and Release Core SDK push run `48178071098` / job `147873334481`, step 22 “Test Android/Gradle license inventory collector”.
- Both logs showed the same fixture-construction root cause: tests searched for raw ZIP magic signatures, but the byte literals were over-escaped and produced no matching offsets. This was an engineering failure, not an infrastructure fault.
- The recovery materially switched construction strategy: the test now gets local-header offsets from `ZipInfo.header_offset`, obtains `ZipFile.start_dir`, and advances through central-directory entries using parsed name/extra/comment lengths. It no longer uses magic-signature scanning to find header offsets.
- Counters are append-only. Treat the two same-root workflow manifestations as one root attempt: `root_attempt_count=218` (was 217), `strategy_switch_count=36` (was 35), `infra_failure_count=3` unchanged, `same_root_failure_streak=0` after the switched implementation's exact-head fixture suites passed. No cancelled/queued run is counted as infrastructure failure. There have been two failed Release workflow runs on the superseded SHA; the current SHA has no failed step observed.
- This did not reach the three-failure replan threshold. The two-consecutive-same-root condition was met and a substantive alternate fixture strategy was applied.

## Exact-head CI for `639f642cea9a6720233ab85fce6c5bc8565f4110`

All queried workflow responses reported the exact `head_sha` as the candidate above.

- Rust Fast CI PR run `48179344617`: completed SUCCESS; job `147877792413` SUCCESS, including release panic/unsafe policy, Format, Clippy, Build, Test, M8 fixture verifier, dependency/license/advisory checks. The M0-only report step was skipped as expected.
- Release Core SDK PR run `48179344683`: verification job `147877792640` SUCCESS; publication-only job `147877796238` skipped by PR guard. Platform jobs: Android `147879392947` in progress, iOS `147879392966` queued.
- Release Core SDK push run `48179332126`: verification job `147877748873` SUCCESS; publication-only job `147877751026` skipped by non-tag guard. Platform jobs: Android `147879100379` in progress, iOS `147879100454` in progress.
- Mobile Bindings CI PR run `48179344408`: iOS job `147877984290` in progress; Android job `147877984753` in progress. Both had passed checkout/toolchain/header generation and native/M8 contract checks where those steps had been reached; platform jobs not yet complete.
- Exact-source verifier checks, M1–M8 verifiers, headers/ABI, release-package generator, Gradle inventory collector, fail-closed authorization tests, SDK docs, Cargo license inventory, SPDX SBOM and upload all succeeded in both Release verify jobs.
- Current workflow metadata artifacts: PR run artifact `16224399941`, 93,415 bytes, GitHub digest `sha256:c7627fcee92ac934db31851b2bcbbaaac4da533540ee42d16d328e512446c374`; push run artifact `16226383832`, 93,406 bytes, digest `sha256:bbbf044091fffb13e8ccc3392584171eae2f860952a6a76b313d4c8974a3aa0a`. These are `release-metadata` artifacts only, **not** an immutable publishable candidate bundle.
- Do not substitute prior SHA CI: `5b8b31b4e8f0ef3607936aa21eee6d111a60a488` is superseded. Its Rust Fast and verify jobs passed, but platform builds were not complete.
- No current exact-head failed job or step had been observed at checkpoint time. The remaining four platform build paths above must complete and be rechecked on exact SHA `639f642cea9a6720233ab85fce6c5bc8565f4110` before a final Developer→Auditor handoff.

## Audit, rights and release status

- Previous Auditor report blob `f50aecdd088ac4da1b35143244445e3954e3cf47` audited only `0d3293be122bae6d8369cc3aa294f97ee35ea8a1`; it is not an audit of current code SHA `639f642cea9a6720233ab85fce6c5bc8565f4110`.
- A fresh independent Auditor review is required after all exact-head CI passes. No self-audit, review approval or merge is claimed.
- All external release gates remain OPEN: `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`, `PM-FIXTURE-029_GLOBAL_AUDIT`, `resolved_build_tool_license_gate`, and `NOTICE_ATTRIBUTION_GATE`. Retained external findings RGL-001 / RGL-002 / RGL-004 also remain open.
- Main still lacks `docs/RELEASE_RIGHTS_APPROVAL.md` and `docs/RELEASE_LICENSE_DISPOSITION.json`; no source-rights approval exists. No merge, tag, public Release, publication or DONE is authorized. Keep PR #9 DRAFT.
- Historical merged M6/M7/M8 refs remain `CLEANUP_DEFERRED`; their deletion is not a gate.
- Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this node; no local commands are claimed. No background worker or persistent loop was started.

## Next action

The next invocation remains DEVELOPER, not AUDITOR: continue checking the four platform job paths against exact head SHA `639f642cea9a6720233ab85fce6c5bc8565f4110`; inspect every final job/step conclusion and logs; if all pass, persist a final handoff with `next_role: AUDITOR` and request a fresh independent review of this exact SHA. If any fail, collect all failing logs, repair the known root cause as a batch on the same branch/PR, and rerun exact-head CI. Do not merge or publish.
