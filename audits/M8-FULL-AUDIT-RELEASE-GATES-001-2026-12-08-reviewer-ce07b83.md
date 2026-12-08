# Independent M8 Reviewer — M8-FULL-AUDIT-RELEASE-GATES-001

- Decision: **RETURN_TO_DEVELOPER_FOR_P2_DOCUMENTATION_REMEDIATION**.
- Repository: `xiaobei206/beixiaoguo-core-rust`
- Work item / failure group: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Live `main` HEAD: `5bf7a6325001b95307760f2cfc32022947fa1570`
- Live `rotator-state` HEAD before this Reviewer checkpoint: `40aca3fd4cafd2f9fe402b37cf23dfc8c1c3eee0`
- Active branch: `rotator/m8-full-audit-release-gates-20261208`
- PR #8: OPEN, non-draft, not merged; base `main@5bf7a6325001b95307760f2cfc32022947fa1570`
- Implementation/code SHA: `97ca3a392391449e572501e9412d7d97128b3a43`
- Current documentation-bearing PR head / reviewed SHA: `ce07b83ea9eb59d271527229a5d1999ba1322518`
- Candidate diff: 17 files, +2,519 / -28; `docs/PARITY_MATRIX.md` unchanged at blob `27354bd84ee3c1fc9a62dee9c90d01c86593638d`.
- Remote branches: `main`, `rotator-state`, M6 and M7 retained merged refs, and the one active M8 branch. PRs #6 and #7 are merged; PR #8 is the only open PR. Retained M6/M7 refs are historical/retired and cleanup is not a gate.

## Independent live verification

I re-read the live refs, all PR metadata, the full PR patch/path inventory, current audit report and handoff, `AGENTS.md`, the automation policy, roadmap, parity matrix, acceptance ledger and release-rights inventory. I inspected the key changed URL/secret-scan logic and tests in `crates/parity-cli/src/main.rs`, the Go-compatible Set-Cookie parser and tests in `crates/core-runtime/src/lib.rs`, the Android API-24 package contract, and the fixture manifest/provenance assertions.

No KEEP rows were removed or weakened; no tests, verifier gates or assertions were removed; no dependency change or unrelated production path expansion was found. The source-rights inventory correctly states that technical CI does not prove authorship, copyright ownership, reuse permissions or redistribution rights. Its remaining stale status labels are the P2 issue below.

### Exact code SHA CI

- Rust Fast run `48059799106`, job `147454621810`, exact head `97ca3a392391449e572501e9412d7d97128b3a43`: completed/success.
- Mobile Bindings run `48059799145`, Android job `147454776557` and iOS job `147454777313`, exact head `97ca3a392391449e572501e9412d7d97128b3a43`: both completed/success.
- Android artifact `16168560143`: 2,031,172 bytes, archive digest `sha256:9a3f48f29ba4084f2db79ab67826002e1363c3116546abd7336e650372c169c9`.
- iOS artifact `16167352558`: 35,134,482 bytes, archive digest `sha256:9d817950b3a23f5080b0fcdd02310465362db4a40d5f90f6d90e6b5480fa12e0`.

### Exact documentation-bearing head CI

- Rust Fast run `48061740183`, job `147461292157`, exact head `ce07b83ea9eb59d271527229a5d1999ba1322518`: completed/success. Format, Clippy, Build, Test, `verify-m8`, dependency/advisory/license checks all passed; 268 workspace tests passed, 0 failed.
- Mobile Bindings run `48061740198`, Android job `147461292738` and iOS job `147461293378`, exact same head: both completed/success, all steps succeeded.
- Android artifact `16167653217`: 2,031,172 bytes, archive digest `sha256:1da0c834f8a54b0b6bb3a78020d49d798ccbe96f5d14ec0c82bc166bdb69d0ec`; minified Release consumer smoke reported `OK (2 tests)`.
- iOS artifact `16168601867`: 35,134,476 bytes, archive digest `sha256:86e6c5651df23f1f85313d63a971f8af1c2bfbb6717a0ab26c227f0e6ac03607`; simulator ABI/ProfileJSON/Cancel/close-drain smoke passed, core-ffi 27/0 and core-runtime 17/0.
- Artifact digests identify uploaded workflow ZIP archives only, not extracted AAR/XCFramework payloads or published Release assets.
- No local Cargo/Rustfmt/Clippy/Gradle/Xcode commands are claimed; the local toolchain is unavailable.

