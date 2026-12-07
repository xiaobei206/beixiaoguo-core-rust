# ROTATOR_STATE — single source of truth

state_version: 2
status: M6_REMEDIATION_REQUIRED
role: DEVELOPER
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

audit_sha: 78c1c1acef504ddd711f9676f7b63c8921d209ab
previous_audit_sha: 2991c15a473de6e756fedc94ab0eba7146e77519
reviewed_sha: null
reviewer_disposition: NOT_READY_P0_P1_OPEN; independent Reviewer must wait for a new audited SHA.

latest_audit_report:
  path: audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-516caca.md
  report_blob_sha: 78c1c1acef504ddd711f9676f7b63c8921d209ab
  report_commit_sha: a362f79fa9bd7334e496580705bc85010e0a5223
  audited_code_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
  audited_pr_head_sha: 516caca19f0f56db717b34391c55dab14d47aaa9
  decision: AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER
  p0: 0
  p1: 2
  p2: 2
  open_p1: [AUD-M6-008, AUD-M6-009]
  open_p2: [AUD-M6-007, AUD-M6-010]
  verified_fixed: [AUD-M6-001, AUD-M6-004, AUD-M6-005, AUD-M6-006]
  next_role_after_audit: DEVELOPER

latest_handoff:
  path: handoffs/M6-RUNTIME-RPC-001-2026-12-07-auditor-to-developer-516caca.md
  handoff_blob_sha: c498a872ec6f26b663f9acd8f66c1b3a25c56b44
  handoff_commit_sha: a362f79fa9bd7334e496580705bc85010e0a5223
  committed_with_state: false
  next_role: DEVELOPER

candidate_findings:
  P0: []
  P1:
    - id: AUD-M6-008
      summary: Recovery host reuses rejected profile's local anonymous identity material and stale lifecycle metadata.
      developer_candidate_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
      independent_status: OPEN
      required: >-
        Generate a fresh anonymous profile with secure entropy for recovery; regenerate cdid,
        openudid, clientudid, oaid and req_id; reset stale cookies, EGDI, heartbeat and registration
        metadata; set Go-compatible timestamps; and test the actual registration request body.
    - id: AUD-M6-009
      summary: Heartbeat treats every 2xx as success without classifying/parsing body or checking identity.
      developer_candidate_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
      independent_status: OPEN
      required: >-
        Classify v1.0.3 rejections, parse the heartbeat registration envelope, require the same
        identity pair, refresh EGDI and allowlisted cookies only on valid response, and never persist
        successful-heartbeat time for malformed, rejected, mismatched or failed exchanges.
  P2:
    - id: AUD-M6-007
      summary: Guest cookie propagation and host lifecycle contract are partially implemented; heartbeat response semantics remain open under AUD-M6-009.
      independent_status: PARTIALLY_FIXED_OPEN
      required: >-
        Preserve validated cookie allowlist and activation reuse; finish heartbeat semantics and
        retain explicit host-owned durable ProfileStore/scheduler boundary in documentation.
    - id: AUD-M6-010
      summary: Test lifecycle host holds global mutex while network callbacks execute.
      independent_status: OPEN
      required: >-
        Release the state lock around callbacks, then compare generation and atomically commit;
        add concurrent same-generation recovery and cancellation tests.
  verified_fixed:
    - AUD-M6-001: typed one-shot SeriesBatch operation, aggregate request budget and real fallback integration tests.
    - AUD-M6-004: corrected parity document paths in dynamic Rotator prompt.
    - AUD-M6-005: removed stale historical failure-count literal from automation policy.
    - AUD-M6-006: 263175/263176 classification, typed one-shot recovery, full-plan retry and shared-budget regression coverage.


retained_KEEP: [PM-CLIENT-001, PM-CLIENT-002, PM-CATALOG-017]
retained_open_gates: [PM-FIXTURE-029_GLOBAL_AUDIT, AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE]
merge_authorized: false
release_authorized: false
branch_cleanup: NOT_REQUIRED; PR #6 remains open/unmerged and no refs were deleted or repointed.
local_rust_toolchain: UNAVAILABLE_CI_ONLY
background_worker: NONE

next_task: >-
  DEVELOPER: perform one complete remediation batch on the existing M6 branch
  rotator/m6-runtime-rpc-20261207 and PR #6 only. Close AUD-M6-008 and AUD-M6-009 P1 blockers,
  finish the remaining AUD-M6-007 lifecycle contract, and fix AUD-M6-010 lock-across-I/O test
  adapter behavior. Preserve PM-CLIENT-001, PM-CLIENT-002 and PM-CATALOG-017; retain host-owned
  durable ProfileStore and MediaSource boundaries as explicitly disclosed integration contracts.
  Update tests, synthetic fixtures/provenance and PARITY_ACCEPTANCE as needed without reducing
  assertions. Complete the whole batch before one PR update. Verify the new exact PR-head SHA with
  required Rust Fast CI and all relevant checks, then persist a developer-to-auditor handoff.
  The next role is independent AUDITOR. Do not merge, tag, release, create another branch or PR,
  or reset historical counters. Local Rust toolchain remains unavailable unless re-verified.


Next-session marker: CORE_NEXT_SESSION_TRIGGER_8246

latest_auditor_checkpoint:
  audited_at: 2026-12-07
  branch: rotator/m6-runtime-rpc-20261207
  pr_number: 6
  pr_state: OPEN_UNMERGED
  base_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
  code_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
  pr_head_sha: 516caca19f0f56db717b34391c55dab14d47aaa9
  audit_report: audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-516caca.md
  audit_report_blob_sha: 78c1c1acef504ddd711f9676f7b63c8921d209ab
  audit_handoff: handoffs/M6-RUNTIME-RPC-001-2026-12-07-auditor-to-developer-516caca.md
  audit_commit_sha: a362f79fa9bd7334e496580705bc85010e0a5223
  code_ci_run: 47870755747
  code_ci_head_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
  pr_head_ci_run: 47871065709
  pr_head_ci_head_sha: 516caca19f0f56db717b34391c55dab14d47aaa9
  p0: 0
  p1: 2
  p2: 2
  reviewer: NOT_READY
  merge_authorized: false
  release_authorized: false
