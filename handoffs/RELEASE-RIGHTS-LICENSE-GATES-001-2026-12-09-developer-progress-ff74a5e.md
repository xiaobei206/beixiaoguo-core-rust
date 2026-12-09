# Developer progress handoff — RGL-038/RGL-039/RGL-040

Recorded: 2026-12-09T08:48:39.534Z

Candidate SHA: ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3
PR #9 is OPEN / DRAFT / unmerged; branch rotator/release-pipeline-gates-20261208; base main 8e713ab94963be450059e11098081e382c3ea08a.

RGL-038: Cargo NONE remains unresolved for independent APPROVED, including when a copied LICENSE path exists; tests preserve OWNER_ACCEPTED_UNVERIFIED behavior.
RGL-039: Unix ZIP symlink/non-regular LICENSE and NOTICE members are rejected before bytes are read, and scan completeness fails closed.
RGL-040: competing expected POMs across cache hashes fail closed; different LICENSE/NOTICE data colliding on an evidence path is explicitly unresolved.

Exact-head CI (all listed run heads match ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3):
- Rust Fast CI PR 48262470650: SUCCESS.
- Release Core SDK PR 48262470701: verify success; Android job 148161095719 failed only because Maven Central returned HTTP 429 Too Many Requests fetching jsr305-3.0.2.pom; iOS job 148161095707 is currently building iOS 15 device/simulator XCFramework; freeze pending.
- Mobile Bindings CI PR 48262470741: Android 148159535103 and iOS 148159535614 both SUCCESS. Android emulator/minified Release AAR smoke passed; iOS simulator ABI/client lifecycle smoke passed.
- Release Core SDK branch-push run 48262459714: verify, Android, iOS and freeze all SUCCESS.

Branch-push release-candidate-bundle artifact 16263996303 (run 48262459714): 36,569,824 bytes, GitHub digest and recomputed outer SHA256 6e79a70d7e2ea430ee7ea26f5ef501ac5c75cb14b052818764ff29aa9843e374. Outer ZIP has 21 unique entries; SHA256SUMS lists 20 payloads and all 20 hashes pass. Nested AAR (12 entries), XCFramework (12), SDK docs (8), Cargo notices (76) and Android license inventory archive (74) all pass. Provenance binds exact source SHA and run 48262459714. This is a non-publishing artifact.

One Maven Central HTTP 429 is counted as a proven infrastructure failure (infra_failure_count 4). Root attempt count 228, strategy switch count 36 and same-root streak 0 remain unchanged. The rerun API was previously rejected only because the parent PR workflow was still active; retry the exact Android job after the PR workflow ends.

Four rights/license gates remain CLOSED_OWNER_ACCEPTED_UNVERIFIED; RGL-001/RGL-002/RGL-004 remain UNVERIFIED. Android inventory remains OPEN_PENDING_INDEPENDENT_REVIEW. Main branch protection is currently reported protected=false and detailed endpoint 403; publish-only stays fail-closed. No merge/tag/publication/DONE.

Next: complete PR iOS job, retry the transient 429 PR Android job, verify the PR candidate bundle and provenance/manifest/hash/nested archives; then hand exact SHA ff74a5e2a25f10ec8157a7bdd56b1bb3ccda18f3 to an independent AUDITOR.