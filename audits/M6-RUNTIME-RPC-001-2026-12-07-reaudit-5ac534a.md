# M6 Runtime/RPC independent re-audit — exact PR head 07d0b85

Audit date: 2026-12-07
Role: independent AUDITOR
Decision: AUDIT_PASS_WITH_P2_FOLLOW_UP
P0: 0 · P1: 0 · P2: 1

## 1. Live inventory and audited SHAs

| Item | Verified live value |
|---|---|
| Repository | xiaobei206/beixiaoguo-core-rust |
| main HEAD | ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc |
| rotator-state HEAD before this report | 33321157d23faf9d67847aa9a88c0b55ece51dc0 |
| Active branch | rotator/m6-runtime-rpc-20261207 |
| PR | #6, OPEN, not merged |
| PR base | main at ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc |
| Code SHA audited | 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8 |
| Final docs-bearing PR head audited | 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be |
| Exact acceptance document on PR | latest branch blob read independently; main acceptance SHA 5bfb4aeb001d3388ca9f960bd07167a729ec7bd1 |
| Pinned Go reference | xiaobei206/beixiaoguo-core at b4e4685d1f41246b2d418c68322853c4b88a3541 |

The live branch inventory contains exactly the two resident refs (main and rotator-state) plus the single active M6 branch. PR #6 is the only open PR found. No branch deletion, force update, merge, tag, or Release action was attempted.

The complete PR comparison from main contains 15 changed paths: Cargo manifests/lockfile, core-runtime, rpc-http, parity-cli, M6 synthetic fixture/provenance, parity matrix/acceptance and Rotator governance documents. The delta since the previous audit of PR head 516caca consists of five commits and changes only Cargo.lock, crates/core-runtime/Cargo.toml and crates/core-runtime/src/lib.rs. The final docs-bearing commit 07d0b85 adds only the M6 candidate row and CI/RCA evidence to docs/PARITY_ACCEPTANCE.md. The rpc-http, parity-cli, fixture files and their prior-reviewed implementations are unchanged since the previous full-diff audit.

## 2. Exact-SHA CI evidence

| Evidence | Run / job | API head_sha | Result |
|---|---|---|---|
| Code candidate 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8 | Rust Fast CI #47881968944 / job 146848818914 | 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8 | completed / success |
| Final PR head 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be | Rust Fast CI #47882683160 / job 146851328630 | 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be | completed / success |

Both run records are pull_request events for PR #6 and report the exact code SHA or exact final PR-head SHA respectively. The workflow checks out GitHub's synthetic PR merge ref (72c2cac for code SHA 5ac534a; 28f01f4 for final head 07d0b85), as expected for pull_request CI; this is not misrepresented as a direct branch checkout. Both jobs show completed/success for the release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks. The decoded job logs total 225 passed / 0 failed across workspace test binaries. cargo-deny reports advisories=ok, bans=ok, licenses=ok, sources=ok. There are no failed steps in either exact-SHA job.

The local Rust toolchain is recorded as unavailable in this execution environment. No local cargo, rustc, rustfmt, build, test or clippy execution is claimed.

## 3. Prior findings independently re-evaluated

### AUD-M6-008 — VERIFIED_FIXED (prior P1)

Recovery now creates a new anonymous profile with 72 bytes from getrandom; deterministic entropy is injectable only for tests. The implementation regenerates CDID, OpenUDID, ClientUDID, OAID and RequestID, retains the device descriptor/schema, clears the server identity pair, EGDI, allowlisted guest cookies, heartbeat timestamps and RegisteredAt, and sets CreatedAt using the GoTime UTC conversion. It rejects a candidate if any local identity field equals the rejected profile.

Evidence:
- crates/core-runtime/src/lib.rs:1307-1363 — getrandom entropy, all five regenerated identifiers, cleared lifecycle state, GoTime UTC creation timestamp and anti-reuse validation.
- crates/core-runtime/src/lib.rs:2648-2687 — deterministic identity-format and reset-state assertions.
- crates/core-runtime/src/lib.rs:2021-2047 and 3071-3139 — recording wrapper delegates to the real V103RegistrationEnvelopeEncoder; the recovery integration test verifies the exact profile entering that encoder, the resulting request-body envelope shape and fresh req_id in the actual registration request URL.
- crates/core-runtime/src/lib.rs:3048-3145 — both 263175 and 263176 rejection paths perform one recovery, require a changed server identity pair, and preserve the shared five-request budget.

This matches the pinned Go NewAnonymousDeviceProfile behavior (device.go:158-184) and the staged replacement semantics (device.go:330-454). The test uses deterministic synthetic entropy and a fake network transport; it does not claim live-upstream registration.

### AUD-M6-009 — VERIFIED_FIXED (prior P1)

Heartbeat no longer treats an arbitrary 2xx as success. It classifies v1.0.3 device rejection before parsing, parses the registration-shaped response, requires the returned DeviceID and InstallID to exactly match the current profile, updates only nonempty EGDI, merges allowlisted guest cookies and returns success only after validation.

Evidence:
- crates/core-runtime/src/lib.rs:1041-1071 — rejection classification, response parsing, exact identity-pair comparison, EGDI refresh and profile validation.
- crates/core-runtime/src/lib.rs:2857-2915 — malformed JSON, both rejection codes, missing ID and mismatched ID are rejected; success timestamp, EGDI and cookies do not advance on these invalid responses.
- crates/core-runtime/src/lib.rs:3248-3307 — valid same-identity heartbeat updates attempt/success time, EGDI and allowlisted cookies; activation is reused rather than repeated.
- The fake transport routes the one-shot heartbeat fixture through /service/2/device_register/, the actual registration/heartbeat path, rather than the activation endpoint. This fixes the prior fixture-routing test failure and is present in the exact audited code SHA.

