# ROTATOR_STATE — single source of truth

state_version: 1
status: IN_PROGRESS
role: DEVELOPER
mode: PATCH
milestone: M0
work_item_id: M0-SEED-BASELINE-001
failure_group_id: M0-BASELINE-AND-SEED
root_attempt_count: 2
strategy_switch_count: 0
infra_failure_count: 0

base_sha: 5089f6e569fdb4d3732474178408f5597fdb962b
code_sha: dab91c5b333481443a3abc4815652ef610ec1872
patch_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
audit_sha: 47c862bd382b390ec9cc9aacf5273dc4b78df9a0
reviewed_sha: dab91c5b333481443a3abc4815652ef610ec1872

reviewer_disposition: RETURN_TO_DEVELOPER_P1_CONFIRMED
reviewer_evidence:
  main_head_reviewed: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  code_sha_reviewed: dab91c5b333481443a3abc4815652ef610ec1872
  audit_report_commit: 47c862bd382b390ec9cc9aacf5273dc4b78df9a0
  independent_diff:
    base_sha: 25a2664a5efd5e043c77e5bb919ee7946e482a3f
    head_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
    commits: 2
    changed_files:
      - docs/GO_API_INVENTORY.md
      - docs/PARITY_MATRIX.md
    conclusion: documentation_only
  independent_source_spot_checks:
    go_source_checkpoint: b4e4685d1f41246b2d418c68322853c4b88a3541
    blobs:
      danmaku.go: 754db1369a845a2f4294e4e55a0e1b4624ef9db1
      catalog_person.go: 0d5ded522cf837cdec78c108cc6f761aa7cfed08
      catalog_rank.go: 1d9cc55d6ff1fe18b0ff0a21c68251379913e35b
      catalog_short_rank.go: 73aac665e1bae5defc942599f56b4b5133ca7ed1
      playback.go: 2125500ebe5ee60bd1fbfe813149bcefd169a7e3
    conclusion: AUD-M0-001_confirmed_open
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
    inventory_status: INDEPENDENT_AUDIT_P1_OPEN_JSON_TAG_COVERAGE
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
  audit_status: AUD-M0-001 remains open after independent AUDITOR verification; AUD-M0-002 remains a pre-Release source-rights gate.

auditor_evidence:
  report_path: audits/M0-SEED-BASELINE-001-2026-12-06-remediation.md
  report_commit_sha: 47c862bd382b390ec9cc9aacf5273dc4b78df9a0
  audited_code_sha: dab91c5b333481443a3abc4815652ef610ec1872
  documentation_patch_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  go_code_test_sha: b4e4685d1f41246b2d418c68322853c4b88a3541
  exact_sha_ci:
    workflow: Rust Fast CI
    run_id: 47655349891
    head_sha: dab91c5b333481443a3abc4815652ef610ec1872
    conclusion: success
  findings:
    AUD-M0-001: P1_OPEN_EXACT_JSON_TAG_MAPPING_INCOMPLETE
    AUD-M0-002: P2_OPEN_PRE_RELEASE_SOURCE_RIGHTS_GATE
  main_files_changed: documentation_only
  production_or_test_files_changed_by_auditor: false

last_handoff:
  completed_role: REVIEWER
  result: >-
    Independently reviewed the live main diff from 25a2664a5efd5e043c77e5bb919ee7946e482a3f
    to 17c9364f9d90f53e7ecdfcdd99396fd692562c27. The two commits change only
    docs/GO_API_INVENTORY.md and docs/PARITY_MATRIX.md. Re-checked the pinned Go Core source
    at b4e4685d1f41246b2d418c68322853c4b88a3541 and confirmed the P1 counterexamples:
    exact JSON tags remain incomplete for DanmakuPage, person-work result/page, classic rank
    page, short-rank response/page, PlaybackStreamCandidate, PlaybackCandidate and PlaybackStream.
    Rust Fast CI run 47655349891 is completed/success on code_sha dab91c5b333481443a3abc4815652ef610ec1872;
    the docs-only patch does not claim CI on the newer documentation SHA. Return the same work item
    to DEVELOPER for a documentation-only correction. AUD-M0-002 remains an open pre-Release rights gate.
  code_sha: dab91c5b333481443a3abc4815652ef610ec1872
  patch_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  audit_sha: 47c862bd382b390ec9cc9aacf5273dc4b78df9a0
  documentation_head: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  source_checkpoint: b4e4685d1f41246b2d418c68322853c4b88a3541
  next_role: DEVELOPER
  next_task: >-
    PATCH only docs/GO_API_INVENTORY.md and docs/PARITY_MATRIX.md for the same M0 work item
    M0-SEED-BASELINE-001 and failure_group_id M0-BASELINE-AND-SEED. Preserve every KEEP row,
    all existing API/signature/V103 mappings, and PM-PLAYBACK-030. Explicitly enumerate each
    field and exact JSON tag independently for every cited type, including omitempty and json:"-":
    DanmakuPage; CatalogPersonWorksResult; CatalogPersonWorksPage; CatalogRankPage;
    CatalogShortRankResponse; CatalogShortRankPage; PlaybackStreamCandidate; PlaybackCandidate;
    and PlaybackStream (whose keyMaterial is unexported and not serialized). Use the pinned source
    checkpoint and do not infer one type's tags from another. Inspect all fields in the relevant
    grouped inventory rows for remaining shorthand; keep this documentation-only. Then commit main,
    update the inventory/matrix blob SHAs and evidence, and hand off to AUDITOR for independent
    re-audit of the exact docs SHA. Keep AUD-M0-002 as a pre-Release rights gate; do not advance to M1.

findings_summary:
  P0: 0
  P1: 1
  P2: 1
  open:
    - AUD-M0-001
    - AUD-M0-002
