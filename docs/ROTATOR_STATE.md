# ROTATOR_STATE — single source of truth

state_version: 2
status: M6_AUDIT_READY
role: AUDITOR
mode: M6_REMEDIATION_HANDOFF
milestone: M6
work_item_id: M6-RUNTIME-RPC-001
failure_group_id: M6-RUNTIME-RPC-001
execution_profile: BATCHED_MILESTONE_SINGLE_BRANCH
authorization_to_resume: true
same_root_failure_streak: 0

# The entire previous state ledger is preserved byte-for-byte in the archive below.
# This file is the compact live checkpoint; do not treat archived checkpoints as current facts.
state_history_archive:
  path: docs/ROTATOR_STATE_HISTORY_2026-12-07.md
  preserved_previous_blob_sha: 80e1dd9fd3c7bec34a72f5f79aa68cb0660b230a
  archival_method: SAME_GIT_BLOB_RELINKED_IN_TREE
  note: >-
    The previous 564107-character state ledger is preserved exactly as a second Git tree entry.
    No historical checkpoint or counter content was rewritten or discarded during compaction.

automation_policy:
  source: docs/ROTATOR_AUTOMATION_POLICY.md
  effective_main_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
  legacy_six_failure_fuse: RETIRED
  same_root_failure_switch_threshold: 2
  cumulative_deep_replan_threshold: null
  authorization_to_resume_is_gate: false

# Historical counters are preserved exactly from the prior live checkpoint.
# The two intermediate CI failures below were engineering failures, not infrastructure failures.
root_attempt_count: 131
strategy_switch_count: 12
infra_failure_count: 1
last_deep_replan_at_root_attempt_count: 131

base_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
code_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
patch_sha: null
acceptance_doc_sha: 5312f08b8d3c6fafbc6e1dc5c3605edec4efd6ed
candidate_pr_number: 6
candidate_branch: rotator/m6-runtime-rpc-20261207
candidate_pr_state: OPEN_UNMERGED
candidate_pr_base_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
candidate_pr_head_sha: 516caca19f0f56db717b34391c55dab14d47aaa9

candidate_ci:
  workflow: Rust Fast CI
  run_id: 47870755747
  job_id: 146809238739
  head_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
  status: completed
  conclusion: success
  test_count: 221
  failed_tests: 0
  required_steps:
    - Verify release panic and unsafe policy
    - Format
    - Clippy
    - Build
    - Test
    - Dependency license and advisory checks
  dependency_check: advisories=ok; bans=ok; licenses=ok; sources=ok

exact_pr_head_ci:
  workflow: Rust Fast CI
  run_id: 47871065709
  job_id: 146810358152
  head_sha: 516caca19f0f56db717b34391c55dab14d47aaa9
  status: completed
  conclusion: success
  test_count: 221
  failed_tests: 0
  required_steps:
    - Verify release panic and unsafe policy
    - Format
    - Clippy
    - Build
    - Test
    - Dependency license and advisory checks
  dependency_check: advisories=ok; bans=ok; licenses=ok; sources=ok

candidate_ci_history:
  - head_sha: 3358c03ec977c29305bb5723d42aa973c366bc1f
    run_id: 47869924653
    job_id: 146806329748
    conclusion: failure
    failed_step: Format
    disposition: Rustfmt diff applied to next candidate; not an infrastructure failure.
  - head_sha: 8fd9f28a3df152a473de86b32b228dd63b0223ad
    run_id: 47870260391
    job_id: 146807517114
    conclusion: failure
    failed_step: Clippy
    root_causes:
      - identical fake transport response branches
      - synthetic rejection codes 263175/263176 incorrectly typed as u16
    disposition: branches consolidated and test response codes widened to u32; current code and exact PR head workflows both passed.

audit_sha: 2991c15a473de6e756fedc94ab0eba7146e77519
previous_audit_sha: a096cb9303e42d26269625da9bde3be5d62e96af
reviewed_sha: null
reviewer_disposition: AUDITOR_PENDING; developer candidate and exact-SHA CI evidence are ready for independent re-audit; no Reviewer decision exists.

