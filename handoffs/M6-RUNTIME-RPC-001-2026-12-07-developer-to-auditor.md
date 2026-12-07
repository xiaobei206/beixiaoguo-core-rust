# M6 Developer → Independent Auditor handoff

- Work item: `M6-RUNTIME-RPC-001`
- Milestone PR: [#6](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/6)
- Candidate branch: `rotator/m6-runtime-rpc-20261207`
- Base: `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc`
- Code commit: `71f50e9ce660a0d07f69a0ce71215c8864c5f70c`
- Final PR head: `3af2991693a6ccf01702133025272fad62596cf2`
- Code SHA CI: Rust Fast CI run [47843882363](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47843882363), job `146714381793`, completed/success on exact code SHA `71f50e9ce660a0d07f69a0ce71215c8864c5f70c`.
- Final exact-PR-head CI: Rust Fast CI run [47845011043](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47845011043), job `146718365276`, completed/success; run head SHA equals `3af2991693a6ccf01702133025272fad62596cf2`.
- Acceptance ledger: `docs/PARITY_ACCEPTANCE.md` blob `b04e8e8016cdc9fbced5da7599dc4cc1a0b4e1ab`; M6 row independently preflighted to exactly 8 cells matching the 8-column header. No duplicated REVIEWER cell.

## Auditor's task

Independently review the complete diff `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc` → `3af2991693a6ccf01702133025272fad62596cf2`, not just this summary. One milestone branch and one PR were used. The implementation was initially committed as one complete 12-path batch; subsequent commits are CI-driven rustfmt/test corrections, acceptance matrix/ledger sync and a final correction to the acceptance row's column count. No other milestone branch or PR was opened.

Candidate paths (13):
- `Cargo.toml`, `Cargo.lock`
- `crates/core-runtime/Cargo.toml`, `crates/core-runtime/src/lib.rs`
- `crates/rpc-http/Cargo.toml`, `crates/rpc-http/src/lib.rs`
- `crates/parity-cli/Cargo.toml`, `crates/parity-cli/src/main.rs`
- `docs/PARITY_ACCEPTANCE.md`, `docs/PARITY_MATRIX.md`
- `fixtures/m6/runtime_limits.json`, `fixtures/m6/range_cases.json`, `fixtures/m6/PROVENANCE.md`

Keep and requirement coverage to verify:
1. RU-002 / RU-003 M6 runtime/RPC upgrade.
2. PM-CLIENT-001 / PM-CLIENT-002 remain KEEP: constructor inertness, defaults/limits, lifecycle/close, bounded requests, signed requests, shared operation budget, cancellation and resource cleanup.
3. PM-CATALOG-017 remains KEEP: one non-resettable SeriesBatch request budget is preserved and re-exposed from the existing validated plan; the candidate explicitly does **not** claim multi-endpoint host fallback orchestration.
4. Check cancellation under runtime close, cache/prefetch cleanup, in-flight prefetch cancellation, concurrency admission, loopback-only binding, parser bounds, byte-range 206/400/416 and accepted-connection cleanup.
5. Inspect Cargo.lock, dependency license/advisory checks, unsafe/panic policy, fixture provenance and all changes for copied upstream/Go source, secrets or real user/media data.

## Verified CI

For exact final PR head `3af2991693a6ccf01702133025272fad62596cf2`, Rust Fast CI run `47845011043`, job `146718365276`, completed/success with the run head SHA equal to the final PR head. These required steps all succeeded:
- release panic/unsafe policy
- Format
- Clippy
- Build
- Test
- dependency license and advisory checks

The workflow's M0-seed reporting step was skipped as expected for this workspace. Local `cargo`, `rustc` and `rustfmt` were unavailable to the Developer environment; do not treat a local test as having been run.

Earlier exact-SHA CI failures were repaired without lowering gates:
- `0b97bd8c6c874d556fd8074941dec70691df116e` / run `47842770130`: rustfmt only; applied CI rustfmt diff to all three Rust sources in one batch.
- `6e597fd93b3c3733977de9bcd316701c50bcbaa1` / run `47843264321`: Format/Clippy/Build passed; one overload/shutdown test observed TCP ConnectionReset after the peer rejected unread request bytes. The test was changed to require the complete 503 response (including error body) before tolerating that reset.
- Code SHA `71f50e9ce660a0d07f69a0ce71215c8864c5f70c` / run `47843882363`: all required steps passed.
- Acceptance-ledger-only final head `3af2991693a6ccf01702133025272fad62596cf2` / run `47845011043`: all required steps passed.

## Explicit limits; do not upgrade them into acceptance claims

- No production RoundTripper/socket-pool adapter is implemented in M6; `ManagedRoundTripper::close` is validated using a fake.
- ProfileStore persistence stays at the existing M1/M2 host boundary. Signed operation dispatch reuses existing `V103Signer` and injected `SignatureBackend`; the runtime does not own/persist signing credentials or cache signing material.
- Media access is a host-owned `MediaSource`; it must provide a seekable reader (the host may adapt M5 `CencReader`) and cooperate with cancellation.
- PM-CATALOG-017's plan/parser/budget contract remains, including a single operation-wide request budget helper; no production multi-endpoint host fallback orchestration is claimed.
- Fixtures are synthetic/offline. No live-upstream, production media, DRM playback, physical-device or performance/RSS claim.
- PM-FIXTURE-029 global fixture audit remains pending.
- AUD-M0-002 remains a mandatory pre-public-release source-rights gate.

The acceptance ledger records candidate CI evidence; Auditor and Reviewer are still PENDING. This handoff is not an audit decision and does not authorize merge. Record findings against the exact final PR head and return any remediation to the Developer on the same M6 branch. Do not self-review or merge.
