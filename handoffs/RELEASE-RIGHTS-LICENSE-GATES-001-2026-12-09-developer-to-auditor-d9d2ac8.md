# Developer-to-Auditor Handoff — exact candidate d9d2ac8 — 2026-12-09

## Role transition

- Work item: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Previous role: `DEVELOPER` — implementation and exact-head CI complete.
- Next role: `AUDITOR` — independent review required; this handoff is not an audit report.
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Candidate branch: `rotator/release-pipeline-gates-20261208`
- PR: [#9](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9), OPEN / DRAFT / UNMERGED.
- Base `main` SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Exact candidate SHA: `d9d2ac8f8dc2adbd613a14e794304d2671817c7b`
- Parent SHA: `e0e409596ed8e7b67c0022abcb86ed610899753e`
- Current PR diff against base: 59 commits, 15 paths, +6,257 / -48.
- Code commit message: `fix(release): reject contradictory rights inventory summary`

## Maintainer disposition — do not misstate

The owner explicitly instructed that these four internal rights/license gates be closed, recording uncertainty as owner-accepted rather than verified:

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE: CLOSED`
- `PM-FIXTURE-029_GLOBAL_AUDIT: CLOSED`
- `resolved_build_tool_license_gate: CLOSED`
- `NOTICE_ATTRIBUTION_GATE: CLOSED`
- Canonical summary: `CLOSED / OWNER-ACCEPTED UNVERIFIED`

This is explicit maintainer risk acceptance, **not** an independent source-similarity audit, legal opinion, per-row license review, or proof of third-party redistribution rights. Do not silently reopen these internal gates solely to impose the independent legal review the owner declined. Do independently inspect whether the implementation truthfully preserves the UNVERIFIED qualification, exact-SHA/build/artifact/evidence binding, and all automated security/package checks. Owner risk acceptance does not itself authorize a particular public tag or release.

Relevant candidate paths include `docs/RELEASE_RIGHTS_INVENTORY.md`, `docs/ROTATOR_AUTOMATION_POLICY.md`, `.github/workflows/release.yml`, `bindings/scripts/validate-release-authorization.py`, and `bindings/scripts/test-release-authorization.py`.

## Exact-head CI evidence

All listed runs have `head_sha=d9d2ac8f8dc2adbd613a14e794304d2671817c7b`.

| Workflow / event | Run | Result / jobs |
|---|---:|---|
| Rust Fast CI / PR | [48241396864](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241396864) | SUCCESS — job 148089067679 |
| Release Core SDK / PR | [48241397055](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241397055) | SUCCESS — verify 148089068705; Android AAR 148090265166; iOS XCFramework 148090265310; freeze bundle 148091641026 |
| Mobile Bindings CI / PR | [48241396885](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241396885) | SUCCESS — Android 148089258133; iOS 148089258537 |
| Release Core SDK / branch push | [48241388662](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241388662) | SUCCESS — verify 148089041253; iOS XCFramework 148089877682; Android AAR 148089877720; freeze bundle 148091736117 |

Expected non-publishing guards: Release PR publisher job 148089070665 was SKIPPED; branch-push publisher job 148089044233 was SKIPPED. These are the intended guards for PR/non-tag branch events, not CI failures. No release/tag/publication occurred.

## Non-publishing candidate bundle artifacts

Artifacts are current-head outputs; their GitHub Actions archive digests are listed below. Independently download and inspect both in the audit; do not treat the freeze job alone as the independent audit.

- PR run 48241397055: `release-candidate-bundle`, artifact ID `16253409852`, 36,566,980 bytes, digest `sha256:d78f5462f00ee491615eb4ae69f512677947c502ccbbc2df86cee3646fd9abda`.
- Branch-push run 48241388662: `release-candidate-bundle`, artifact ID `16254996264`, 36,566,988 bytes, digest `sha256:9386054b1af55956f95dee8e5c584ef6cd70da3a39df56eb0ffe74671bd3fa23`.

Verify exact source provenance, package metadata, manifest membership, every listed payload SHA-256, ZIP integrity, nested AAR/XCFramework/SDK-docs/NOTICE/component-license archives, and that no artifact is mistaken for a public Release. Treat the Actions artifact digest as the digest of the artifact archive, not as a substitute for checking the bundle's internal manifest.

## Engineering changes to audit

1. Owner-accepted unverified disposition was added to the release authorization path while maintaining exact binding to code SHA, tag, build run, artifact ID/digest, bundle manifest and evidence hashes.
2. Authorization tests now cover the owner-disposition path, retain independent-review regressions, and deliberately preserve unresolved Cargo license metadata as visible evidence without independently claiming it is compliant. Verify that configured `cargo-deny` checks remain active in the workflow.
3. The regression on the prior candidate `e0e4095` was `test_open_summary_with_closed_gate_rows_is_rejected`: an OPEN top-level summary with all four gate rows CLOSED was not rejected. Commit `d9d2ac8f8dc2adbd613a14e794304d2671817c7b` changes the canonical status mapping so all-CLOSED rows allow only either approved-closed or owner-accepted-unverified summary; any OPEN row requires the canonical OPEN summary, and all gate rows are still required CLOSED for this release validator. Re-run/review the test semantics and adversarial status cases.
4. The current exact-head Release verifier passed, including the full release authorization test script. Do not infer the published release path passed: publisher guards were expectedly skipped for these events.

## Independent audit scope / deliverable

- Re-read the live branch head, PR #9 state, full PR diff and current `rotator-state`; this handoff supersedes older checkpoint claims that the candidate was `f86c199` and claims that the four owner-accepted gates remain OPEN.
- Review the full candidate diff against `main`, plus all changes since the previous checked/audited candidate, including the release workflow, rights inventory and automation policy.
- Inspect retained resource/path/symlink/copy caps, the RGL-031/RGL-032 remediation for POM byte ceilings/nonblocking opens and same-handle Cargo copying, all related regression tests, exact-source checks, existing KEEP / clean-room / parity boundaries, and the authorization validator for bypasses or weakened checks.
- Independently inspect the two current-head bundles above, and verify the four exact-head CI runs and every required job/step. Prior audit reports for older SHAs are historical only.
- Report findings as P0/P1/P2 with exact paths/lines, evidence, impact, reproduction and closure criteria. Do not modify production code/tests in the AUDITOR role. If P0/P1 are zero, hand off to independent REVIEWER; otherwise return all known findings as one remediation batch to DEVELOPER.
- Keep PR #9 DRAFT and unmerged. Do not create tags, publish artifacts, change main protection, add per-tag release approvals, or mark DONE in this audit step. A subsequent actual public release requires its own exact source-SHA/tag/build/artifact/asset authorization.

## Evidence pointers

- Branch-push Release run: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241388662
- PR Release run: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241397055
- Rust Fast CI: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241396864
- Mobile Bindings CI: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48241396885
- Exact candidate commit: https://github.com/xiaobei206/beixiaoguo-core-rust/commit/d9d2ac8f8dc2adbd613a14e794304d2671817c7b
- PR #9: https://github.com/xiaobei206/beixiaoguo-core-rust/pull/9
