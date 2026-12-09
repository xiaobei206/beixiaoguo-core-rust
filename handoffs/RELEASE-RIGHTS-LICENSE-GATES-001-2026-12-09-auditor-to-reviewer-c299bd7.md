# Independent AUDITOR to REVIEWER handoff — RELEASE-RIGHTS-LICENSE-GATES-001

Recorded UTC: 2026-12-09T08:13:16.471Z

## Exact candidate and live state

Repository: xiaobei206/beixiaoguo-core-rust
main SHA: 8e713ab94963be450059e11098081e382c3ea08a
rotator-state parent before audit: a84f5ee9875b93641eec6b2bb8680cebf159e14e
Active branch: rotator/release-pipeline-gates-20261208
PR #9: OPEN / DRAFT / UNMERGED
PR base SHA: 8e713ab94963be450059e11098081e382c3ea08a
Reviewed PR head SHA: c299bd7f91aedbfe5b50f992cb1ba84b638a0037
Diff: 66 commits ahead, 0 behind; 15 paths; +6,708 / -48
Only open PR: #9. M6/M7/M8 branch refs are historical merged refs; cleanup deferred and is not a gate.

## Independent audit result

P0=0, P1=0, P2=2. Decision: PASS TO INDEPENDENT REVIEWER.

RGL-031, RGL-032, RGL-033 and RGL-034 were re-reviewed and remain CLOSED. RGL-035 is CLOSED on c299bd7f: same pinned SPDX parser/normalizer, invalid non-empty expression rejected with copied LICENSE present, exact Cargo/SPDX identity and PURL binding, checksum binding, package-bound diagnostics, and independent APPROVED rejects unresolved evidence. End-to-end regression tests include positive MIT and owner-accepted-unverified controls.

Full report: audits/RELEASE-RIGHTS-LICENSE-GATES-001-2026-12-09-audit-c299bd7.md

## Exact-head CI and artifacts

All runs have head SHA c299bd7f91aedbfe5b50f992cb1ba84b638a0037 and completed successfully:
- Rust Fast CI PR 48255786925 / job 148137036413.
- Release Core SDK PR 48255786929 / verify 148137037213, Android 148138327788, iOS 148138327814, freeze 148140140692.
- Mobile Bindings PR 48255787044 / Android 148137185143 and iOS 148137185596.
- Release Core SDK branch push 48255778215 / verify 148137006893, Android 148138149254, iOS 148138149217, freeze 148141695888.
PR and non-tag push publish guards were skipped as expected. No publish-only run or actual release was tested.

PR bundle artifact 16260744971 (run 48255786929): 36,569,848 bytes, recomputed SHA256 1c7f7c60155a6669ab48d0791c115706d583213e0a5904dbd82a1b804d55547f.
Push bundle artifact 16261696431 (run 48255778215): 36,569,872 bytes, recomputed SHA256 90eb5320254882d12b0b40d3395914fd6a5f77ff023a211ad4d39d8acbafeec9.
Both outer bundles have 21 unique entries, 20 payload hashes all valid, provenance bound to c299 and the correct run. Inner AAR, XCFramework, SDK-docs, Cargo NOTICE and Android license ZIPs all pass integrity. Cargo: 44 rows / 44 SPDX packages / 40 retained unresolved diagnostics. Android: 182 rows / 128 unresolved; status remains OPEN_PENDING_INDEPENDENT_REVIEW.

## P2 follow-ups

- RGL-036: PR #9 description remains stale (it claims 775f705, 49 commits, 12 paths and earlier CI). Refresh the leading live-status section to c299bd7 and its actual 66-commit / 15-path diff and exact-head evidence.
- RGL-037: GitHub branches endpoint currently reports main protected=false. Protection endpoint itself returned 403. The publish-only validator requires approving review count >=1, dismiss stale reviews, latest-push approval and enforce_admins; it fails closed until the protection policy is configured and verified. This is an external release prerequisite, not a candidate-code bypass.

## Preserved restrictions

Four rights/license gates remain CLOSED / OWNER-ACCEPTED UNVERIFIED, not independent clearance. Android inventory remains OPEN_PENDING_INDEPENDENT_REVIEW. Public release authorization remains false. Do not tag, publish or mark DONE. PR #9 stays DRAFT pending Reviewer decision. Do not open a new branch or PR; no subsequent Milestone is authorized by this handoff.

## Reviewer action

Independently refresh main, rotator-state, branch refs, open PRs, PR #9 full diff/head/base, this report, the exact-head CI jobs/steps, candidate artifacts and retained KEEP/Fixture/parity evidence. Decide whether the PR can be advanced/merged after considering P2 traceability and the external branch-protection prerequisite. No merge, tag, publication or DONE unless every applicable policy gate is independently satisfied. Preserve counters and owner-accepted/unverified dispositions.
