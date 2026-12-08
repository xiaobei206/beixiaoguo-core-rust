# Reviewer-to-Auditor handoff — M8 accepted; release rights gates remain open

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Completed work item: `M8-FULL-AUDIT-RELEASE-GATES-001`
- Next work item: `RELEASE-RIGHTS-LICENSE-GATES-001`
- Role transition: REVIEWER → AUDITOR
- Technical status: `RELEASE_CANDIDATE`
- Publication/release status: `BLOCKED_ON_RIGHTS`
- Accepted implementation/code SHA: `97ca3a392391449e572501e9412d7d97128b3a43`
- Reviewed PR head: `6ff165347233b5b135d9977a50781e4444526770`
- PR #8 merge SHA: `8b1805a2a188476d87bc29cfab76491b77c0c921`
- Current main SHA after the acceptance-ledger commit: `8e713ab94963be450059e11098081e382c3ea08a`
- Current acceptance-ledger blob SHA: `03223e3330557d4bd5f27db6c3ab5c0578b57f0f`
- Reviewer report: `audits/M8-FULL-AUDIT-RELEASE-GATES-001-2026-12-08-reviewer-6ff1653.md` (blob `878720ba49a5634c7c1d6756b49d64b477acf86a`).

## Current technical disposition

PR #8 is merged. The exact documentation-bearing head `6ff165347233b5b135d9977a50781e4444526770` had successful Rust Fast and Android/iOS Mobile Bindings workflows. The inventory correction for `AUD-M8-005` was verified and that documentation P2 is closed. `AUD-M8-001` and `AUD-M8-004` remain closed/fixed; `AUD-M6-007` and `AUD-M7-018` have formal technical Reviewer acceptance.

## Release-gate task

Independently continue the separate release-rights/licensing review. Do not treat a Git blob hash, a developer provenance statement, a green verifier, a repository MIT license, or an uploaded workflow ZIP digest as proof of authorship, permission, or legal redistribution rights.

1. Review the `PM-FIXTURE-029_GLOBAL_AUDIT` corpus item by item against actual origin evidence. Clearly separate inherited fixture identities, the four M8 provenance supplements, synthetic inputs, uncertain origins, and the limits of each claim. Keep the gate OPEN until the documented evidence and an independent disposition support closure.
2. Review the pinned Go Core compatibility reference and the GPL-3.0 technical reference boundary for source/reuse rights and clean-room/similarity concerns. Do not copy or infer permission.
3. Independently reconcile resolved Cargo/runtime/build/test/Gradle/Android NDK/Xcode tool licenses, NOTICE and attribution obligations. Record precise package/version evidence and unresolved items.
4. Check for a valid maintainer/source-rights authorization covering exact source materials and distribution assets. Do not invent authorization or a legal grant. If evidence is absent, preserve `AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE` as `OPEN / NOT APPROVED FOR PUBLIC DISTRIBUTION`.
5. Once rights and license gates are actually approved, separately verify the final tag and Release workflow and the SHA-256 of the actual published AAR, XCFramework, C header, SDK docs and SBOM. Current artifact digests identify workflow ZIP archives only; they are not final published-asset digests.

No tag, public Release, public SDK publication or DONE is authorized now. Continue any independent checks that do not require unavailable rights evidence, but keep publication blocked. Do not create a new Milestone branch unless a future live state and roadmap explicitly authorize it. M6/M7/M8 retained remote refs are not cleanup gates. No background worker has been started.
