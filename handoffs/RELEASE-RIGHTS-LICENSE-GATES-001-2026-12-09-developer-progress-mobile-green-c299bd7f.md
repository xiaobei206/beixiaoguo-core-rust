# Developer progress — exact candidate c299 — Mobile Bindings CI green; branch-push iOS pending

Recorded: 2026-12-09T08:02:36.133Z

- Active work item: RELEASE-RIGHTS-LICENSE-GATES-001 / RGL-035 remediation.
- Main: `8e713ab94963be450059e11098081e382c3ea08a`; branch `rotator/release-pipeline-gates-20261208`; PR #9 OPEN/DRAFT/UNMERGED; exact head `c299bd7f91aedbfe5b50f992cb1ba84b638a0037`.
- Rust Fast CI PR run 48255786925 SUCCESS; Release Core SDK PR run 48255786929 SUCCESS (verify, Android, iOS and freeze jobs; PR publish guard skipped as expected); Mobile Bindings CI PR run 48255787044 SUCCESS (Android and iOS jobs and all steps).
- PR candidate bundle artifact 16260744971 from run 48255786929: 36,569,848 bytes; GitHub digest and recomputed SHA-256 `1c7f7c60155a6669ab48d0791c115706d583213e0a5904dbd82a1b804d55547f`; outer ZIP 21 unique entries; exact 20 payloads match manifest and all SHA-256 pass. Nested AAR 12 entries, XCFramework 12, SDK docs 8, Cargo NOTICE 76, Android license evidence 74 all pass. Provenance binds exact source SHA c299 and PR run 48255786929. This artifact is a non-publishing PR candidate.
- Mobile Bindings artifact IDs: Android AAR 16261067803 / digest `sha256:d165fa4c515d113c7ec2b3acfb9f82b65fbf23d056e46e8f4fcaf2fa13bd8085`; iOS XCFramework 16259934833 / digest `sha256:b8c494c9890068323fbc92e1eb82a9fa7e197093b54bbc3c2500e35e000243ca`. Both jobs completed SUCCESS.
- Release Core SDK branch-push run 48255778215 exact head c299: verify job 148137006893 SUCCESS, Android job 148138149254 SUCCESS; iOS job 148138149217 still IN_PROGRESS at device/simulator XCFramework build; freeze job and push candidate bundle pending. No failed jobs/steps observed. Expected non-tag publish guard skipped.
- The only pending work is exact-current-SHA branch-push iOS/freeze/bundle verification. No infrastructure failure is counted.
- RGL-035 code remediation summary and owner-risk boundaries remain as documented in the prior progress handoff. Four rights/license gates remain CLOSED / OWNER-ACCEPTED UNVERIFIED; no legal/rights verification or public release authorization is claimed. Android inventory remains OPEN_PENDING_INDEPENDENT_REVIEW. Local Rust/Cargo/Gradle/Xcode toolchains unavailable; no local tool execution claimed. Historical M6/M7/M8 branches are retired merged refs; cleanup deferred, not a gate. Counters unchanged: 228/36/3, same-root streak 0. No background worker.

## Next action

Finish Release Core SDK branch-push run 48255778215, obtain and inspect the new push candidate bundle and its provenance/hash manifest. Then hand exact candidate SHA c299bd7f91aedbfe5b50f992cb1ba84b638a0037 to independent AUDITOR. Keep PR #9 draft; no merge, tag, publication or DONE.
