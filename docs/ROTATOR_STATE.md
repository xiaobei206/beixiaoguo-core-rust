# ROTATOR_STATE — single source of truth

state_version: 2
status: M6_AUDIT_RETURN_TO_DEVELOPER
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

# Historical counters are immutable: retain exact live values, no reset.
root_attempt_count: 131
strategy_switch_count: 12
infra_failure_count: 1
last_deep_replan_at_root_attempt_count: 131

base_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
code_sha: aafd75d97d59eb66dc9abe230b131a0e5c5fde6f
patch_sha: null
acceptance_doc_sha: 3f4c82c1935556a647607020421bcbe436937b6f
candidate_pr_number: 6
candidate_branch: rotator/m6-runtime-rpc-20261207
candidate_pr_state: OPEN_UNMERGED
candidate_pr_base_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
candidate_pr_head_sha: 0124dded0a14a9887c0c5af08ab34267295b037f

candidate_ci:
  workflow: Rust Fast CI
  run_id: 47862582688
  job_id: 146780311362
  head_sha: aafd75d97d59eb66dc9abe230b131a0e5c5fde6f
  status: completed
  conclusion: success
  required_steps: [panic_unsafe_policy, Format, Clippy, Build, Test, dependency_license_advisory]

exact_pr_head_ci:
  workflow: Rust Fast CI
  run_id: 47862859723
  job_id: 146781297843
  head_sha: 0124dded0a14a9887c0c5af08ab34267295b037f
  status: completed
  conclusion: success
  test_count: 217
  failed_tests: 0
  required_steps: [panic_unsafe_policy, Format, Clippy, Build, Test, dependency_license_advisory]
  caveat: Standalone parity-cli verify-m6 process not separately run locally; local Rust toolchain unavailable.

audit_sha: 2991c15a473de6e756fedc94ab0eba7146e77519
previous_audit_sha: a096cb9303e42d26269625da9bde3be5d62e96af
reviewed_sha: null
reviewer_disposition: AUDIT_RETURN_TO_DEVELOPER; P0=0, P1=1, P2=1; not ready for REVIEWER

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
  next_role: DEVELOPER

latest_handoff:
  path: handoffs/M6-RUNTIME-RPC-001-2026-12-07-auditor-to-developer-0124dded.md
  handoff_blob_sha: 2e2d2d6864dc4a428f83aa2d9214ee840358e723
  handoff_commit_sha: 31f830fde82d1f9a674b1d558bbc8e3d46fc00c5
  committed_with_state: false
  next_role: DEVELOPER

candidate_findings:
  P0: []
  P1:
    - id: AUD-M6-006
      summary: SeriesBatch path does not classify v1.0.3 device rejection or perform bounded operation-level recovery.
      required: >-
        Detect BaseResp StatusCode 263175 and 263176 before parser empty-success handling;
        propagate typed rejection; at-most-once recovery with the same aggregate request budget;
        add deterministic tests for both codes, one replacement/retry, repeated rejection and budget exhaustion.
  P2:
    - id: AUD-M6-007
      summary: SeriesBatch preflight drops anonymous guest cookies and repeats activation without heartbeat/state reuse.
      required: >-
        Propagate validated allowlisted ttreq/store-region/store-region-src values, implement
        due/attempt heartbeat under the same bounded budget or a testable host contract, and
        avoid repeated activation of an unchanged active identity. Add synthetic integration tests.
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
  On the existing M6 branch and PR #6, fix AUD-M6-006 device-rejection classification and
  bounded one-shot recovery under the same total request budget. Also resolve AUD-M6-007 guest
  cookie propagation, heartbeat refresh and repeated activation parity. Add deterministic
  synthetic integration coverage, update the append-only acceptance ledger/handoff, run
  exact-new-SHA CI, and request a fresh independent audit. Do not merge, tag or release.

Next-session marker: CORE_NEXT_SESSION_TRIGGER_8246