The behavior matches the pinned Go heartbeat flow (device.go:518-575) and V103 endpoint/parser semantics (v103_device.go:59-75, 106-149).

### AUD-M6-010 — VERIFIED_FIXED (prior P2)

The lifecycle test adapter no longer holds its state mutex across Register, Heartbeat, Activate or recovery callbacks. It snapshots profile/generation while locked, performs callbacks without the lock, then reacquires and commits only after generation and identity comparisons. Same-generation recovery uses a Condvar single-flight; concurrent waiters reuse the winning replacement.

Evidence:
- crates/core-runtime/src/lib.rs:2360-2502 — registration/heartbeat/activation snapshots, callback execution outside locks, attempt-before-I/O behavior and generation-checked commits.
- crates/core-runtime/src/lib.rs:2504-2624 — fresh-candidate validation, generation-scoped single-flight, unlocked registration callback and compare-and-commit.
- crates/core-runtime/src/lib.rs:2691-2811 — callback re-entry proves no lifecycle mutex is held; concurrent same-generation rejects share one registration and the same committed profile.
- crates/core-runtime/src/lib.rs:2814-2854 — failed/canceled registration is not committed and a later retry can succeed.

This verifies the previously requested concurrency proof for the in-memory test adapter. Durable ProfileStore persistence, production scheduler and cookie persistence remain explicitly host-owned integration responsibilities; this PR does not claim to provide a production host adapter.

## 4. Remaining finding

### AUD-M6-007 — P2 — allowlisted cookie handling still differs from Go

**Location:** crates/core-runtime/src/lib.rs:1268-1305.

The code filters the Set-Cookie header case-insensitively, but compares the cookie name itself against lowercase literals without normalizing it. It also accepts an empty allowlisted value and writes it over an existing value. For an invalid allowlisted value (>4096 bytes, control characters or semicolon), it returns a lifecycle error instead of ignoring that cookie.

The pinned Go implementation in device.go:577-595 lowercases cookie names and ignores empty or invalid values, preserving the previous profile value. Therefore an uppercase/mixed-case allowlisted cookie is dropped by Rust, an empty cookie can erase existing state, and an invalid cookie can make an otherwise valid heartbeat/register response fail. Current Rust tests cover normal lowercase, nonempty allowlisted cookies and exclude unrelated cookie names, but do not cover these variants.

**Impact:** This is a bounded P2 compatibility/availability discrepancy in guest-cookie propagation. It does not invalidate the repaired identity regeneration, heartbeat identity check or concurrent recovery logic, but AUD-M6-007 is not fully closed.

**Required follow-up:** Normalize allowlisted cookie names using ASCII case-insensitive matching; ignore empty or invalid cookie values without clearing an existing value or failing an otherwise valid lifecycle response; add synthetic tests for uppercase/mixed-case names, empty values and invalid values, including preservation of existing cookies. Keep the allowlist limited to ttreq, store-region and store-region-src.

P2 disposition is for the independent Reviewer. The Reviewer may accept it only with an explicit owner, target Milestone and verification condition, or return it to Developer. It is not marked fixed here.

## 5. Scope, KEEP, resource and provenance review

- Retained KEEPs verified in the current candidate: PM-CLIENT-001, PM-CLIENT-002 and PM-CATALOG-017. The SeriesBatch path retains one non-resettable operation budget across preflight, chunks, fallbacks, one identity replacement and the full-plan retry. Existing aggregate/fallback tests remain in the unchanged code; remediation recovery tests prove budget exhaustion does not reset.
- M6 scope remains the ROADMAP scope: core-runtime, rpc-http and parity-cli. No extra internal slice branch or PR exists. The cumulative diff is the 15-path M6 candidate listed above.
- The prior full-diff audit rechecked the bounded Runtime, loopback-only RPC listener, parser/body/chunk limits, Runtime-backed connection admission, seekable caller-owned media, byte-range 206/416 handling and shutdown. None of those files changed in the five-commit remediation delta.
- M6 fixtures are documented as hand-authored synthetic/offline inputs in fixtures/m6/PROVENANCE.md. No live response, account identifier, cookie, token, credential, signing secret, media payload or DRM KeyMaterial is embedded.
- MIT-only dependency/advisory/source checks pass in both exact-SHA workflows. PM-FIXTURE-029 global fixture audit and AUD-M0-002 pre-public-release source-rights gate remain open.
- The candidate explicitly discloses no production socket adapter, durable ProfileStore implementation, heartbeat scheduler, production MediaSource adapter, live-upstream verification, physical-device verification, playback validation or measured RSS. These limitations remain boundaries, not evidence of production completion.

## 6. Independent decision and handoff

P0=0 and P1=0. The two former P1 findings AUD-M6-008 and AUD-M6-009 are verified fixed; AUD-M6-010 is verified fixed. AUD-M6-007 remains one P2 follow-up for cookie parity. The candidate is suitable for independent REVIEWER consideration under the repository policy that allows a P2 to be accepted only with a named owner, target Milestone and verification condition.

Decision: AUDIT_PASS_WITH_P2_FOLLOW_UP
Next role: REVIEWER
PR #6 remains OPEN and UNMERGED. No approval, merge, tag or Release is performed or authorized by this audit.
