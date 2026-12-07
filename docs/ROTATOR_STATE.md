# ROTATOR_STATE — single source of truth

state_version: 2
status: M6_AUDIT_PASS_P2_FOLLOWUP_PENDING_REVIEW
role: REVIEWER
mode: M6_REVIEWER_HANDOFF
milestone: M6
work_item_id: M6-RUNTIME-RPC-001
failure_group_id: M6-RUNTIME-RPC-001
execution_profile: BATCHED_MILESTONE_SINGLE_BRANCH
authorization_to_resume: true
same_root_failure_streak: 0

# The full previous state ledger is preserved byte-for-byte in the archive below.
# Earlier live checkpoints and the previous auditor checkpoint are retained in this file.
state_history_archive:
  path: docs/ROTATOR_STATE_HISTORY_2026-12-07.md
  preserved_previous_blob_sha: 80e1dd9fd3c7bec34a72f5f79aa68cb0660b230a
  archival_method: SAME_GIT_BLOB_RELINKED_IN_TREE
  note: >-
    The previous 564107-character state ledger is preserved exactly as a second Git tree entry.
    No historical checkpoint or counter content was rewritten or discarded during compaction.

automation_policy:
  source: docs/ROTATOR_AUTOMATION_POLICY.md
  effective_main_sha: eceb2e80c9184b4f6deec47d598444a9045f88a9
  legacy_six_failure_fuse: RETIRED
  same_root_failure_switch_threshold: 2
  cumulative_deep_replan_threshold: null
  authorization_to_resume_is_gate: false

# Historical counters are preserved; no counts were reset or reclassified.
root_attempt_count: 135
strategy_switch_count: 13
infra_failure_count: 1
last_deep_replan_at_root_attempt_count: 135

base_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
code_sha: 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8
patch_sha: null
acceptance_doc_sha: c0228e9229b8af1f120ff401dc85b51652eeb1cb
main_acceptance_doc_sha: 5bfb4aeb001d3388ca9f960bd07167a729ec7bd1
candidate_pr_number: 6
candidate_branch: rotator/m6-runtime-rpc-20261207
candidate_pr_state: OPEN_UNMERGED
candidate_pr_base_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
candidate_pr_head_sha: 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be
candidate_developer_code_sha: 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8
candidate_developer_status: AUDITOR_VERIFIED_P0_P1_ZERO_P2_FOLLOWUP_PENDING_REVIEW

candidate_ci:
  workflow: Rust Fast CI
  run_id: 47881968944
  job_id: 146848818914
  head_sha: 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8
  status: completed
  conclusion: success
  test_count: 225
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
  run_id: 47882683160
  job_id: 146851328630
  head_sha: 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be
  status: completed
  conclusion: success
  test_count: 225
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

  - head_sha: 049a59bbb1c776c7a83052d4a73b6f0661a24fc7
    run_id: 47880951606
    job_id: 146845184650
    conclusion: failure
    failed_step: Format
    classification: ENGINEERING
    disposition: Applied CI formatter diff.
  - head_sha: 1e6911c99e4afd67370ebedc9adf232dc74da38d
    run_id: 47881291316
    job_id: 146846406602
    conclusion: failure
    failed_step: Clippy
    classification: ENGINEERING
    root_causes: [CoreError conversion mismatch in two deterministic entropy closures, unused generation assignment]
  - head_sha: 45495cee7df644f7acad2cf7ae8cfa7681f8cf50
    run_id: 47881442261
    job_id: 146846950666
    conclusion: failure
    failed_step: Clippy
    classification: ENGINEERING
    root_cause: Same CoreError conversion mismatch remained in this candidate; not infrastructure.
  - head_sha: 6a1f3f7a321fd577de4004e4b6fb5c5a1e2d9f71
    run_id: 47881531217
    job_id: 146847263422
    conclusion: failure
    failed_step: Test
    classification: ENGINEERING
    root_cause: Fake heartbeat response was routed to activation URL, but heartbeat POST uses /service/2/device_register/.
    disposition: Fake transport now injects one-shot heartbeat response on actual registration/heartbeat route; activation response is separate.

audit_sha: 34db97115b3cd2a571c250a3ea034460622413c0
previous_audit_sha: 78c1c1acef504ddd711f9676f7b63c8921d209ab
reviewed_sha: null
reviewer_disposition: PENDING_INDEPENDENT_REVIEWER_DECISION; AUD-M6-007 P2 requires explicit owner/target/verification if accepted.

previous_audit_report:
  path: audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-516caca.md
  report_blob_sha: 78c1c1acef504ddd711f9676f7b63c8921d209ab
  report_commit_sha: a362f79fa9bd7334e496580705bc85010e0a5223
  audited_code_sha: 3dfab0ef403f4f5431074613487085cad763b3a8
  audited_pr_head_sha: 516caca19f0f56db717b34391c55dab14d47aaa9
  decision: AUDIT_RETURN_TO_DEVELOPER_P1_BLOCKER
  p0: 0
  p1: 2
  p2: 2

latest_audit_report:
  path: audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-5ac534a.md
  report_blob_sha: 34db97115b3cd2a571c250a3ea034460622413c0
  committed_with_state: true
  audited_code_sha: 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8
  audited_pr_head_sha: 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be
  decision: AUDIT_PASS_WITH_P2_FOLLOW_UP
  p0: 0
  p1: 0
  p2: 1
  open_p1: []
  open_p2: [AUD-M6-007]
  verified_fixed: [AUD-M6-001, AUD-M6-004, AUD-M6-005, AUD-M6-006, AUD-M6-008, AUD-M6-009, AUD-M6-010]
  next_role_after_audit: REVIEWER

