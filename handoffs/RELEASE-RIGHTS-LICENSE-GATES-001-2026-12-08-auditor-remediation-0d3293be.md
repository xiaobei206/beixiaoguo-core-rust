# Developer Handoff — RELEASE-RIGHTS-LICENSE-GATES-001

- From: independent AUDITOR
- To: DEVELOPER
- Handoff time (UTC): 2026-12-08T22:31:00Z
- Work item / failure group: RELEASE-RIGHTS-LICENSE-GATES-001
- Current candidate SHA: 0d3293be122bae6d8369cc3aa294f97ee35ea8a1
- Existing branch: rotator/release-pipeline-gates-20261208
- Existing PR: #9 (OPEN / DRAFT / unmerged; base main at 8e713ab94963be450059e11098081e382c3ea08a)
- Audit report: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-08-audit-0d3293be.md
- Required action: one remediation batch on the existing branch and PR; no new branch, internal slice or stacked PR.

## Required remediation batch

1. RGL-018 P1 — Do not use ZipFile.read(info) for untrusted license/NOTICE members. It can decompress far beyond the declared ZipInfo.file_size before that value is applied as an output slice. Read in bounded chunks, enforce actual output bytes at MAX_LICENSE_FILE_BYTES + 1, and verify actual size/CRC. Add a forged-small-uncompressed-size compressed-member regression that proves the decompression/output budget cannot be bypassed.
2. RGL-019 P1 — Do not silently continue on RuntimeError / ValueError (including encrypted or unsupported-compression members). Record a bounded omission diagnostic, mark the archive/component scan incomplete, and ensure the component remains unresolved even when another LICENSE file was copied. Add a fixture with one readable LICENSE and one unreadable NOTICE.
3. RGL-020 P2 — Add a per-component cached archive-file-count/scan cap. Avoid building and sorting an unbounded list of archive paths. Hitting this cap must stop the scan and produce an explicit truncated/unresolved result. Add an over-cap fixture with empty or invalid .jar paths.

## Preserve and re-verify

- Keep the RGL-017 fix: 128 MiB per archive, 512 MiB per component, 4,096 ZIP members, raw central-directory preflight, conservative stop behavior and explicit incomplete status.
- Keep 512 KiB per-file, 2 MiB total license text, 24 copied files, 16 diagnostic samples plus bounded summary, path traversal rejection and stable producer/validator review keys.
- Do not suppress or downgrade P1/P2 findings by loosening the scanner caps, skipping tests, or treating a truncated/unreadable item as reviewed.
- Rerun the complete available exact-head checks: cargo fmt, clippy, build, test, M1-M8 parity, cargo-deny, header/ABI verification, package generator tests, Gradle collector tests, release-authorization tests, Android AAR + emulator/minified smoke, iOS 15 XCFramework + simulator smoke, and immutable candidate bundle assembly. Do not claim local Rust/Gradle/Xcode tests if the local toolchain is unavailable.
- Update the existing Developer handoff and PR body with exact new SHA, all run/job/step conclusions and artifact digest. Then hand the exact new SHA to an independent Auditor.
- Do not self-audit or merge. Keep PR #9 DRAFT; external rights, fixture, toolchain-license and NOTICE gates remain OPEN. No approval/disposition file, tag, Release or public SDK asset is authorized by this handoff.

## Current exact-SHA evidence (candidate under audit)

- Rust Fast CI PR run 48172629356 — success.
- Mobile Bindings CI PR run 48172629310 — Android 147854477637 and iOS 147854476992 success.
- Release Core SDK PR run 48172629169 — verify 147854287312, Android 147855915053, iOS 147855915036, freeze 147864429547 success.
- Release Core SDK push run 48172612466 — verify 147854225729, Android 147855793938, iOS 147855794045, freeze 147858137229 success.
- Primary artifact 16224097076 from PR run 48172629169; digest sha256:c5909ab6164f46349f16b3df319ee16d81c1d351babd856ef2dabe6bd3f6f92c. It is non-publishing PR evidence, not a main workflow_dispatch release bundle.

No local background work is running. The next action is this handoff's Developer remediation batch.
