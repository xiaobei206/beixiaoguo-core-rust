# ROTATOR_STATE — single source of truth

state_version: 1
status: IN_PROGRESS
role: DEVELOPER
mode: PATCH
milestone: M1
work_item_id: M1-CORE-MODEL-GOLDEN-001
failure_group_id: M1-CORE-MODEL-GOLDEN-001
root_attempt_count: 10
strategy_switch_count: 1
infra_failure_count: 1
authorization_to_resume: true
same_root_failure_streak: 1
last_deep_replan_at_root_attempt_count: 0

automation_policy:
  source: docs/ROTATOR_AUTOMATION_POLICY.md
  effective_main_sha: abcf9d777533b047dcab6808fa1563cea0d95dc5
  legacy_six_failure_fuse: RETIRED
  same_root_failure_switch_threshold: 3
  cumulative_deep_replan_threshold: 50
  authorization_to_resume_is_gate: false
  note: >-
    Maintainer permanently authorized automatic recovery. Historical counters and failure_group_id
    are preserved; the latest prior exact-head CI was green and this candidate's exact-head CI is completed/success.

base_sha: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
code_sha: 42e53ae9b1a2853578fa910d950cf8f531b9a97c
patch_sha: 42e53ae9b1a2853578fa910d950cf8f531b9a97c
audit_sha: null
reviewed_sha: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e

reviewer_disposition: M0_APPROVED_ADVANCE_TO_M1
reviewer_evidence:
  status: APPROVED
  milestone: M0
  reviewed_main_head: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
  reviewed_rotator_state_head: e4b65c7bc5334108f7cfa1184ab1cfc61c6131b4
  implementation_code_sha: dab91c5b333481443a3abc4815652ef610ec1872
  documentation_patch_sha: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
  previous_reviewed_docs_sha: 17c9364f9d90f53e7ecdfcdd99396fd692562c27
  independent_diff:
    commits: 2
    changed_files:
      - docs/GO_API_INVENTORY.md
      - docs/PARITY_MATRIX.md
    conclusion: documentation_only_no_KEEP_removed_or_downgraded
  audit_report_path: audits/M0-SEED-BASELINE-001-2026-12-06-json-tag-reaudit.md
  audit_report_commit_sha: 1cf6b7fd5d7c369dec93a387683f7c2d4e232165
  go_source_checkpoint: b4e4685d1f41246b2d418c68322853c4b88a3541
  independent_source_spot_checks:
    danmaku.go: 754db1369a845a2f4294e4e55a0e1b4624ef9db1
    catalog_person.go: 0d5ded522cf837cdec78c108cc6f761aa7cfed08
    catalog_rank.go: 1d9cc55d6ff1fe18b0ff0a21c68251379913e35b
    catalog_short_rank.go: 73aac665e1bae5defc942599f56b4b5133ca7ed1
    playback.go: 2125500ebe5ee60bd1fbfe813149bcefd169a7e3
    conclusion: exact JSON tags and source declarations independently matched for all nine named DTOs and the derived-key contract
  clean_room_review:
    status: TEXT_ONLY_AUDIT_PASS_NO_COPY_OBSERVED
    source_snapshot: 71de9274639ee1f2b6e572070655336c16f06d03
    evidence: audits/M0-SEED-BASELINE-001.md
    limitation: high_level_specification_review_only_not_a_legal_clean_room_guarantee
  ci_evidence:
    workflow: Rust Fast CI
    run_id: 47655349891
    run_url: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47655349891
    head_sha: dab91c5b333481443a3abc4815652ef610ec1872
    status: completed
    conclusion: success
    job_id: 146100404675
    verified_steps:
      - Verify release panic and unsafe policy
      - Format
      - Clippy
      - Build
      - Test
      - Dependency license and advisory checks
    skipped_step: Report M0 seed state
  findings:
    P0: 0
    P1: 0
    P2: 1
    open:
      - AUD-M0-002
    release_gate_only: true
  decision: M0 exit criteria satisfied; AUD-M0-002 remains mandatory pre-Release rights gate. No public Release is authorized.
  next_task: >-
    Implement M1 core-model DTOs, configuration/defaults, stable error model and exact
    JSON/null/omission/empty-string compatibility from the pinned Go contracts.
    Add real synthetic/de-identified Golden Fixtures and a parity-cli verify-m1 command
    that reads those fixtures. Preserve every KEEP; do not read lvguo-core source.