previous_handoff:
  path: handoffs/M6-RUNTIME-RPC-001-2026-12-07-developer-to-auditor-5ac534a.md
  handoff_blob_sha: d2b49ec37aa347d6f3e0d926984fb06880ee1148
  handoff_commit_sha: e6900746df1e3aaa015f52a2a02ea7125dd166f0
  next_role: AUDITOR

latest_handoff:
  path: handoffs/M6-RUNTIME-RPC-001-2026-12-07-auditor-to-reviewer-07d0.md
  handoff_blob_sha: 70e817cc099ad237d96d4dbc458e55ff1655c2e0
  committed_with_state: true
  next_role: REVIEWER

candidate_findings:
  P0: []
  P1: []
  P2:
    - id: AUD-M6-007
      summary: Allowlisted guest-cookie semantics still differ from pinned Go behavior.
      independent_status: OPEN_P2_FOLLOWUP
      path: crates/core-runtime/src/lib.rs
      lines: 1268-1305
      evidence: >-
        Cookie names are case-sensitive in Rust, empty allowlisted values overwrite existing values,
        and invalid values fail the lifecycle action; Go lowercases names and ignores empty/invalid values.
      required: >-
        Normalize allowlisted names case-insensitively; ignore empty/invalid values without erasing
        existing state or failing an otherwise valid response; add synthetic uppercase, empty and
        invalid-cookie regression tests.
      reviewer_disposition_required: ACCEPT_WITH_OWNER_TARGET_AND_VERIFICATION_OR_RETURN_TO_DEVELOPER
  verified_fixed:
    - AUD-M6-001: typed one-shot SeriesBatch operation, aggregate request budget and real fallback integration tests.
    - AUD-M6-004: corrected parity document paths in dynamic Rotator prompt.
    - AUD-M6-005: removed stale historical failure-count literal from automation policy.
    - AUD-M6-006: v1.0.3 rejection classification, typed one-shot recovery, full-plan retry and shared-budget regression coverage.
    - AUD-M6-008: fresh anonymous profile, secure entropy, reset lifecycle state and registration encoder/request integration evidence.
    - AUD-M6-009: heartbeat rejection classification, body parsing, exact identity-pair validation and success-only state update.
    - AUD-M6-010: callbacks outside lifecycle mutex, generation compare-and-commit and same-generation recovery coalescing.

retained_KEEP: [PM-CLIENT-001, PM-CLIENT-002, PM-CATALOG-017]
retained_open_gates: [PM-FIXTURE-029_GLOBAL_AUDIT, AUD-M0-002_PRE_PUBLIC_RELEASE_RIGHTS_GATE]
merge_authorized: false
release_authorized: false
branch_cleanup: NOT_REQUIRED; PR #6 remains OPEN_UNMERGED; no refs deleted or repointed.

validated_main_docs:
  policy_sha: eceb2e80c9184b4f6deec47d598444a9045f88a9
  agents_sha: 6c92e2aff221f6f142d807a58de44d1833a7491f
  roadmap_sha: f253016efb6e9f028188d860b87def78e515cfff
  parity_matrix_sha: 27354bd84ee3c1fc9a62dee9c90d01c86593638d
  acceptance_sha: 5bfb4aeb001d3388ca9f960bd07167a729ec7bd1

local_rust_toolchain: UNAVAILABLE_CI_ONLY
background_worker: NONE

next_task: >-
  REVIEWER: independently re-fetch current main/rotator-state, PR #6 metadata and full diff, exact
  head 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be, code SHA 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8,
  this audit report, current acceptance ledger, all KEEP and both exact-SHA CI runs. Independently
  decide whether the sole P2 AUD-M6-007 can be accepted as a follow-up with a concrete owner,
  target Milestone and verification condition, or must be returned to Developer on the same M6
  branch/PR. Do not merge unless all policy gates are satisfied; do not treat P2 as fixed. Retain
  PM-FIXTURE-029 and AUD-M0-002 release gates. No deletion of the open PR branch is applicable.

Next-session marker: CORE_NEXT_SESSION_TRIGGER_8246

previous_auditor_checkpoint:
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


latest_auditor_checkpoint:
  audited_at: 2026-12-07
  branch: rotator/m6-runtime-rpc-20261207
  pr_number: 6
  pr_state: OPEN_UNMERGED
  base_sha: ab903ca95fa14a7944f1c1f1353c93ebc1f6d1dc
  code_sha: 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8
  pr_head_sha: 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be
  code_ci_run: 47881968944
  code_ci_head_sha: 5ac534a72ef20ae40f955cb0417bfd3f440d8eb8
  pr_head_ci_run: 47882683160
  pr_head_ci_head_sha: 07d0b858d3bbdadb6b6ee7733b9fa2344d2ce0be
  audit_report: audits/M6-RUNTIME-RPC-001-2026-12-07-reaudit-5ac534a.md
  audit_report_blob_sha: 34db97115b3cd2a571c250a3ea034460622413c0
  audit_handoff: handoffs/M6-RUNTIME-RPC-001-2026-12-07-auditor-to-reviewer-07d0.md
  audit_handoff_blob_sha: 70e817cc099ad237d96d4dbc458e55ff1655c2e0
  p0: 0
  p1: 0
  p2: 1
  open_p2: [AUD-M6-007]
  reviewer: PENDING_INDEPENDENT_REVIEW
  merge_authorized: false
  release_authorized: false
