# M5 独立 REVIEWER 复核 — RU-001 外部验收门禁

日期：2026-12-07 UTC  
仓库：`xiaobei206/beixiaoguo-core-rust`  
决定：**HOLD_NO_APPROVAL_RU001_GATE**  
当前角色：REVIEWER

## 实时仓库与 Milestone 状态

- `main` HEAD：`e5c99a51d8f09bd0754a489dc82150191d47773b`。
- 本次复核开始时 `rotator-state` HEAD：`91e6c72a042464a9a8474bc1dbf33bfc6e4c3a40`。
- 实时分支清单只有三个 ref：`main`、`rotator-state`、`rotator/m5-media-cenc-range-20261207`；满足两个常驻分支加一个活动 Milestone 分支。
- PR #5 是唯一打开的 PR，状态 OPEN / DRAFT / 未合并；base 为 `main`，head 为 `rotator/m5-media-cenc-range-20261207`，实时 head SHA 为 `3f0a32926214f9afa0ddb3310c61d029544416bb`。
- 用户本轮要求继续的 M4 PR #4 已 CLOSED / MERGED；其最终审阅 head 为 `3f3c41b9422679f897fb4e181ab6d907602f35e8`，merge SHA 为 `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`。M4 已独立审计、Reviewer 批准并合并，不存在可继续写入的活动 M4 PR/分支。本复核不重开 PR #4、不重建 M4 分支，也不制造替代 PR。

## M5 候选与精确 SHA CI

- 基线 main：`e5c99a51d8f09bd0754a489dc82150191d47773b`。
- 代码 SHA：`fdabe1771221a6404d69f6b14a2b04a84c2f4559`。
- 当前 PR head：`3f0a32926214f9afa0ddb3310c61d029544416bb`。
- 候选验收账本 blob：`docs/PARITY_ACCEPTANCE.md` SHA `3d2347826a8f3cac134de8a8a731a4c3b5501bb5`。

实时 Actions API 对这两个精确 SHA 分别返回：

| Scope | Workflow / Run | Job | head_sha | Result |
| --- | --- | --- | --- | --- |
| Code SHA | Rust Fast CI #47806518079 | 146585737144 | `fdabe1771221a6404d69f6b14a2b04a84c2f4559` | completed / success |
| PR head | Rust Fast CI #47806894750 | 146587030697 | `3f0a32926214f9afa0ddb3310c61d029544416bb` | completed / success |

两次 Run 中 release panic/unsafe policy、Format、Clippy、Build、Test、Dependency license and advisory checks 均为 completed/success。PR-head CI 是对当前实时 head 的直接查询，不以旧候选的历史绿色 Run 代替。AUDITOR 报告记录 code SHA 的 workspace suite 为 198 passed / 0 failed；本 Reviewer 不把该数字扩大解释为线上或真机证据。本地执行环境缺少 cargo/rustc/rustfmt，不声称本地 Rust 预检通过。

## Diff、审计与技术复核

实时 PR #5 的 11 个变更路径为：
- workspace：`Cargo.toml`、`Cargo.lock`；
- 媒体实现：`crates/core-media/Cargo.toml`、`crates/core-media/src/lib.rs`；
- verifier：`crates/parity-cli/Cargo.toml`、`crates/parity-cli/src/main.rs`、`crates/parity-cli/tests/cli.rs`；
- 验收与合成素材：`docs/PARITY_ACCEPTANCE.md`、`fixtures/m5/PROVENANCE.md`、`fixtures/m5/cenc_8byte_iv.json`、`fixtures/m5/encrypted_sample.json`。

该清单与 M5 技术范围及已有 Auditor 报告核对一致；PR 没有改动 `docs/PARITY_MATRIX.md`。Reviewer 抽查了当前 code SHA 中的 MP4 box-size/parent-bound/depth/count 处理、AES-CTR 整体调用区间预检、8-byte IV 归一化、分块 `decrypt_range`、受样本边界约束的 `CencReader` seek/read，以及 `verify_m5` 的强制 range 覆盖负向断言。未发现候选把真实媒体、生产密钥或真实账号数据引入仓库的证据。

独立 AUDITOR 报告：
`audits/M5-MEDIA-CENC-RANGE-001-2026-12-07-reaudit-fdabe177.md`  
报告 blob SHA：`1dbf327825aeedf955651135b774ca964bb264fd`  
结论：`AUDIT_PASS_WITH_EXTERNAL_RU001_ACCEPTANCE_GATE`，P0=0 / P1=0 / P2=0；AUD-M5-004 在当前 code SHA 修复。Reviewer 未覆盖或替代 Auditor 的工作，也未发现足以推翻其技术结论的新证据。

## 阻断最终接受/合并的治理差距

- 实时 main 的 `docs/PARITY_MATRIX.md` blob SHA：`216db9974e58ad077259e1c22a5770d43518dc91`。
- 该文件 RU-001 行仍明确标记为 `PLANNED`。
- M5 当前候选验收表仍将 M5 的 AUDITOR / REVIEWER 状态保留为 PENDING；M5 工作项的写入范围没有授权修改 `docs/PARITY_MATRIX.md`。该路径不在 PR #5 的 11 个文件中，也不在当前 work item 已记录的允许范围内。
- M5 技术代码、Fixture、verifier 和精确 SHA CI 通过，不能替代 RU-001 的治理状态对账。Reviewer 不得自行扩大开发者白名单、修改 KEEP 矩阵、将 PLANNED 写成 PASS，或把该差距降为非阻断 P2。
- 需要维护者明确授权更新 `docs/PARITY_MATRIX.md`，或批准一个等价且可追溯的治理处置；完成后应将矩阵/验收账本的实际 SHA 与 M5 源、Fixture、verifier、CI 映射对齐，并重新执行独立 Reviewer 对实时 main / PR / 状态的核验。

## 决定与下一角色

**不批准合并；PR #5 保持 Draft / 未合并；M5 不标记完成。**  
这不是对 M5 技术实现的否定，而是 RU-001 的外部验收门禁仍未解除。

持续保留：
- `PM-CATALOG-017` 是 M6 KEEP，不得因 M5 结果而跳过；
- 全局 `PM-FIXTURE-029` 仍为 `PENDING_FIXTURE_AUDIT`；
- `AUD-M0-002` 仍是公开 Release 前强制来源权利门禁；
- 合成 Fixture / CI 不代表 live-upstream、生产 DRM、真实账号、物理设备或真实播放验证。

下一角色：**DEVELOPER（仅在维护者明确授权 RU-001 矩阵/治理处置后）**。在授权前，不修改 M5 代码/PR、不创建 M6 分支或 PR。授权处置合并/进入 main 后，再由独立 REVIEWER 重新核验并决定 M5 是否可接受。