previous_reviewer_evidence:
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

allowed_crates:
  - core-model
  - parity-cli
allowed_paths:
  - crates/core-model/**
  - crates/parity-cli/**
  - fixtures/m1/**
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
    inventory_status: REVIEWER_VERIFIED_EXPORTED_API_AND_JSON_TAG_MAPPING; RUST_PARITY_NOT_YET_IMPLEMENTED
  lvguo_core:
    repository: https://github.com/Amor5207/lvguo-core
    main_sha: 71de9274639ee1f2b6e572070655336c16f06d03
    license_observed: GPL-3.0
    clean_room_status: TEXT_ONLY_AUDIT_PASS_NO_COPY_OBSERVED; NOT_A_LEGAL_CLEAN_ROOM_GUARANTEE

main_head_at_handoff: 42e53ae9b1a2853578fa910d950cf8f531b9a97c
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
  audit_status: AUD-M0-001 independently verified fixed at documentation SHA 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e; AUD-M0-002 remains open as a mandatory pre-Release source-rights gate.

previous_auditor_evidence:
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

auditor_evidence:
  report_path: audits/M0-SEED-BASELINE-001-2026-12-06-json-tag-reaudit.md
  report_commit_sha: 1cf6b7fd5d7c369dec93a387683f7c2d4e232165
  audited_code_sha: dab91c5b333481443a3abc4815652ef610ec1872
  documentation_patch_sha: 3ed165acf4a6e013a5945bf64ca559e91f9c5b3e
  go_code_test_sha: b4e4685d1f41246b2d418c68322853c4b88a3541
  source_blobs:
    danmaku.go: 754db1369a845a2f4294e4e55a0e1b4624ef9db1
    catalog_person.go: 0d5ded522cf837cdec78c108cc6f761aa7cfed08
    catalog_rank.go: 1d9cc55d6ff1fe18b0ff0a21c68251379913e35b
    catalog_short_rank.go: 73aac665e1bae5defc942599f56b4b5133ca7ed1
    playback.go: 2125500ebe5ee60bd1fbfe813149bcefd169a7e3
  exact_sha_ci:
    workflow: Rust Fast CI
    run_id: 47655349891
    head_sha: dab91c5b333481443a3abc4815652ef610ec1872
    status: completed
    conclusion: success
    job_id: 146100404675
  findings:
    AUD-M0-001: P1_VERIFIED_FIXED_PENDING_REVIEWER
    AUD-M0-002: P2_OPEN_PRE_RELEASE_SOURCE_RIGHTS_GATE
  main_files_changed: documentation_only
  production_or_test_files_changed_by_auditor: false

last_handoff:
  completed_role: AUDITOR
  result: >-
    Independent audit of exact candidate e697e8840143d7ab00ce015751cbcbc5786aa7ba confirms AUD-M1-001 (Go RFC3339Nano
    fractional canonicalization) and AUD-M1-002 (SeriesBatch budget 65 regression test) are fixed.
    New P2 AUD-M1-003: GoTime::is_zero compares the preserved timestamp string rather than its
    instant; 0001-01-01T01:00:00+01:00 is Go zero time, so Go DeviceProfile validation rejects it
    while Rust currently accepts it. No production code or tests were modified by AUDITOR.
    Exact-head Rust Fast CI run 47673693147 remains completed/success. Return M1 to DEVELOPER;
    do not start M2.
  code_sha: e697e8840143d7ab00ce015751cbcbc5786aa7ba
  patch_sha: null
  audit_sha: null
  documentation_head: e697e8840143d7ab00ce015751cbcbc5786aa7ba
  audit_report_path: audits/M1-CORE-MODEL-GOLDEN-001-2026-12-06-audit2.md
  audit_report_commit_sha: 43a61d8f92b6c97937abb6f11a16cb180cf70531
  next_role: DEVELOPER
  next_task: >-
    Fix GoTime zero-instant semantics without rewriting preserved non-zero timestamp offsets.
    Add GoTime unit tests proving 0001-01-01T01:00:00+01:00 is zero and a nearby instant is not;
    add DeviceProfile validation regression coverage for the equivalent-zero timestamp. Keep
    existing RFC3339Nano fractional tests and Golden fixtures. Run the full Rust Fast CI on the
    exact latest main SHA, then hand off to an independent AUDITOR. Preserve the current failure
    group and all counters; do not start M2 before independent audit and REVIEWER approval.

findings_summary:
  P0: 0
  P1: 0
  P2: 2
  open:
    - AUD-M0-002
    - AUD-M1-003

m1_work_item_evidence:
  work_item_id: M1-CORE-MODEL-GOLDEN-001
  failure_group_id: M1-CORE-MODEL-GOLDEN-001
  latest_main_sha: e697e8840143d7ab00ce015751cbcbc5786aa7ba
  failure_status: AUDIT_FAILED_RETURN_TO_DEVELOPER_NEW_P2_FINDING
  root_attempt_count: 9
  strategy_switch_count: 1
  infra_failure_count: 1
  latest_ci:
    workflow: Rust Fast CI
    run_id: 47673693147
    url: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47673693147
    head_sha: e697e8840143d7ab00ce015751cbcbc5786aa7ba
    status: completed
    conclusion: success
    job_id: 146158465635
    verified_steps:
      - Verify release panic and unsafe policy
      - Format
      - Clippy
      - Build
      - Test
      - Dependency license and advisory checks
    test_log:
      core_model_unit_tests: 15 passed
      parity_cli_unit_tests: 1 passed
      cli_integration_tests: 3 passed
      cli_commands:
        - default parity-cli verify-m1 fixture directory passed
        - explicit fixture directory verify-m1 passed
      result: all passed
  previous_green_ci:
    workflow: Rust Fast CI
    run_id: 47661939610
    head_sha: 5ab1eac02d1444f08ff95cd917541a34aba7c7be
    status: completed
    conclusion: success
    note: predecessor SHA only; not substituted for the exact candidate CI
  green_predecessor:
    code_sha: 87daca80fd303472d4f109130d35de4a714dbc94
    run_id: 47661349298
    url: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47661349298
    conclusion: success
    superseded_by_failing_child_commits:
      - 343e6517cb9c217fef838caff6ba99557bb04d2d
      - 77efeee2d82c291105fb005a34c2c9f10df4933c
  chronological_failed_runs:
    - attempt: 1
      code_sha: 21a559b5312d84a274f79019fc6ef627eff521b6
      run_id: 47660889452
      failed_step: Format
    - attempt: 2
      code_sha: 952aeb7ecb11c7ed7f889d6bc3a02c18ad17e975
      run_id: 47661009205
      failed_step: Format
    - attempt: 3
      code_sha: 17a828103384d92adc50b96adb7a4d13724704a9
      run_id: 47661074191
      failed_step: Clippy
    - attempt: 4
      code_sha: 2391ce05e58fe10d2ca78384ae29979ae2478d99
      run_id: 47661187090
      failed_step: Test
    - attempt: 5
      code_sha: 343e6517cb9c217fef838caff6ba99557bb04d2d
      run_id: 47661467637
      failed_step: Format
    - attempt: 6
      code_sha: 77efeee2d82c291105fb005a34c2c9f10df4933c
      run_id: 47661657636
      failed_step: Format
    - attempt: 7 (post-fuse, unauthorized)
      code_sha: 1f953ae5c7f07d4f169fd6bb2cfed507e3c55f99
      run_id: 47661836039
      failed_step: Clippy
      cause: core-model test target lacked serde_json dev-dependency and std::error::Error import
  rca_path: audits/M1-CORE-MODEL-GOLDEN-001-RCA-006.md
  rca_blob_sha_pending: true
  developer_coverage:
    core_config: crates/core-model/src/config.rs; fixtures/m1/default_config_expected.json; defaults and negative/oversized bounds covered
    errors: crates/core-model/src/errors.rs; fixtures/m1/error_codes.json; stable vocabulary, open future codes and redacted source formatting covered
    device_models: crates/core-model/src/device.rs; device_descriptor/device_profile/registration fixtures; null/default aliases and validation covered
    catalog_models: crates/core-model/src/catalog.rs; catalog item/page/search fixtures; null, missing, empty-list and omitted optional fields covered
    profile: crates/core-model/src/profile.rs; nil-versus-empty snapshot and redacted Debug unit tests covered
    go_time: crates/core-model/src/go_time.rs; zero-time, RFC3339 calendar/offset, fractional RFC3339Nano trimming, zero-offset Z rendering and nanosecond unit tests covered; fixtures/m1/catalog_page_time_fractions*.json
    parity_cli: crates/parity-cli/src/main.rs; verifies checked-in M1 fixtures and defaults
    cli_process_tests: crates/parity-cli/tests/cli.rs; default fixture path, explicit path and unknown command rejection all passed
    pending_independent_checks: exact Go KEEP field-by-field audit, any omitted M1 contract, source/fixture review, all acceptance conditions
  latest_audit:
    report_path: audits/M1-CORE-MODEL-GOLDEN-001-2026-12-06-audit2.md
    report_commit_sha: 43a61d8f92b6c97937abb6f11a16cb180cf70531
    audited_code_sha: e697e8840143d7ab00ce015751cbcbc5786aa7ba
    result: FAIL_RETURN_TO_DEVELOPER
    findings:
      AUD-M1-001: P1_FIXED
      AUD-M1-002: P2_FIXED
      AUD-M1-003: P2_OPEN_GO_TIME_ZERO_INSTANT_OFFSET
    ci_run_id: 47673693147
    ci_head_sha: e697e8840143d7ab00ce015751cbcbc5786aa7ba
    ci_conclusion: success
  m1_acceptance: PENDING_NOT_PASS
  audit_sha: null
  reviewer_sha: null

post_fuse_activity:
  state_lock_commit: 5912663763ea742aa25fb0cb9714013b9be24468
  state_lock_main_sha: 77efeee2d82c291105fb005a34c2c9f10df4933c
  activity_occurred_after_lock_without_observing_updated_state: true
  post_lock_failed_attempt:
    code_sha: 1f953ae5c7f07d4f169fd6bb2cfed507e3c55f99
    run_id: 47661836039
    conclusion: failure
    failed_step: Clippy
    root_cause: missing serde_json dev-dependency in core-model and missing std::error::Error import in error tests
  post_lock_repair:
    code_sha: 5ab1eac02d1444f08ff95cd917541a34aba7c7be
    run_id: 47661939610
    url: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47661939610
    conclusion: success
    verified_steps:
      - Verify release panic and unsafe policy
      - Format
      - Clippy
      - Build
      - Test
      - Dependency license and advisory checks
  current_main_sha: 5ab1eac02d1444f08ff95cd917541a34aba7c7be
  current_disposition: NEEDS_HUMAN
  authorization_to_resume: false
  note: >-
    The exact current main commit has green CI, but the Rotator state lock remains
    authoritative. This record documents events after the lock; it does not grant
    permission to continue, audit, review, or release.


latest_developer_patch:
  code_sha: e697e8840143d7ab00ce015751cbcbc5786aa7ba
  commits:
    - f78bfda2d6214c5db990741427133039823c19b5
    - 77980de7bff075423b4ed4b275425cf6dc948b29
    - e697e8840143d7ab00ce015751cbcbc5786aa7ba
  changed_paths:
    - crates/core-model/src/go_time.rs
    - crates/core-model/src/config.rs
    - crates/parity-cli/src/main.rs
    - fixtures/m1/catalog_page_time_fractions.json
    - fixtures/m1/catalog_page_time_fractions_expected.json
  remediation:
    - GoTime parse/deserialization canonicalizes valid timestamps to Go RFC3339Nano fractional formatting.
    - Trailing fractional zeroes are removed; zero fractions are omitted; nanosecond precision is bounded to nine digits.
    - Zero UTC offsets render as Z while non-zero offsets are preserved.
    - Added real CatalogPage golden fixture coverage for .1200+05:30, all-zero fraction with +00:00, and a non-zero nanosecond fraction.
    - Added independent SeriesBatchRequestBudget=65 rejection regression assertion.
  failed_attempts:
    - sha: f78bfda2d6214c5db990741427133039823c19b5
      run_id: 47673535850
      conclusion: failure
      failed_step: Format
      root_cause: Rust test string literal was incorrectly escaped and source did not parse.
      resolution: corrected test input/output assertions to use serde_json::Value without manual quoting.
    - sha: 77980de7bff075423b4ed4b275425cf6dc948b29
      run_id: 47673595129
      conclusion: failure
      failed_step: Format
      root_cause: unformatted Rust source in the canonicalizer and unit test.
      resolution: applied exact rustfmt diff in commit e697e8840143d7ab00ce015751cbcbc5786aa7ba.
  current_ci:
    workflow: Rust Fast CI
    run_id: 47673693147
    run_url: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47673693147
    job_id: 146158465635
    status: completed
    conclusion: success
    head_sha: e697e8840143d7ab00ce015751cbcbc5786aa7ba
    verified_steps: [release panic/unsafe, format, clippy, build, test, dependency license/advisory]
    test_counts: {core_model: 15, parity_cli_unit: 1, cli_integration: 3}
  next_role: AUDITOR
  next_task: Independently re-audit exact code_sha e697e8840143d7ab00ce015751cbcbc5786aa7ba; do not modify main production code or tests.


current_execution:
  updated_at_utc: 2026-12-06T16:47:00Z
  role: DEVELOPER
  milestone: M1
  work_item_id: M1-CORE-MODEL-GOLDEN-001
  failure_group_id: M1-CORE-MODEL-GOLDEN-001
  root_attempt_count: 10
  strategy_switch_count: 1
  infra_failure_count: 1
  code_sha: 96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd
  patch_commits:
    - c1cd34062f7624cf437a65f507a509d1b6e6a12a
    - 42e53ae9b1a2853578fa910d950cf8f531b9a97c
    - 96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd
  changed_paths:
    - crates/core-model/src/go_time.rs
    - crates/core-model/src/device.rs
  remediation:
    - GoTime::is_zero now compares the represented UTC instant while preserving the original non-zero RFC3339 offset for JSON serialization.
    - Added zero-instant regression for 0001-01-01T01:00:00+01:00, cross-day offset equivalence, adjacent-second non-zero, and non-zero nanoseconds.
    - Added DeviceProfile validation regression for the equivalent-zero timestamp.
  ci:
    workflow: Rust Fast CI
    run_id: 47675037933
    url: https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47675037933
    head_sha: 42e53ae9b1a2853578fa910d950cf8f531b9a97c
    status: awaiting_run_discovery
    conclusion: null
  audit_sha: null
  m1_acceptance: PENDING_NOT_PASS
  previous_failed_ci:
    run_id: 47675037933
    head_sha: 42e53ae9b1a2853578fa910d950cf8f531b9a97c
    conclusion: failure
    failed_step: Format
    root_cause: three exact rustfmt layout differences in GoTime zero-instant logic
    resolution_commit: 96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd
  next_role: DEVELOPER
  next_action: Discover and verify the Rust Fast CI run for exact current main 96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd. Root attempt count incremented to 10; same-root formatting streak is 1; no counter was reset.
