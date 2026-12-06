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
code_sha: dab91c5b333481443a3abc4815652ef610ec1872
patch_sha: dab91c5b333481443a3abc4815652ef610ec1872
audit_sha: 2710155ffbb7762f8bb9dcc70dc659d3d762b445
reviewed_sha: dab91c5b333481443a3abc4815652ef610ec1872

reviewer_disposition: RETURN_TO_DEVELOPER_P1_CONFIRMED
reviewer_evidence:
  main_head_reviewed: 25a2664a5efd5e043c77e5bb919ee7946e482a3f
  code_sha_reviewed: dab91c5b333481443a3abc4815652ef610ec1872
  audit_report_commit: 2710155ffbb7762f8bb9dcc70dc659d3d762b445
  exact_sha_ci:
    workflow: Rust Fast CI
    run_id: 47655349891
    conclusion: success
  finding:
    id: AUD-M0-001
    severity: P1
    disposition: CONFIRMED_OPEN
    reason: PARITY_MATRIX names high-level KEEP groups but does not demonstrate exhaustive signature-by-signature coverage for all exported root-package and mobile binding APIs; the PlaybackDerivedKey and DeriveContentKey contracts are not explicitly mapped.
  release_gate:
    id: AUD-M0-002
    severity: P2
    disposition: KEEP_OPEN_AS_PRE_RELEASE_RIGHTS_GATE
    reason: The captured Go Core baseline provides no established source-license/permission to copy implementation or tests; no copying is authorized.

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

allowed_crates: []
allowed_paths:
  - docs/PARITY_MATRIX.md
  - docs/GO_API_INVENTORY.md
shared_write_allowlist: []

required_ci_workflows:
  - Rust Fast CI

source_baselines:
  go_core:
    repository: https://github.com/xiaobei206/beixiaoguo-core
    main_sha: 023eb853e2c784ea23429d25418d7b3a0ae93537
    code_test_sha: b4e4685d1f41246b2d418c68322853c4b88a3541
    inventory_status: INCOMPLETE_PENDING_AUD-M0-001_REMEDIATION
  lvguo_core:
    repository: https://github.com/Amor5207/lvguo-core
    main_sha: 71de9274639ee1f2b6e572070655336c16f06d03
    license_observed: GPL-3.0
    clean_room_status: DEVELOPER_DRAFT_REVIEWED_TEXT_ONLY

main_head_at_handoff: 25a2664a5efd5e043c77e5bb919ee7946e482a3f
post_code_sha_docs_only_commits:
  - 10195103298256dafc78c05db99a2da7f0fbd873
  - 25a2664a5efd5e043c77e5bb919ee7946e482a3f

last_handoff:
  completed_role: REVIEWER
  result: Exact-SHA code/diff/CI and independent audit report verified; AUD-M0-001 P1 confirmed. M0 cannot advance. Returned the same work item and failure group to DEVELOPER for a docs-only exhaustive Go API inventory; existing counters retained. AUD-M0-002 remains a pre-Release rights gate.
  code_sha: dab91c5b333481443a3abc4815652ef610ec1872
  audit_sha: 2710155ffbb7762f8bb9dcc70dc659d3d762b445
  documentation_head: 25a2664a5efd5e043c77e5bb919ee7946e482a3f
  next_role: DEVELOPER
  next_task: At Go Core code/test SHA b4e4685d1f41246b2d418c68322853c4b88a3541, create docs/GO_API_INVENTORY.md with a source-backed, signature-by-signature inventory of every exported root-package and mobile-binding API/type/method, source paths and line ranges, KEEP classification, target milestone/crate, observable JSON/error/lifecycle/security contracts, mapping to PARITY_MATRIX rows, synthetic-only validation requirements, and current evidence limitations. Explicitly map PlaybackKeyMaterial, NewPlaybackKeyMaterial, IsZero, Encoded, PlaybackDerivedKey.Hex/Version, PlaybackSelection.DeriveContentKey, and the V103 device/catalog request builders and response parsers. Update docs/PARITY_MATRIX.md to link each inventory group and state coverage gaps precisely. Do not copy Go code/tests or fixtures; do not read lvguo-core source; preserve all KEEP items and leave audit_sha as the prior audit until re-audited.

findings_summary:
  P0: 0
  P1: 1
  P2: 1
  open:
    - AUD-M0-001
    - AUD-M0-002
