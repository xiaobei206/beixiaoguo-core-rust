# PARITY_ACCEPTANCE — 兼容与阶段验收证据账本

这是 AUDITOR/REVIEWER 的机检证据入口。cargo test 全绿不等于业务兼容全绿。每项 PASS 必须同时具备精确 source SHA、适用命令/Fixture、真实 GitHub Actions 证据和独立角色结论；不得用 CI 绿色替代上游/真机验证。

永久自动接力与失败恢复规则见 [ROTATOR_AUTOMATION_POLICY.md](ROTATOR_AUTOMATION_POLICY.md)。此政策不降低任何 KEEP 或验收要求；CI 绿、DEVELOPER 自检均不能代替独立 AUDITOR 与 REVIEWER。

## 强制检查

1. 每项 KEEP API 与精确 Go 源码映射，无遗漏；KEEP 不允许删除或降级。
2. JSON key、大小写、类型、缺省值、null/省略/空字符串语义、数字边界和未知字段处理。
3. 分页、游标、排序、超时、重试、取消、错误码和请求预算。
4. 设备生成/注册/激活/持久化/拒绝/轮换/恢复生命周期。
5. 签名算法族、签名输入规范化、Header/Query/Body 与请求顺序。
6. 播放路线优先级/终止条件/Dynamic-DASH/身份隔离/每 stream KeyMaterial 语义。
7. UPGRADE 能力的独立测试、峰值内存/并发/磁盘行为与取消回收。
8. Fixture 已脱敏/合成；无真实凭证或密钥。
9. MIT-only 根许可证、Cargo package license、依赖许可、来源权利和 NOTICE 要求分开审核。
10. 代码 SHA 与文档 SHA 分开标记；后续文档提交不会刷新既有代码测试证明。

## 证据表（逐阶段追加，不覆盖历史）

