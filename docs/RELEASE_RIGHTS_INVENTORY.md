# M8 Release Source-Rights and License Inventory — pending decision

Status: **OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION**  
Work item: `M8-FULL-AUDIT-RELEASE-GATES-001`  
Base SHA: `5bf7a6325001b95307760f2cfc32022947fa1570`

This document is an inventory for independent review, not a legal opinion, license grant, or maintainer authorization. No unresolved item below may be interpreted as approved by omission.

## 1. Repository license and dependency policy

- Root `LICENSE` declares MIT. Workspace Cargo manifests currently inherit `license = "MIT"`.
- `deny.toml` permits only MIT dependencies and denies wildcard versions, multiple versions, unknown registries and unknown Git sources. Rust Fast CI runs cargo-deny advisories, bans, licenses and sources checks.
- M8 adds no Cargo dependency; the fixture Git-blob SHA-1 function is implemented with bounded, safe Rust and the standard library.
- The live exact-candidate Rust Fast CI result, Cargo.lock dependency inventory, resolved license text and any transitive build/test tool license still need independent review on the final code SHA. A repository MIT declaration does not transfer copyright or third-party rights.

## 2. Upstream/reference sources

| Source / material | Intended use documented by the project | Evidence currently available | Decision |
|---|---|---|---|
| `xiaobei206/beixiaoguo-core` Go Core | Behaviour and compatibility reference; pinned M0 baseline is intended to anchor parity comparisons | Project Charter and milestone provenance notes; exact source/test SHA and path-level lineage must be reviewed against the actual Rust candidate | **PENDING** — no general permission to copy or redistribute is recorded here |
| `Amor5207/lvguo-core` | GPL-3.0 technical reference only; project charter says clean-room abstraction, not a runtime dependency | Charter describes intended boundary; an independent source-diff/similarity and dependency check is still required | **PENDING** — no GPL code may be copied or linked into this MIT project absent a separately approved licensing decision |
| Other upstream data, captured responses, cookies, credentials, commercial media or DRM material | Not intended to be embedded in the repository or release | M1–M8 corpus uses an exact-file manifest and static markers; these checks cannot prove original provenance or absence of every sensitive value | **PENDING** until the global fixture audit accepts per-file evidence |
| Rust crates and build tools | Dependency use governed by Cargo manifests/lockfile and the MIT-only cargo-deny policy | Exact candidate must pass cargo-deny and the independent Auditor must review resolved licenses, license texts, notices and transitive tooling as applicable | **PENDING** for final release SHA |

## 3. Fixture and generated-file provenance

- `fixtures/m8/fixture_manifest.json` distinguishes 116 regular files inherited from base `5bf7a6325001b95307760f2cfc32022947fa1570` from four M8-authored supplements (`m1/PROVENANCE.md`, `m2/PROVENANCE.md`, `m3/PROVENANCE.md`, and `m7/PROVENANCE.md`). Those four files were absent at the base and were first added by M8 bootstrap commit `1a2876b276c724b79175cd80b82055d9e4f52c24`, whose parent is the base. The manifest records this origin map; its commit IDs and blob hashes do not independently prove authorship, copyright ownership or redistribution rights.
- New provenance files describe intended synthetic-only fixtures; existing M4/M5/M6/M7 provenance records are retained. The manifest detects byte drift and path-set changes. Git blob IDs are not cryptographic signatures and cannot substantiate authorship or legal rights.
- M7 public C headers are generated from the FFI public API by the pinned cbindgen tool. The final release must retain the generator version, regenerate/compare the header, and include its license/attribution if required.
- Package/SDK docs, the AAR and XCFramework must be generated from the exact approved code SHA. CI artifacts and synthetic manifests are not distributable release assets unless separately verified and authorized.

## 4. Required independent checks and authorization

Before any public tag/Release or public SDK asset is produced:

1. Compare the full Rust diff with the pinned Go reference and GPL technical reference; record path/line-level findings and ensure no code/test text, real credentials, cookie/session material, or copyrighted payload was copied without permission.
2. Reconcile every fixture and generated artifact with origin evidence; explicitly review any uncertain fixture instead of treating its provenance assertion as proof.
3. Review every resolved production/build/test dependency license and applicable NOTICE/attribution obligation. Determine whether a NOTICE/third-party license inventory is required; absence of a NOTICE file is not evidence that no notices are needed.
4. Obtain and record the required maintainer/source-rights authorization, with a precise scope of approved source materials and release assets. A technical AUDITOR or REVIEWER cannot create a legal grant or infer maintainer authorization.
5. Bind approval to the final reviewed code SHA, tag SHA, and actual published artifact set; verify SHA-256 for the actual AAR, XCFramework archive, C header, SDK docs and SBOM. Confirm Release workflow success and inspect the published assets, not only pre-release workflow ZIPs.

## 5. Current gate disposition

- `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE`: **OPEN**.
- `PM-FIXTURE-029_GLOBAL_AUDIT`: **OPEN pending independent Auditor decision**.
- `AUD-M6-007_TECHNICALLY_REMEDIATED_REVIEWER_ACCEPTED`: the independent Reviewer accepted the Go-compatible Set-Cookie remediation and synthetic regression evidence. This technical compatibility disposition does not close source-rights or fixture-provenance gates.
- `AUD-M7-018_ANDROID_API24_PACKAGE_ALTERNATIVE_REVIEWER_ACCEPTED`: the independent Reviewer accepted the documented API-24 package alternative (`minSdk = 24`, ABIs `arm64-v8a` and `x86_64`) based on the exact-head build/package and consumer smoke evidence. This is not a claim of API-23 or physical-device support.
- Public Release, tag, publication and DONE remain unauthorized. M8 technical acceptance alone may result in no more than `RELEASE_CANDIDATE`.
