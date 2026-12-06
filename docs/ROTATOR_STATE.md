# ROTATOR_STATE — single source of truth

state_version: 1
status: IN_PROGRESS
role: AUDITOR
mode: AUDIT
milestone: M0
work_item_id: M0-SEED-BASELINE-001
failure_group_id: M0-BASELINE-AND-SEED
root_attempt_count: 3
strategy_switch_count: 0
infra_failure_count: 0

base_sha: 5089f6e569fdb4d3732474178408f5597fdb962b
code_sha: dab91c5b333481443a3abc4815652ef610ec1872
patch_sha: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
audit_sha: null
reviewed_sha: null

reviewer_disposition: PENDING_REAUDIT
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

main_head_at_handoff: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
post_code_sha_docs_only_commits:
  - 10195103298256dafc78c05db99a2da7f0fbd873
  - 25a2664a5efd5e043c77e5bb919ee7946e482a3f
  - 254d2fdc67b8807bb8c2f78e194e10bce489ff1f
  - 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  - 2b622b1fa368e8ce526aeead8d6b9f3282896313
  - 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e

developer_evidence:
  documentation_patch_sha: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
  source_inventory:
    path: docs/GO_API_INVENTORY.md
    blob_sha: 58e26b15fdb83646de5e5ec8e93308cdef5e3dfc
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
    blob_sha: 4f6c53663be14783db4a6b817b907e7a9d887051
    new_keep_row: PM-PLAYBACK-030
  exact_diff:
    from_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
    to_sha: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
    commits:
      - 2b622b1fa368e8ce526aeead8d6b9f3282896313
      - 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
    files:
      - docs/GO_API_INVENTORY.md
      - docs/PARITY_MATRIX.md
    status: documentation_only
  source_safety:
    copied_go_code: false
    copied_go_tests_or_fixtures: false
    read_lvguo_source_this_round: false
    all_existing_keep_preserved: true
  ci_note: Rust Fast CI run 47655349891 is completed/success for code_sha dab91c5b333481443a3abc4815652ef610ec1872; the 2b622b1 and 3ed165a commits change only docs/GO_API_INVENTORY.md and docs/PARITY_MATRIX.md, so no CI is claimed on the documentation SHA.
  audit_status: AUD-M0-001 developer remediation is committed and awaits independent re-audit; AUD-M0-002 remains an open pre-Release source-rights gate.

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
  completed_role: DEVELOPER
  result: >-
    Completed the third root attempt as a documentation-only correction. Commit
    2b622b1fa368e8ce526aeead8d6b9f3282896313 expands grouped fields in
    docs/GO_API_INVENTORY.md and records the required root-cause analysis; commit
    3ed165acf4a6e013a5945bf64ca559e91f9c5b3e adds exact JSON field/tag coverage to
    the corresponding KEEP rows in docs/PARITY_MATRIX.md. The exact diff from
    17c9364f9d90f53e7ecdfcdd99396fd692562c27 contains only those two allowed docs.
    Source mappings are pinned to Go Core code/test checkpoint
    b4e4685d1f41246b2d418c68322853c4b88a3541 and the independently listed source
    blob SHAs. No production or test code changed; no KEEP row was removed or
    downgraded. Rust Fast CI run 47655349891 remains completed/success on code_sha
    dab91c5b333481443a3abc4815652ef610ec1872; no CI run on the docs SHA is claimed.
    AUD-M0-001 remains open pending independent AUDITOR verification; AUD-M0-002
    remains a pre-Release source-rights gate.
  code_sha: dab91c5b333481443a3abc4815652ef610ec1872
  patch_sha: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
  audit_sha: null
  documentation_head: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
  source_checkpoint: b4e4685d1f41246b2d418c68322853c4b88a3541
  next_role: AUDITOR
  next_task: >-
    Independently re-audit M0-SEED-BASELINE-001 against exact documentation SHA
    3ed165acf4a6e013a5945bf64ca559e91f9c5b3e. Compare each field and exact JSON
    tag for DanmakuPage, CatalogPersonWorksResult, CatalogPersonWorksPage,
    CatalogRankPage, CatalogShortRankResponse, CatalogShortRankPage,
    PlaybackStreamCandidate, PlaybackCandidate and PlaybackStream with the pinned
    Go source checkpoint and listed blob SHAs. Inspect every field in the relevant
    grouped inventory rows for remaining shorthand, verify the corresponding KEEP
    rows and the recorded RCA, and report evidence/findings without editing main.
    Write the independent report on rotator-state/audits, update audit_sha and
    findings_summary, then hand off to REVIEWER. Do not advance to M1 unless P0/P1
    findings are closed and the reviewer independently verifies the exact SHA/CI.
    Keep AUD-M0-002 open as a pre-Release rights gate; no Release is authorized yet.

findings_summary:
  P0: 0
  P1: 1
  P2: 1
  open:
    - AUD-M0-001
    - AUD-M0-002
