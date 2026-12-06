# ROTATOR_STATE — single source of truth

state_version: 1
status: IN_PROGRESS
role: DEVELOPER
mode: PATCH
milestone: M0
work_item_id: M0-SEED-BASELINE-001
failure_group_id: M0-BASELINE-AND-SEED
root_attempt_count: 1
strategy_switch_count: 0
infra_failure_count: 0

base_sha: 5089f6e569fdb4d3732474178408f5597fdb962b
code_sha: bdcc5e1727110f5a93b8fc2979891b08a6a67136
patch_sha: bdcc5e1727110f5a93b8fc2979891b08a6a67136
audit_sha: null
reviewed_sha: null

allowed_crates:
  - M0 workspace bootstrap only
allowed_paths:
  - Cargo.toml
  - Cargo.lock
  - deny.toml
  - src/lib.rs
  - docs/PARITY_MATRIX.md
  - docs/TECH_REFERENCE.md
  - docs/PARITY_ACCEPTANCE.md
  - docs/SEED_WRITE_CHECK.md
shared_write_allowlist:
  - Cargo.toml
  - Cargo.lock
  - docs/PARITY_ACCEPTANCE.md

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

last_attempt:
  sha: bdcc5e1727110f5a93b8fc2979891b08a6a67136
  result: FAILURE
  workflow: Rust Fast CI
  run_id: 47655236028
  failure_class: ENGINEERING
  failure_detail: cargo fmt --all -- --check exited 1: Failed to find targets because the virtual Cargo workspace contained no package targets.
  action: add a non-functional, explicitly documented workspace anchor package and rerun all M0 CI on a new exact SHA

last_handoff:
  completed_role: INITIALIZER
  result: rotator-state exists and state was read back; DEVELOPER is repairing first M0 CI failure
  main_head_at_handoff: bdcc5e1727110f5a93b8fc2979891b08a6a67136
  next_role: DEVELOPER
  next_task: establish buildable workspace anchor without claiming business behavior, then recheck exact SHA CI

findings_summary:
  P0: 0
  P1: 0
  P2: 0
  open: []
