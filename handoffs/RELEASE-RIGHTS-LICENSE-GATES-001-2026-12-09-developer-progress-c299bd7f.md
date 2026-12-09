# Developer progress — RGL-035 — exact candidate c299bd7f91aedbfe5b50f992cb1ba84b638a0037

Recorded: 2026-12-09T07:55:30.521Z

## Live repository state

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Main SHA: `8e713ab94963be450059e11098081e382c3ea08a`
- Active branch: `rotator/release-pipeline-gates-20261208`
- Candidate SHA: `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`
- PR #9: OPEN / DRAFT / unmerged; base SHA `8e713ab94963be450059e11098081e382c3ea08a`; 66 commits; 15 changed paths (+6,708 / -48).
- No extra branch or PR was created. Historical M6/M7/M8 refs remain retired; cleanup is deferred and is not a gate.

## RGL-035 implementation

The remediation remains within the existing branch and PR:

1. Cargo inventory rows now require package identity, source, Cargo.lock SHA-256 and license-file evidence; duplicate/missing identities fail closed.
2. The validator imports the same `normalize_spdx_license_expression` implementation used by `spdx_sbom.py` and the same pinned parser/identifier data. Invalid non-empty expressions produce unresolved findings even when a LICENSE path is present.
3. Cargo inventory identities are bound to the exact SPDX-2.3 package identity set and Cargo purl; declared license normalization and SBOM licenseDeclared are compared; checksum records are checked.
4. `release-package-metadata.json` is bound to the source SHA, package version, SBOM path and Cargo package count; every unresolved diagnostic must be canonical and bound to a known package, then is added to the unresolved set.
5. All production validation call sites provide the SBOM and metadata context. OWNER_ACCEPTED_UNVERIFIED still returns the exact bound disposition without claiming per-row review; APPROVED rejects any unresolved result.
6. Negative synthetic coverage includes invalid non-empty SPDX + copied LICENSE, unresolved generator metadata diagnostics, and missing local-path license text. Valid MIT + matching SBOM/checksum/copy evidence remains a positive baseline. Owner-accepted unresolved evidence remains covered.
7. Publish-only workflow installs the pinned SPDX dependencies from the trusted `authorization` checkout only after source SHA/tag/code equality checks; the requirements file itself is included in the protected source/main equality list.

Remediation commits after the audited `d2a8ee2` base:
- `10abb3c4c9255d2d6ede239d11edf9b872b09940` — bind Cargo inventory / SBOM / metadata and add regression fixtures.
- `4f253b1ae628867eceace7700464eface35e7aeb` — use the pinned SPDX normalizer and add publish-job parser setup.
- `b493e3f0ec1e794b623a4c79cfd86e7f9d9909a4` — include pinned SPDX requirements in immutable pipeline input comparison.
- `7881f6aea38db3fcc002d75849507ca078bd52a5` — move pip installation after source-trust checks and use the trusted authorization checkout.
- `c299bd7f91aedbfe5b50f992cb1ba84b638a0037` — correct SPDX mismatch diagnostic formatting to reference the current inventory row.

## Exact-head CI at c299bd7f91aedbfe5b50f992cb1ba84b638a0037

All four run heads were fetched and match the exact candidate SHA:

| Workflow/event | Run | Job | Live result |
|---|---:|---:|---|
| Rust Fast CI / PR | 48255786925 | 148137036413 | SUCCESS |
| Release Core SDK / PR | 48255786929 | verify 148137037213 | IN_PROGRESS; currently at pinned C header generator install; no failed steps observed |
| Release Core SDK / branch push | 48255778215 | verify 148137006893 | IN_PROGRESS; currently at pinned C header generator install; no failed steps observed |
| Mobile Bindings CI / PR | 48255787044 | Android 148137185143; iOS 148137185596 | IN_PROGRESS; Android at header-generator install, iOS at XCFramework build; no failed steps observed |

PR publish guard job 148137039247 and branch-push publish guard job 148137010987 are expectedly skipped (PR/non-tag). No current-SHA candidate bundles have been produced or inspected yet. Do not reuse prior SHA artifacts as current evidence. The previous `b493e3f` predecessor's Release verification completed, with all 36 authorization tests passing (including the three new RGL-035 negative paths); those runs are historical only and do not replace exact-`c299bd7` CI.

## Preserved boundaries

- Four top-level owner-accepted gates remain `CLOSED / OWNER-ACCEPTED UNVERIFIED`; this does not claim independent rights/legal verification or authorize public release.
- Android Gradle/toolchain inventory remains `OPEN_PENDING_INDEPENDENT_REVIEW`.
- No rights/disposition file, source-rights approval, merge, tag, public release, publication or DONE transition was created or authorized.
- Main protection remains NOT VERIFIED through the permission-restricted protection endpoint.
- Local Rust/Cargo/Gradle/Xcode toolchains are unavailable in this Rotator environment; all current verification is via GitHub Actions. No local toolchain run is claimed.
- Historical branch cleanup remains `CLEANUP_DEFERRED`, not a gate. No background worker is running.
- Failure counters carried forward unchanged: root_attempt_count=228, strategy_switch_count=36, infra_failure_count=3, same_root_failure_streak=0.

## Next action

Continue as DEVELOPER: finish exact-`c299bd7` Release Core SDK PR and branch-push verification plus Mobile Bindings CI; inspect all steps and logs. Then download the PR and push `release-candidate-bundle` artifacts, verify the 20-payload manifest and each SHA-256, outer ZIP digest/size and all nested archives, and confirm exact source SHA/run provenance. Only after all evidence is verified should the developer write the complete handoff and return this exact SHA to an independent AUDITOR for fresh RGL-035 and retained-controls review. Do not merge, tag, publish or mark DONE.
