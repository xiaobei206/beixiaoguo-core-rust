# ROTATOR_STATE — single source of truth

state_version: 1
status: IN_PROGRESS
role: AUDITOR
mode: AUDIT
milestone: M0
work_item_id: M0-SEED-BASELINE-001
failure_group_id: M0-BASELINE-AND-SEED
root_attempt_count: 1
strategy_switch_count: 0
infra_failure_count: 0

base_sha: 5089f6e569fdb4d3732474178408f5597fdb962b
code_sha: dab91c5b333481443a3abc4815652ef610ec1872
patch_sha: dab91c5b333481443a3abc4815652ef610ec1872
audit_sha: null
reviewed_sha: null

ci_evidence:
  required:
    - workflow: Rust Fast CI
      run_id: 47655349891
      url: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47655349891
      head_sha: dab91c5b333481443a3abc4815652ef610ec1872
      status: completed
      conclusion: success
      verified_steps:
        - Format
        - Clippy
        - Build
        - Test
        - Dependency license and advisory checks
  previous_failure:
    workflow: Rust Fast CI
    run_id: 47655236028
    head_sha: bdcc5e1727110f5a93b8fc2979891b08a6a67136
    conclusion: failure
    root_attempt_count: 1
    cause: cargo fmt reported no targets in the empty virtual workspace
    resolution_sha: dab91c5b333481443a3abc4815652ef610ec1872

allowed_crates:
  - read-only audit; do not edit main production code or tests
allowed_paths:
  - audits/M0-SEED-BASELINE-001.md
shared_write_allowlist: []

required_ci_workflows:
  - Rust Fast CI

source_baselines:
  go_core:
    repository: https://github.com/xiaobei206/beixiaoguo-core
    main_sha: 023eb853e2c784ea23429d25418d7b3a0ae93537
    code_test_sha: b4e4685d1f41246b2d418c68322853c4b88a3541
    inventory_status: DEVELOPER_DRAFT
  lvguo_core:
    repository: https://github.com/Amor5207/lvguo-core
    main_sha: 71de9274639ee1f2b6e572070655336c16f06d03
    license_observed: GPL-3.0
    clean_room_status: DEVELOPER_DRAFT

main_head_at_handoff: 25a2664a5efd5e043c77e5bb919ee7946e482a3f
post_code_sha_docs_only_commits:
  - 10195103298256dafc78c05db99a2da7f0fbd873
  - 25a2664a5efd5e043c77e5bb919ee7946e482a3f

last_handoff:
  completed_role: DEVELOPER
  result: M0 baseline matrix and clean-room abstraction drafted; buildable root workspace anchor committed; exact-SHA Rust Fast CI passed
  code_sha: dab91c5b333481443a3abc4815652ef610ec1872
  documentation_head: 25a2664a5efd5e043c77e5bb919ee7946e482a3f
  next_role: AUDITOR
  next_task: independently audit exact code_sha and Go API matrix coverage, clean-room boundary, MIT-only/license policy, Cargo lint/profile/lock setup, and precise CI evidence; publish findings only to this branch and then hand to REVIEWER

findings_summary:
  P0: 0
  P1: 0
  P2: 0
  open: []
