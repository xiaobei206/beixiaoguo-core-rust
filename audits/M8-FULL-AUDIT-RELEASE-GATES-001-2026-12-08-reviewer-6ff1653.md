# Independent M8 Reviewer — focused recheck after P2 inventory correction

- Decision: **ACCEPT_M8_TECHNICAL_AND_MERGE; advance to RELEASE_CANDIDATE, with public release BLOCKED_ON_RIGHTS**.
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Main before merge: `5bf7a6325001b95307760f2cfc32022947fa1570`
- PR #8: merged, non-draft; branch `rotator/m8-full-audit-release-gates-20261208`; base `main@5bf7a6325001b95307760f2cfc32022947fa1570`.
- Implementation/code SHA (unchanged by the documentation correction): `97ca3a392391449e572501e9412d7d97128b3a43`.
- Reviewed documentation-bearing PR head: `6ff165347233b5b135d9977a50781e4444526770`.
- Verified PR merge SHA and post-merge main HEAD: `8b1805a2a188476d87bc29cfab76491b77c0c921`.
- PR diff: 17 files, +2,519 / -28; `docs/PARITY_MATRIX.md` remains unchanged at blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`.

## Focused recheck of the returned P2

The prior Reviewer return was limited to `AUD-M8-005`: stale labels in `docs/RELEASE_RIGHTS_INVENTORY.md`. Live comparison of previous docs head `ce07b83ea9eb59d271527229a5d1999ba1322518` to current head `6ff165347233b5b135d9977a50781e4444526770` reports exactly one modified path, `docs/RELEASE_RIGHTS_INVENTORY.md`, with 2 additions and 2 deletions. The current inventory blob is `96a1b563c071eaf02b4efcdc8221db0891980359`.

The inventory now accurately records:
- `AUD-M6-007_TECHNICALLY_REMEDIATED_REVIEWER_ACCEPTED`.
- `AUD-M7-018_ANDROID_API24_PACKAGE_ALTERNATIVE_REVIEWER_ACCEPTED`.
- `PM-FIXTURE-029_GLOBAL_AUDIT` remains **OPEN** pending fixture-by-fixture origin/provenance acceptance.
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` remains **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**.
- Public tag, Release, public SDK distribution and DONE remain unauthorized.

The requested documentation-only remediation is present and accurate. **AUD-M8-005 is CLOSED / FIX VERIFIED.** No production code, tests, fixtures, fixture manifest, KEEP rows, dependencies or workflow gates changed in this correction.

## Exact current PR-head CI and artifacts

I independently queried current GitHub Actions run/job metadata for the exact reviewed head `6ff165347233b5b135d9977a50781e4444526770`. All three required jobs completed successfully, and every reported step completed successfully.

| Workflow / job | Exact run / job | Head SHA | Result |
|---|---|---|---|
| Rust Fast CI — Format, Clippy, Build, Test and License | Run [48066887146](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48066887146), job `147479122218` | `6ff165347233b5b135d9977a50781e4444526770` | completed / success |
| Android AAR (arm64-v8a + x86_64) | Mobile Bindings run [48066887169](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48066887169), job `147479121873` | `6ff165347233b5b135d9977a50781e4444526770` | completed / success |
| iOS 15 XCFramework (device + simulator) | Mobile Bindings run [48066887169](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/48066887169), job `147479122335` | `6ff165347233b5b135d9977a50781e4444526770` | completed / success |

Rust Fast steps include release panic/unsafe policy, Format, Clippy, Build, Test, `parity-cli verify-m8`, and dependency license/advisory checks; all were successful. Android header/ABI verification, native/M8 tests, AAR build/package inspection, emulator and minified Release-consumer smoke, and artifact upload were successful. iOS header/ABI verification, native/M8 tests, XCFramework build/inspection, simulator ABI/ProfileJSON/Cancel/close-drain smoke, and artifact upload were successful.

GitHub artifact metadata for that exact Mobile Bindings run reports:
- Android AAR workflow archive: artifact `16171390229`, 2,031,172 bytes, archive digest `sha256:90f40201882a3a226cb624c445e29dfc517cd022ec8aa142fc28c659976970ba`.
- iOS 15 XCFramework workflow archive: artifact `16170107993`, 35,134,482 bytes, archive digest `sha256:6ce7064aef2a69df97f34881baa92ac164f654b8a9b8cbf7c264d2df161f407e`.

These are GitHub workflow ZIP archive digests, **not** extracted package or published Release-asset digests. No local Cargo/Rustfmt/Clippy/Gradle/Xcode execution is claimed by this Rotator node.

## Independent audit and technical dispositions

The current independent Auditor report `audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-audit-ce07b83.md` (blob `743dfc23cb5d079dde17009b577d1d60b3f86970`) has decision `AUDIT_PASS_WITH_P2_FOLLOW_UP`, with P0=0, P1=0, and one documentation P2 that this recheck closes.

- `AUD-M8-001`: CLOSED / FIX VERIFIED.
- `AUD-M8-004`: CLOSED / FIX VERIFIED.
- `AUD-M6-007`: technical Go-compatible Set-Cookie remediation accepted by Reviewer, based on code/tests and synthetic regression vectors.
- `AUD-M7-018`: API-24 package alternative accepted by Reviewer. This is not an API-23 or physical-device support claim.
- `AUD-M8-005`: CLOSED / FIX VERIFIED after the exact-head inventory wording correction above.

No KEEP rows were removed or weakened. No test/verifier gate was deleted or weakened. The exact current docs-head CI is green. The audited code SHA remained `97ca3a392391449e572501e9412d7d97128b3a43`; the one-path documentation correction has its own current PR-head SHA.

## Merge result and boundaries

PR #8 was merged using the expected head SHA `6ff165347233b5b135d9977a50781e4444526770`. GitHub reports merge SHA `8b1805a2a188476d87bc29cfab76491b77c0c921`; an immediate live re-read confirmed both the PR's `merge_commit_sha` and `main` HEAD equal that SHA. PR #8 is closed/merged, and the live open-PR list is empty.

M8 **technical acceptance is complete** and may advance only to `RELEASE_CANDIDATE`. The release itself is **BLOCKED_ON_RIGHTS**: source/reuse rights, fixture-by-fixture provenance/origin acceptance under `PM-FIXTURE-029_GLOBAL_AUDIT`, resolved production/build/test dependency licenses and NOTICE/attribution, documented maintainer authorization, release workflow success, and verification of the actual published AAR, XCFramework, C header, SDK docs and SBOM digests remain open. This report grants no rights and authorizes no tag, public Release, asset publication or DONE status.

The retained M6/M7 branch refs are merged historical refs, not active work. The merged M8 branch ref is also retained; cleanup is deferred and is not a gate. No force-update or branch deletion was used.

## Next role

Next role: **AUDITOR**, release-rights/licensing gate review. Continue only on the separate release-gate work item: independently assess the open fixture-origin evidence and source/reuse rights, review all resolved dependency/build-tool licenses and NOTICE/attribution obligations, and verify whether valid maintainer authorization exists. Keep publication blocked unless every required gate is supported by evidence. Do not create a new Milestone branch until the roadmap and current live state authorize one.
