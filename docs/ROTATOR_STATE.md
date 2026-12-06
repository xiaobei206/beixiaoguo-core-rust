# ROTATOR_STATE — single source of truth

state_version: 1
status: IN_PROGRESS
role: DEVELOPER
mode: STANDARD
milestone: M0
work_item_id: M0-SEED-BASELINE-001
failure_group_id: M0-BASELINE-AND-SEED
root_attempt_count: 0
strategy_switch_count: 0
infra_failure_count: 0

base_sha: 5089f6e569fdb4d3732474178408f5597fdb962b
code_sha: null
patch_sha: null
audit_sha: null
reviewed_sha: null

allowed_crates:
  - M0 workspace bootstrap only
allowed_paths:
  - Cargo.toml
  - Cargo.lock
  - deny.toml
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
  - Mobile Bindings CI

source_baselines:
  go_core:
    repository: https://github.com/xiaobei206/beixiaoguo-core
    main_sha: 023eb853e2c784ea23429d25418d7b3a0ae93537
    inventory_status: PENDING_M0
  lvguo_core:
    repository: https://github.com/Amor5207/lvguo-core
    main_sha: 71de9274639ee1f2b6e572070655336c16f06d03
    license_observed: GPL-3.0
    clean_room_status: PENDING_M0

last_handoff:
  completed_role: INITIALIZER
  result: created missing rotator-state branch and initial state; no production code touched
  main_head_at_handoff: 5089f6e569fdb4d3732474178408f5597fdb962b
  next_role: DEVELOPER
  next_task: complete M0 source inventory, clean-room abstraction, initial Cargo workspace and verification evidence

findings_summary:
  P0: 0
  P1: 0
  P2: 0
  open: []