latest_audit_report:
  path: audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-0124dded.md
  report_blob_sha: 2991c15a473de6e756fedc94ab0eba7146e77519
  report_commit_sha: 31f830fde82d1f9a674b1d558bbc8e3d46fc00c5
  audited_code_sha: aafd75d97d59eb66dc9abe230b131a0e5c5fde6f
  audited_pr_head_sha: 0124dded0a14a9887c0c5af08ab34267295b037f
  decision: AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER
  p0: 0
  p1: 1
  p2: 1
  open_p1: [AUD-M6-006]
  open_p2: [AUD-M6-007]
  verified_fixed: [AUD-M6-001, AUD-M6-004, AUD-M6-005]
  historical_for_current_candidate: true
  next_role_after_developer_handoff: AUDITOR

latest_handoff:
  path: handoffs/M6-RUNTIME-RPC-001-2026-12-07-developer-to-auditor-516caca.md
  handoff_blob_sha: fe6d8269d524ea89955a96138a4df4d4b47ab4f4
  handoff_commit_sha: 9dfcab28b963ca2bd813fb5039272dfa58df3828
  committed_with_state: false
  next_role: AUDITOR

candidate_findings:
  P0: []
  P1:
    - id: AUD-M6-006
      summary: SeriesBatch path did not classify v1.0.3 device rejection or perform bounded operation-level recovery.
      developer_candidate_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
      developer_evidence: Both codes classify before parsing; one-shot host-mediated recovery; entire plan retry under same request budget; repeated rejection and exhaustion tests.
      independent_status: PENDING_AUDITOR_RECHECK
      required: >-
        Independently verify BaseResp StatusCode 263175 and 263176 precedence; typed rejection;
        partial-row discard; at-most-once atomic identity recovery; complete-plan restart; and the
        same aggregate request budget across preflight, recovery, retry and all fallback requests.
  P2:
    - id: AUD-M6-007
      summary: SeriesBatch preflight dropped anonymous guest cookies and repeated activation without heartbeat/state reuse.
      developer_candidate_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
      developer_evidence: Allowlisted Set-Cookie propagation; explicit host lifecycle contract for heartbeat attempt/success persistence and activation reuse; deterministic synthetic tests.
      independent_status: PENDING_AUDITOR_RECHECK
      required: >-
        Independently verify cookie parsing and allowlist, host contract semantics, heartbeat
        callback/timestamp ordering, activation reuse for unchanged identities, and host concurrency
        requirements. Confirm remaining production host integration boundaries are accurately disclosed.
  verified_fixed:
    - AUD-M6-001: typed one-shot SeriesBatch operation, aggregate budget and real fallback integration tests.
    - AUD-M6-004: corrected parity document paths in candidate Rotator prompt.
    - AUD-M6-005: removed stale hard-coded current failure count from candidate automation policy.

retained_KEEP: [PM-CLIENT-001, PM-CLIENT-002, PM-CATALOG-017]
retained_open_gates: [PM-FIXTURE-029_GLOBAL_AUDIT, AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE]
merge_authorized: false
release_authorized: false
branch_cleanup: NOT_REQUIRED; PR #6 remains open/unmerged and no refs were deleted or repointed.
local_rust_toolchain: UNAVAILABLE_CI_ONLY
background_worker: NONE

next_task: >-
  Independent AUDITOR: re-fetch the complete exact PR #6 HEAD 516caca19f0f56db717b34391c55dab14d47aaa9,
  candidate code SHA 3dfab0ef403f4f5431074613487085cad763b3a8, append-only acceptance evidence and both
  exact-SHA Rust Fast CI runs (47870755747 for code; 47871065709 for final PR HEAD). Re-audit
  AUD-M6-006 and AUD-M6-007 plus the full cumulative PR diff, all KEEP/source/license/security/
  resource/concurrency/cancellation boundaries. Do not trust developer assertions as audit findings.
  If any P0/P1 remains, return the complete set to DEVELOPER for one remediation batch on the same
  M6 branch/PR. Only if P0/P1 are independently zero may a separate REVIEWER decide acceptance.
  Do not merge, tag, release or create the next Milestone.

Next-session marker: CORE_NEXT_SESSION_TRIGGER_8246