| Milestone | 矩阵 ID | 命令/Fixture | code_sha | CI Run URL/结论 | AUDITOR | REVIEWER | 限制/未验证 |
|---|---|---|---|---|---|---|---|
| M0 | seed/workspace/source baseline | `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo build --workspace --all-targets --locked`; `cargo test --workspace --all-targets --locked`; cargo-deny policy | `dab91c5b333481443a3abc4815652ef610ec1872` | [Rust Fast CI #47655349891](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47655349891) — completed/success, exact head SHA; Format, Clippy, Build, Test, dependency license/advisory steps all success | PENDING | PENDING | First attempt `bdcc5e1` failed only because virtual workspace had no targets; buildable anchor added in `dab91c5`. Local Cargo unavailable. M0 does not claim business migration or real upstream/device acceptance; Go source/test checkpoint `b4e4685d1f41246b2d418c68322853c4b88a3541`. |
| M1 | core-model | `parity-cli verify-m1` | PENDING | PENDING | PENDING | PENDING | 待实现 |
| M2 | protocol device/sign | `parity-cli verify-m2` | PENDING | PENDING | PENDING | PENDING | 合成签名向量 |
| M3 | protocol APIs | `parity-cli verify-m3` | PENDING | PENDING | PENDING | PENDING | 离线 Fake Server |
| M4 | playback/DRM | `parity-cli verify-m4` | PENDING | PENDING | PENDING | PENDING | 真实服务待验 |
| M5 | media/CENC/Range | `parity-cli verify-m5` | PENDING | PENDING | PENDING | PENDING | 合成媒体向量 |
| M6 | runtime/RPC | `parity-cli verify-m6` | PENDING | PENDING | PENDING | PENDING | 压测方法待定义 |
| M7 | FFI/bindings | `mobile-bindings-ci.yml` | PENDING | PENDING | PENDING | PENDING | CI 不等于真机 |
| M8 | audit/RC/release | 全部必需 Workflow | PENDING | PENDING | PENDING | PENDING | Release 另行核验 |
| M1 (append-only final review) | core-model; PM-DEVICE-004; PM-ERROR-006; PM-CATALOG-009; PM-FIXTURE-029 relevant M1 DTO/config/error subset | `parity-cli verify-m1`; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo build --workspace --all-targets --locked`; `cargo test --workspace --all-targets --locked`; `fixtures/m1/*` | `96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd` | [Rust Fast CI #47675166022](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47675166022) — completed/success; head_sha exactly equals code_sha; panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory all success; 17 core-model + 1 parity-cli unit + 3 CLI integration tests passed | PASS — report commit `67f947692893b092b3272f60e6a834e43eb63106`, audited candidate `96be1a8e94fd9441f7a3c3964a9b477a38e4d2fd` | PASS — independently verified code SHA, three-commit diff, report and exact-head CI on 2026-12-06 | M1 technical acceptance only; fixtures synthetic; no live-upstream or physical-device claim. Global `AUD-M0-002` remains an open mandatory pre-Release source-rights gate. |
 
| M2 (append-only final review) | PM-CLIENT-002; PM-DEVICE-004; PM-DEVICE-005; PM-HTTP-SIGN-007; PM-SIGN-008; PM-FIXTURE-029 (M2 subset) | `parity-cli verify-m1`; `parity-cli verify-m2`; `fixtures/m2/signing_vectors.json`; full workspace fmt/clippy/build/test and cargo-deny | Candidate `9c3dece32bb0e1ff4367044a27662a4dc396f1fe`; merged main `09389e7eba680838db6587e457ea9b970df9bbb4` | [Candidate Rust Fast CI #47691757865](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47691757865) — exact candidate SHA completed/success; [post-merge main Rust Fast CI #47692830541](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47692830541) — exact live main SHA completed/success; 61 passed / 0 failed on both | PASS — audit7 report commit `c1950d34a02fd28d64f12311f573557f9b5fbf78`, AUD-M2-011 verified fixed | PASS — Reviewer decision #3; report commit `64c07fdc7688d61194dea31d87d03ae2ac0f3a08`; PR #2 merged at exact accepted tree | M2 technical acceptance only; synthetic fixtures/Fake Transport; no live-upstream or physical-device claim. Global AUD-M0-002 remains an open mandatory pre-Release source-rights gate. Documentation-only acceptance commit has no workflow_dispatch run because the available connector exposes no Actions dispatch write; no CI is claimed on the docs commit itself. |


| M3 (developer remediation candidate; independent re-audit pending) | PM-CATALOG-009–PM-CATALOG-021; PM-DANMAKU-022; PM-FIXTURE-029 (M3 subset) | `parity-cli verify-m3` (executed by `verify::m3_tests::verifies_checked_in_m3_search_fixtures` and both M3 CLI integration tests); `fixtures/m3/*`; Danmaku malformed-row/type fixtures | code_sha `e494157210bd8e0a579ad11c6e8aa82c1140bafb` | [Rust Fast CI #47727272070](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47727272070) — completed/success on exact head SHA; panic/unsafe policy, Format, Clippy, Build, Test, dependency license/advisory all success; 113 passed / 0 failed | PENDING — Developer remediation submitted; independent AUDITOR must re-check the complete candidate and close/retain findings | PENDING — reviewer decision not yet made | Synthetic/de-identified fixtures and offline protocol verification only; no live-upstream or physical-device claim. AUD-M3-001 remediation distinguishes null rows from malformed typed payloads and rejects non-string text even when the row has no offset. PM-CATALOG-017 remains KEEP: M3 only has bounded plan/tracker primitives; M6 must wire one non-resettable operation budget through device preflight, every chunk and every fallback attempt, with an integration Fake-Transport limit test. Global AUD-M0-002 source-rights gate remains mandatory before public Release. |


| M3 (Danmaku invalid-ID remediation candidate; independent re-audit pending) | PM-DANMAKU-022; PM-FIXTURE-029 (M3 Danmaku subset; AUD-M3-005/AUD-M3-006) | `parity-cli verify-m3` (core-protocol M3 verifier unit test plus default and explicit M3 CLI integration tests); `fixtures/m3/danmaku_malformed_id_response.json`; companion expected fixture | code_sha `bc3e674501736d8474cfd0d78c54b21ec2faf0cf` | [Rust Fast CI #47729117653](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47729117653) — completed/success; `head_sha` exactly equals code_sha; release panic/unsafe policy, Format, Clippy, Build, Test and dependency license/advisory checks all success; 17 core-model + 74 core-protocol + 10 series-batch + 4 series-detail + 1 parity-cli unit + 7 CLI integration tests — **113 passed / 0 failed** | PENDING — fresh independent AUDITOR review required for `bc3e674...`; prior audit only covered `e494157...` | PENDING — new candidate has not been reviewed | Synthetic/offline only; malformed object-valued `comment_id` is skipped without losing the immediately adjacent valid numeric-ID row; missing/null/string/numeric conversion semantics and existing ID size/control filters are preserved. Earlier SHA `69ba357...` had a Format-only CI failure, corrected by rustfmt commit `bc3e674...`. PM-CATALOG-017 remains an M6 KEEP gate; AUD-M0-002 remains mandatory before public Release. |

任何状态变更须附精确 SHA 和 CI run；不得将 PENDING 改成 PASS 而没有证据。

| M3 (final independent acceptance) | PM-CATALOG-009–PM-CATALOG-021; PM-DANMAKU-022; PM-FIXTURE-029 (M3 subset) | `parity-cli verify-m3`; synthetic `fixtures/m3/*`; Danmaku malformed-ID row-skip regression | accepted code_sha `bc3e674501736d8474cfd0d78c54b21ec2faf0cf`; merged main SHA `cb43301f2655d391210a92c4b8a24c63e6bcb60f` | [candidate Rust Fast CI #47729117653](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47729117653) and [final PR-head Rust Fast CI #47729257993](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47729257993) — completed/success on their exact respective SHAs; 113 passed / 0 failed | PASS — independent re-audit report commit `20755e99fbeba2b5dc58b65bdae12c46a6369ebf`; AUD-M3-005/006 closed; AUD-M3-003 remains M6 gate | PASS — independent reviewer report commit `711d1fd6e2b516d28eaf713352d612127d186543`; PR #3 merged at accepted tree | M3 technical acceptance only; offline synthetic fixtures; PM-CATALOG-017 remains KEEP and its single non-resettable budget across preflight/chunks/fallback is M6-owned. Global AUD-M0-002 remains a mandatory pre-Release source-rights gate. |
