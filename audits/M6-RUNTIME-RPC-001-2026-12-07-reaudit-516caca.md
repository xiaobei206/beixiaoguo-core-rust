# M6 Runtime/RPC independent re-audit — PR #6 exact head 516caca

Audit date: 2026-12-07  
Role: independent AUDITOR  
Decision: **AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER**  
P0: 0 · P1: 2 · P2: 2

## 1. Live inventory and evidence

Repository: `xiaobei206/beixiaoguo-core-rust`

| Item | Live value |
|---|---|
| `main` | `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc` |
| `rotator-state` at audit start | `e168e43538b8cc1e6dfae7ffb3d0b91f3f8cbedc` |
| Active M6 branch | `rotator/m6-runtime-rpc-20261207` |
| PR | [#6](https://github.com/xiaobei206/beixiaoguo-core-rust/pull/6), OPEN, not merged |
| PR base | `ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc` |
| PR head / audited candidate | `516caca19f0f56db717b34391c55dab14d47aaa9` |
| Code candidate parent | `3dfab0ef403f4f5431074613487085cad763b3a8` |

The live branch inventory contains only the two resident refs and the single active M6 work branch. No historical branch ref is being treated as active, and branch deletion is not a gate. The PR has no submitted review or review-thread records. No merge, tag, or release action was taken.

### Exact-SHA CI

| Evidence SHA | Run / job | Result |
|---|---|---|
| Code candidate `3dfab0ef403f4f5431074613487085cad763b3a8` | Rust Fast CI run `47870755747`, job `146809238739` | completed / success |
| Final PR head `516caca19f0f56db717b34391c55dab14d47aaa9` | Rust Fast CI run `47871065709`, job `146810358152` | completed / success |

Both run records identify their respective exact `head_sha`; all required steps—release panic/unsafe policy, Format, Clippy, Build, Test, and dependency license/advisory—completed successfully. Cargo-deny advisories, bans, licenses and sources were all successful. The final PR-head job log contains 221 passing tests and zero failures (sum of workspace test-binary summaries). The final PR workflow is an `event=pull_request` run; its runner log checks out GitHub's synthetic PR merge ref `e9fc5fa4783703924763ef15331d5fa8d219b279`, while the run API reports the PR head SHA as `516caca...`. This distinction is recorded rather than presenting the merge-ref checkout as a direct branch checkout. The separate code-candidate run is also successful and reports exact code SHA `3dfab0...`.

The state declares the local Rust toolchain unavailable. No local `cargo`, `rustc`, `rustfmt`, build, test, or Clippy execution is claimed by this audit.

Pinned Go reference inspected at `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`, including `device.go` and `device_recovery.go`.

## 2. Cumulative diff and KEEP review

Inspected the complete PR patch and current candidate sources for all 15 changed paths: workspace manifests/lockfile; `core-runtime`; `rpc-http`; `parity-cli`; M6 synthetic fixtures/provenance; `PARITY_MATRIX`, `PARITY_ACCEPTANCE`, automation policy and Rotator prompt.

The implementation scope matches the M6 work item: bounded operation leases/cancellation, bounded TTL/LRU cache, bounded/deduplicated prefetch, typed SeriesBatch execution with one shared request budget, and opt-in loopback HTTP/media Range service. Rust unsafe code is forbidden in the new runtime/RPC crates. The RPC uses loopback-only bind validation, a per-server random bearer capability, bounded HTTP parsing/body/chunk limits, host/origin checks for mutating routes, bounded Runtime connection admission, caller-owned seekable media, byte-range streaming, and shutdown cancellation. Synthetic fixture provenance is recorded and does not claim live-source provenance.

The retained KEEPs remain present: `PM-CLIENT-001`, `PM-CLIENT-002`, and `PM-CATALOG-017`. The SeriesBatch executor now shares one non-resettable request budget across registration/activation, ordered chunks, API host backup, legacy fallback, recovery and a full-plan retry. The executor classifies both v1.0.3 rejection codes before parsing, drops partial rows by restarting the aggregation loop, permits one recovery, and returns terminal failure on a repeated rejection. Existing regression tests cover both codes, repeated rejection and exhausted-budget behavior.

The candidate explicitly discloses that durable ProfileStore persistence, host heartbeat scheduling, MediaSource adaptation and a production socket/transport adapter remain host integration boundaries. It does not claim production network, live media, DRM, real-device, measured RSS or playback validation. `PM-FIXTURE-029` global audit and `AUD-M0-002` pre-public-release rights gate remain open.

## 3. Prior findings re-evaluated

### AUD-M6-001 — VERIFIED_FIXED

The former phase-directed budget wrapper has been replaced by a typed, one-shot `CatalogSeriesBatchOperation`. One `RequestBudget` instance is retained across device preflight, all chunks, API-host fallback, legacy fallback, a single identity recovery and full-plan retry. The fake RoundTripper integration test exercises registration, activation, two chunks and both fallback forms under a six-exchange budget; exhaustion tests prove no subsequent fallback is sent. The old requirement is closed for this candidate.

### AUD-M6-004 — VERIFIED_FIXED

The dynamic Rotator prompt references the actual `docs/PARITY_MATRIX.md` and `docs/PARITY_ACCEPTANCE.md` paths, not the old root-level paths.

### AUD-M6-005 — VERIFIED_FIXED

The automation policy no longer embeds the historical literal failure count. The live historical counters remain unchanged at `root_attempt_count=131`, `strategy_switch_count=12`, and `infra_failure_count=1`.

### AUD-M6-006 — VERIFIED_FIXED

The SeriesBatch chunk path now calls `is_v103_device_rejection` before the ordinary response parser. The helper accepts only 2xx responses, preserves top-level nonzero-code precedence, and identifies BaseResp statuses 263175 and 263176. The executor converts this to a typed rejection, allows one host-mediated recovery, clears partial aggregation by restarting the outer chunk loop, and reuses the same operation budget. Tests cover both statuses, terminal second rejection, and recovery budget exhaustion. This closes the original missing-classification/retry finding. The new identity-material requirements are recorded separately below.

### AUD-M6-007 — PARTIALLY_FIXED; REMAINS OPEN (P2)

The candidate now merges only the allowlisted anonymous cookies and exposes a host lifecycle contract for heartbeat-attempt/success timestamps and activation reuse. Tests cover cookie propagation, host-scheduled timestamps and reuse of an already activated identity. However, those tests do not establish all lifecycle/concurrency semantics: the fake host holds its state mutex while callbacks perform network actions (see AUD-M6-010), and heartbeat response validation is missing (see AUD-M6-009). The old finding is not fully closed.

## 4. New and remaining findings

### AUD-M6-008 — P1 — Recovery reuses the rejected profile's local identity material

**Location:** `crates/core-runtime/src/lib.rs:1009-1015`; test host `crates/core-runtime/src/lib.rs:2187-2197`; model fields `crates/core-model/src/device.rs:120-190`.

**Evidence:** The Register action clones the supplied profile and clears only `device_id`, `install_id`, and `klink_egdi`. It does not regenerate `cdid`, `openudid`, `clientudid`, `oaid`, or `req_id`; it also retains old creation/registration/heartbeat metadata unless a host replaces them. The provided recovery test host starts with `rejected.clone()`, clears the server-side identity and guest cookies, and passes that profile to the registration callback. Its fake transport returns a different server DeviceID/InstallID regardless of the local identity material in the registration request. The test therefore proves only that the server pair changes; it does not prove that a genuinely new anonymous profile is created.

The pinned Go implementation does not merely clear the remote ID pair: `NewAnonymousDeviceProfile` reads 72 bytes from `crypto/rand` and creates fresh CDID, OpenUDID, ClientUDID, OAID and RequestID values; `replaceDeviceProfile` registers that new profile and sets a new `RegisteredAt` timestamp before atomic persistence.

**Impact:** A recovery can submit the same locally generated installation identity material that was associated with the rejected profile. It can also carry stale heartbeat timestamps or registration metadata into a replacement. A changed server DeviceID/InstallID pair alone does not establish parity with the Go recovery operation or a fresh anonymous profile.

**Required fix:** Define an explicit fresh-profile creation boundary for recovery (cryptographically secure, injectable entropy for deterministic tests is acceptable). Require fresh values for all five local identity fields, preserve only the device descriptor/schema as intended, reset guest cookies/EGDI and heartbeat/registration state, and set `created_at` / `registered_at` according to the pinned Go semantics. Reject a recovery candidate whose local identity fields are unchanged from the rejected profile. Extend the fake transport to inspect the registration request body and assert every local identity field is fresh and bounded; assert stale timestamps/cookies do not leak into the replacement. Keep the atomic host persistence and existing one-shot shared-budget behavior.

### AUD-M6-009 — P1 — Heartbeat accepts any 2xx response without parsing or identity validation

**Location:** `crates/core-runtime/src/lib.rs:1032-1044`; fake response `crates/core-runtime/src/lib.rs:2000-2006`; host timestamp handling `crates/core-runtime/src/lib.rs:2148-2154).

**Evidence:** The Heartbeat action checks only that HTTP status is 2xx, merges allowlisted response cookies, validates the unchanged local profile, and returns it. It never inspects `response.body`, calls `is_v103_device_rejection`, parses the registration-shaped heartbeat response, checks that returned DeviceID and InstallID exactly match the current profile, or updates `klink_egdi` from a nonempty response value. The fake heartbeat endpoint returns `{"success":true}`; the lifecycle host treats any successful callback as a successful heartbeat and sets `last_device_heartbeat_at`.

The pinned Go implementation calls the shared response reader (which classifies v1.0.3 device rejection), parses the response as a registration result, requires the exact existing DeviceID/InstallID pair, updates EGDI when supplied, captures allowlisted cookies, and only then stores the successful-heartbeat timestamp. Heartbeat errors are best-effort and do not count as successful refreshes.

**Impact:** A 2xx rejection envelope, malformed response, or response carrying a different identity pair can be accepted as a valid heartbeat. The host can persist a success timestamp for a refresh that never succeeded, suppressing a needed retry for the heartbeat interval and retaining stale guest state. The existing synthetic test currently reinforces the invalid behavior by returning an unrelated `success:true` body.

**Required fix:** Apply the shared v1.0.3 rejection classification before parsing; parse the documented heartbeat response; require the returned identity pair to equal the current profile; update EGDI only when valid and nonempty; merge only valid allowlisted cookies; and report success to the host only after all checks pass. Keep Go-compatible best-effort semantics: persist the attempt before I/O, but do not advance the successful timestamp on parse/rejection/identity mismatch/transport failure. Add tests for 263175/263176, malformed JSON, missing or mismatched IDs, valid same-identity refresh, EGDI update, allowlisted cookies, and timestamp persistence ordering.

### AUD-M6-010 — P2 — Lifecycle test host holds its global mutex across network callbacks

**Location:** `crates/core-runtime/src/lib.rs:2135-2153` and `2174-2197`; host contract at the top of the same file explicitly says implementations should coordinate concurrent rotations without holding a global profile lock over I/O.

**Evidence:** `prepare_profile` acquires `self.state` and retains the `MutexGuard` while it invokes Register, Heartbeat and Activate callbacks. `recover_rejected_profile` likewise retains the guard while it invokes the registration callback. These callbacks perform the actual unsigned HTTP exchanges through the runtime. This test host is the only concrete lifecycle adapter in the candidate and it violates the concurrency rule documented by its own trait contract.

**Impact:** The fake implementation serializes unrelated lifecycle operations across I/O and can block or deadlock if callback behavior re-enters state access. Its single-threaded tests cannot establish the intended compare-and-swap / generation-aware recovery behavior for concurrent operations.

**Required fix:** Snapshot the profile and generation under lock, release the mutex before invoking network callbacks, then reacquire it and atomically compare/commit. Add deterministic concurrent tests for two operations rejecting the same generation, a concurrent winning replacement, cancellation during registration, and no lock held across callbacks. Preserve the one-registration-per-rejected-generation guarantee.

## 5. Overall decision and required handoff

The candidate has no P0 finding. The typed SeriesBatch path, aggregate request budget, cookie allowlist, loopback RPC boundaries, fixture provenance and required CI checks show substantial progress. Nevertheless, **AUD-M6-008 and AUD-M6-009 are P1 blockers**, with AUD-M6-007 still partially open and AUD-M6-010 as a P2 concurrency/test-quality finding. The candidate is therefore **not ready for independent REVIEWER acceptance** and must not be merged.

Return one remediation batch to DEVELOPER on the existing `rotator/m6-runtime-rpc-20261207` branch and PR #6. Do not create another branch/PR. The new candidate SHA must receive fresh exact-SHA CI and then a fresh independent audit. The historical counters are not changed by this audit. No production code or tests were modified by the AUDITOR.

