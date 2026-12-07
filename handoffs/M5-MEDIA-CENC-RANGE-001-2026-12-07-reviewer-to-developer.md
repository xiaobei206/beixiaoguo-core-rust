# M5 reviewer-to-developer handoff

Date: 2026-12-07
Repository: `xiaobei206/beixiaoguo-core-rust`
Role: DEVELOPER
Work item / failure group: `M5-MEDIA-CENC-RANGE-001`
Milestone: M5 — media / CENC / Byte Range
Branch: `rotator/m5-media-cenc-range-20261207`
Starting branch SHA: `e5c99a51d8f09bd0754a489dc82150191d47773b`
Base: `main` at `e5c99a51d8f09bd0754a489dc82150191d47773b`

## Verified starting state

M4 is already complete; do not reopen or replace PR #4. PR #4 is closed/merged at `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`, independently audited and reviewed at `3f3c41b9422679f897fb4e181ab6d907602f35e8`. Exact code SHA `36acb166f3c40148f941440d512a6366c7cdbd56`, reviewed PR-head SHA and merge SHA CI all completed successfully; each required panic/unsafe, Format, Clippy, Build, Test and dependency license/advisory steps passed. M4's tests are synthetic/offline only and do not imply live-service or physical-device playback.

The live branch list was re-read repeatedly and returned only `main` and `rotator-state`, with no open PRs. This session did not delete/repoint refs; why the previously listed stale refs disappeared is unknown. The single M5 branch above was then created from the exact main SHA. No M5 PR or code candidate exists yet.

## Scope and boundaries

Follow `docs/ROTATOR_AUTOMATION_POLICY.md`, `AGENTS.md`, `docs/ROADMAP.md`, `docs/PARITY_MATRIX.md` and `docs/PARITY_ACCEPTANCE.md`. M5 is one work item, one branch, one complete code-bearing candidate and one PR. Do not split internal modules into branches, PRs, remote micro-commits or sessions.

Allowed code paths: `crates/core-media/**`, `crates/parity-cli/**`, `fixtures/m5/**`. Shared write allowlist: `Cargo.toml`, `Cargo.lock`, `docs/PARITY_ACCEPTANCE.md`. MIT-only package/dependency policy, clean-room restrictions, provenance and synthetic-fixture requirements stay in force. Do not read/copy GPL `lvguo-core` source. Do not use real encrypted media, account material, credentials, device identifiers or production DRM keys in fixtures.

## M5 acceptance work — complete before submitting the candidate

- Inspect the current Cargo workspace, error/result conventions, existing AES dependency usage, test patterns and parity-cli verifier architecture; map the whole M5 scope before editing.
- Build robust MP4 box metadata parsing with checked arithmetic and strict parent/file bounds; reject malformed size fields, overflows, impossible lengths and excessive nesting/resource use. Keep media out of disk.
- Implement CENC AES-CTR handling and chunked decryption with correct counter/byte-offset behavior. Support arbitrary Byte Range and random Seek, including non-zero offsets, partial AES blocks, chunk crossings and sample/IV boundary cases. Keep peak memory bounded and document ownership/zeroization boundaries where key material is transient.
- Add independently authored synthetic encrypted samples/vectors and byte-exact expected outputs. Cover valid/invalid MP4 box trees, overflow and truncation, zero-length/range boundaries, non-zero byte offsets, CTR block crossings, chunk boundaries, random/sequential seek equivalence, short reads, cancellation/error propagation where applicable, bounded-memory behavior and a proof that media bytes are not written to disk.
- Add a real `parity-cli verify-m5` command backed by checked-in fixture data/tests; do not hard-code PASS or claim a Go KEEP where M5 RU-001 is a Rust upgrade.
- Append one M5 candidate row to `docs/PARITY_ACCEPTANCE.md` only after static mapping and exact-SHA CI evidence exist. Do not mark audit/reviewer PASS before independent decisions.

## Batch / validation gates

Before the one candidate commit, review the complete source/test/fixture/verifier diff and all allowed paths. Desired commands: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo build --workspace --all-targets --locked`; `cargo test --workspace --all-targets --locked`; `cargo run -p parity-cli -- verify-m5 fixtures/m5`; plus `cargo deny check` / repository dependency-license-advisory workflow. Current execution environment has `git` but no `cargo` or `rustc`; do not claim local Rust execution. If the toolchain remains unavailable, complete careful static review and submit one complete candidate so GitHub CI can provide exact-SHA evidence.

Only after the complete batch is ready, create/update the single Draft PR for the existing M5 branch, then verify the exact candidate SHA, run, job, status, conclusion and required steps. If CI fails, collect all failing steps/logs and repair the whole known failure group in one remediation commit; the second consecutive same-root failure requires a materially different strategy. Transfer the exact candidate diff/evidence to an independent AUDITOR. DEVELOPER must not self-audit, approve or merge.

Retained future gates: `PM-CATALOG-017` is an M6 KEEP; global `PM-FIXTURE-029` remains pending; `AUD-M0-002` remains mandatory before public Release. M4 production Legacy signing and Android/iOS host CSPRNG wiring were not proven and must not be described as solved by synthetic M5 work.
