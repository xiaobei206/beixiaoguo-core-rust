# ROTATOR_STATE — single source of truth

state_version: 1
status: IN_PROGRESS
role: AUDITOR
mode: PATCH
milestone: M0
work_item_id: M0-SEED-BASELINE-001
failure_group_id: M0-BASELINE-AND-SEED
root_attempt_count: 1
strategy_switch_count: 0
infra_failure_count: 0

base_sha: 5089f6e569fdb4d3732474178408f5597fdb962b
code_sha: dab91c5b333481443a3abc4815652ef610ec1872
patch_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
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
    inventory_status: DEVELOPER_DRAFT_COMPLETE_PENDING_INDEPENDENT_AUDIT
  lvguo_core:
    repository: https://github.com/Amor5207/lvguo-core
    main_sha: 71de9274639ee1f2b6e572070655336c16f06d03
    license_observed: GPL-3.0
    clean_room_status: DEVELOPER_DRAFT_REVIEWED_TEXT_ONLY

main_head_at_handoff: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
post_code_sha_docs_only_commits:
  - 10195103298256dafc78c05db99a2da7f0fbd873
  - 25a2664a5efd5e043c77e5bb919ee7946e482a3f
  - 254d2fdc67b8807bb8c2f78e194e10bce489ff1f
  - 17c9364f9d90f53e7ecdfcdd99396fd692562c27

developer_evidence:
  documentation_patch_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  source_inventory:
    path: docs/GO_API_INVENTORY.md
    blob_sha: 12e2b62b48069cbd827a885eedb9b97153426539
    go_code_test_sha: b4e4685d1f41246b2d418c68322853c4b88a3541
    scope: 44 non-test Go implementation files in root package plus bindings/mobile/client.go at the pinned tree
    coverage:
      - exported root-package types, fields, constants, interface methods and functions
      - public mobile facade signatures and JSON/lifecycle contract
      - PlaybackKeyMaterial / NewPlaybackKeyMaterial / IsZero / Encoded
      - PlaybackSelection.KeyMaterial / DeriveContentKey
      - PlaybackDerivedKey.Hex / Version and redacted formatting
      - V103 device registration, heartbeat, activation builders and response parser
      - V103 catalog request builders and response parsers
      - source-file manifest and files with no exported declarations
  parity_matrix:
    path: docs/PARITY_MATRIX.md
    blob_sha: 9e65ad0d2d7f1883a43fe093fba46a7fa1bef96e
    new_keep_row: PM-PLAYBACK-030
  exact_diff:
    from_sha: 25a2664a5efd5e043c77e5bb919ee7946e482a3f
    to_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
    files:
      - docs/GO_API_INVENTORY.md
      - docs/PARITY_MATRIX.md
    status: documentation_only
  source_safety:
    copied_go_code: false
    copied_go_tests_or_fixtures: false
    read_lvguo_source_this_round: false
    all_existing_keep_preserved: true
  ci_note: Rust Fast CI run 47655349891 is completed/success for code_sha dab91c5b333481443a3abc4815652ef610ec1872; docs-only patch does not claim a new CI run on 17c9364f9d90f53e7ecdfcdd99396fd692562c27.
  audit_status: AUD-M0-001 remains open until independent AUDITOR verification; AUD-M0-002 remains a pre-Release source-rights gate.

last_handoff:
  completed_role: DEVELOPER
  result: Added a source-backed inventory of exported root-package and mobile-binding APIs at the pinned Go checkpoint, including field/JSON contracts, public signatures, playback key derivation and concrete V103 request builders/parsers. Updated PARITY_MATRIX.md to link the inventory, retain existing KEEP rows, and add PM-PLAYBACK-030. Main patch is documentation-only. AUD-M0-001 is not closed by the developer; AUD-M0-002 remains a pre-Release source-rights gate.
  code_sha: dab91c5b333481443a3abc4815652ef610ec1872
  patch_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  audit_sha: 2710155ffbb7762f8bb9dcc70dc659d3d762b445
  documentation_head: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  source_checkpoint: b4e4685d1f41246b2d418c68322853c4b88a3541
  next_role: AUDITOR
  next_task: Independently audit docs/GO_API_INVENTORY.md and docs/PARITY_MATRIX.md against Go Core code/test SHA b4e4685d1f41246b2d418c68322853c4b88a3541. Reproduce the pinned-tree export inventory, validate every public root/mobile signature, source lines, all V103 catalog/device builders and parsers, the PlaybackKeyMaterial and PlaybackDerivedKey/DeriveContentKey contracts, JSON tags, PM row ownership, source-file manifest and completeness boundaries. Verify the exact docs-only diff 25a2664a5efd5e043c77e5bb919ee7946e482a3f...17c9364f9d90f53e7ecdfcdd99396fd692562c27. Re-check exact code_sha CI run 47655349891; do not claim CI ran on the docs-only patch unless a new run proves it. Do not modify main production or test files. Write a new independent report under rotator-state/audits, keep AUD-M0-002 as a pre-Release rights gate, and only change audit_sha after that report is committed.

findings_summary:
  P0: 0
  P1: 1
  P2: 1
  open:
    - AUD-M0-001
    - AUD-M0-002