## Finding and formal dispositions

### P0/P1: zero; audit accepted for technical revalidation

The current independent audit report `audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-audit-ce07b83.md` (blob SHA `743dfc23cb5d079dde17009b577d1d60b3f86970`) reports P0=0, P1=0, P2=1. I independently checked the described remediation and relevant tests:

- `AUD-M8-001` — **CLOSED / FIX VERIFIED**. Bounded nested JSON URL scanning, malformed/depth fail-closed behavior and reserved-host positive controls are present.
- `AUD-M8-004` — **CLOSED / FIX VERIFIED**. Bounded nested JSON/decoded-text checks cover generic, encrypted, RSA, EC, DSA and OpenSSH private-key markers; public-key/certificate controls and existing credential markers remain.
- `AUD-M6-007` — **TECHNICAL REMEDIATION ACCEPTED BY REVIEWER**. The first Set-Cookie pair is parsed before allowlist/value checks; quoted delimiters, whitespace, attributes, invalid octets, the 4,096-byte cap and prior-value preservation have synthetic coverage. This closes the technical compatibility follow-up only; it does not close rights or provenance gates.
- `AUD-M7-018` — **API-24 PACKAGE ALTERNATIVE ACCEPTED BY REVIEWER**. The library and minified Release consumer use `minSdk = 24`, the README documents API 24 and the two supported ABIs, the verifier checks the package contract, and exact-head AAR/emulator checks passed. No API-23 or physical-device claim is made.

### AUD-M8-005 — P2 — correction required before final M8 closure

The audited candidate still contains `AUD-M6-007_M8_FOLLOW_UP_NOT_FIXED` in `docs/RELEASE_RIGHTS_INVENTORY.md:46`, despite the verified and now Reviewer-accepted technical remediation. The neighboring `AUD-M7-018` entry likewise still says independent package/review verification is required, although this Reviewer has formally accepted the API-24 alternative. Leaving either label stale would make the release-gate inventory contradict the current technical disposition.

**Required single remediation batch, same M8 branch/PR, documentation only:**
1. Update the AUD-M6-007 inventory wording to reflect that its technical remediation was accepted by the Reviewer (for example, `AUD-M6-007_TECHNICALLY_REMEDIATED_REVIEWER_ACCEPTED`).
2. Update the AUD-M7-018 inventory wording to reflect the Reviewer-accepted API-24 package alternative.
3. Keep `PM-FIXTURE-029_GLOBAL_AUDIT` and `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` explicitly **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**. Do not imply that technical acceptance grants source rights or publication authorization.
4. Do not change production code, tests, fixtures, the manifest, KEEP rows or workflow gates for this wording-only remediation. Record the new documentation SHA separately from unchanged code SHA `97ca3a392391449e572501e9412d7d97128b3a43`. Only claim CI for a new docs head if a run is actually present; otherwise rely on the still-current exact code SHA CI and accurately note the workflow path-filter behavior.

I choose **not** to accept `AUD-M8-005` as a stale-but-tolerable follow-up because its target is final M8 technical acceptance and the inventory is a release-control document. This is a P2 documentation/status consistency return, not a remaining runtime P0/P1 defect.

## Reviewer decision and next role

**RETURN_TO_DEVELOPER_FOR_P2_DOCUMENTATION_REMEDIATION.** The exact-head code and platform CI are green, and P0/P1 are zero, but the required status correction has not yet been committed and reviewed. PR #8 remains open; do not merge in this checkpoint. After the one documentation-only remediation is committed on the existing M8 branch, return directly to REVIEWER for a focused re-read of the updated inventory, PR diff/head and applicable CI. No branch deletion, new Milestone branch, tag, Release, public SDK asset or DONE status is authorized.

Retained gates:
- `PM-FIXTURE-029_GLOBAL_AUDIT`: OPEN pending fixture-by-fixture provenance/origin acceptance.
- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION.
- Dependency/build-tool licensing, NOTICE/attribution, source/reuse rights, maintainer authorization and actual published asset checksums remain separate release gates.

No local toolchain run, public Release, merge or background worker is claimed.
