# M5 独立 AUDITOR 复审报告 — M5-MEDIA-CENC-RANGE-001

日期：2026-12-07  
仓库：xiaobei206/beixiaoguo-core-rust  
基线 main：`e5c99a51d8f09bd0754a489dc82150191d47773b`  
审计代码 SHA：`fdabe1771221a6404d69f6b14a2b04a84c2f4559`  
当前 PR #5 HEAD：`3f0a32926214f9afa0ddb3310c61d029544416bb`  
活动分支：`rotator/m5-media-cenc-range-20261207`

## 决定

**AUDIT_PASS_WITH_EXTERNAL_RU001_ACCEPTANCE_GATE — P0: 0，P1: 0，P2: 0。**

本报告对 M5 当前候选的实现、测试、Fixture、依赖许可与授权路径完成技术审计。AUD-M5-004 已在当前代码 SHA 修复。**这不是 M5 最终验收或合并批准**：main 的 `docs/PARITY_MATRIX.md` 仍将 RU-001 标记为 `PLANNED`，且该文件不在本 M5 work item 的写入白名单。Reviewer 必须将其作为外部验收硬门禁；在获得授权处置前不得将 PR #5 合并或将 M5 标记为完成。

## 实时仓库、PR 与精确 SHA CI

- 实时 main HEAD：`e5c99a51d8f09bd0754a489dc82150191d47773b`；实时 rotator-state HEAD（审计提交前）：`110527cb5343bde9d03f7aeeabc9aa614c52d10d`。
- 实时分支清单仅有 `main`、`rotator-state`、`rotator/m5-media-cenc-range-20261207` 三个引用；满足两个常驻分支 + 一个活动 Milestone 分支。
- PR #4 实时状态为 CLOSED / MERGED，PR head `3f3c41b9422679f897fb4e181ab6d907602f35e8`，merge SHA `128ba6b04a6b4670dd7f1124cc34d68a74ac9e06`。M4 已完成独立审核、Reviewer 批准和合并；不存在可继续写入的活动 M4 PR。没有重开或创建替代 M4 PR/分支。
- PR #5 实时状态为 OPEN / DRAFT / 未合并，base main=`e5c99a51d8f09bd0754a489dc82150191d47773b`，head ref `rotator/m5-media-cenc-range-20261207`，精确 HEAD=`3f0a32926214f9afa0ddb3310c61d029544416bb`。没有其他打开的 PR。
- 代码 SHA `fdabe1771221a6404d69f6b14a2b04a84c2f4559`：Rust Fast CI #47806518079 / job 146585737144；Actions 的 `head_sha` 精确等于代码 SHA，status=completed、conclusion=success。以下必需步骤逐项 completed/success：release panic/unsafe policy、Format、Clippy、Build、Test、dependency license/advisory。工作区测试总计 **198 passed / 0 failed**；cargo-deny advisories/bans/licenses/sources 均为 ok。
- 当前 PR HEAD `3f0a32926214f9afa0ddb3310c61d029544416bb`：Rust Fast CI #47806894750 / job 146587030697；Actions 的 `head_sha` 精确等于 PR HEAD，status=completed、conclusion=success；同一组必需步骤全部 completed/success。
- 旧 SHA 的历史绿色 Run 不作为当前候选证据。当前状态文件与 PR 描述中的候选 SHA、PR HEAD 和两组 exact-SHA CI 已逐一核对。
- 本执行环境未提供 cargo/rustc/rustfmt；不声称本地 Rust 预检通过。以上为 GitHub Actions 精确 SHA 自动化结果。

## 完整差异与授权范围

PR #5 相对 main 的 11 个变更路径为：

- `Cargo.toml`、`Cargo.lock`；
- `crates/core-media/Cargo.toml`、`crates/core-media/src/lib.rs`；
- `crates/parity-cli/Cargo.toml`、`crates/parity-cli/src/main.rs`、`crates/parity-cli/tests/cli.rs`；
- `fixtures/m5/PROVENANCE.md`、`fixtures/m5/cenc_8byte_iv.json`、`fixtures/m5/encrypted_sample.json`；
- `docs/PARITY_ACCEPTANCE.md`。

代码 crate 仅为 `core-media` 与 `parity-cli`；Fixture 仅在 `fixtures/m5/**`；共享写入仅涉及 workspace manifest/lockfile 与 acceptance ledger。所有路径均落在当前 M5 `allowed_paths` 或 `shared_write_allowlist` 内。未发现对 `docs/PARITY_MATRIX.md`、其他 milestone crate 或未授权目录的修改。PR patch 未发现删除/屏蔽既有测试或弱化断言。

Cargo 增加的是仓库内 `core-media` workspace crate；AES 使用现有 workspace 依赖，未引入新的外部 crate。根 workspace/package 许可证仍为 MIT；当前 exact-SHA dependency license/advisory 检查通过。

## M5 KEEP 与实现核验

### RU-001：MP4 metadata / CENC AES-CTR / Range / Seek

**AES-CTR 与 Range**
- `CencCipher` 支持 AES-128；8-byte IV 按 `IV || 0^64` 扩展，16-byte IV 原样使用。字节位置以 sample-relative offset 计算，支持非对齐起点和跨 AES block。
- `apply_at` 在 XOR 前检查半开区间加法、最后一个 counter block 和 counter 溢出。溢出不会造成输入 buffer 部分改写；测试覆盖 all-FF counter、17-byte 溢出、最后 counter block 最后一个字节可用、跨 block 溢出和 offset overflow。
- `decrypt_range` 先验证 chunk、sample range、source offset + sample length，再按不超过 `MAX_CENC_CHUNK_BYTES` 的缓冲区分块读取、解密和写出。任意 Byte Range 使用半开区间；无媒体文件创建/落盘路径。
- `CencReader` 限制 source/sample 范围、分块 Read，并支持受边界约束的随机 Seek；offset 与 sample-relative cipher state 保持一致。

**MP4 metadata parser**
- Parser 对 source byte cap、box count 和 nesting depth 设定上限；检查短 header、extended-size、size-zero、UUID 附加 header、box size/header 关系、parent bounds 与 checked offset arithmetic。
- `meta` FullBox 跳过 4-byte FullBox header 后解析子 box；容器解析按 parent 的边界推进，不复制媒体 payload。
- 单元测试实际断言 offset/size/header/payload/child offsets，并覆盖 extended-size、size-zero、普通/extended UUID、meta、source cap、parent overrun、box count/depth 与损坏 header。

### AUD-M5-001 / 002 / 003 复核

- AUD-M5-001：当前 `apply_at` 对完整调用范围及最后 counter block 做 mutation 前预检；`decrypt_range` / `CencReader::new` 对 source offset + sample length 溢出拒绝。错误路径的 buffer/sink 不被修改测试保留。
- AUD-M5-002：`fixtures/m5/cenc_8byte_iv.json` 含独立生成的 8-byte-IV 合成密文与 `IV || 0^64` counter 约定。当前 verifier 对两个 IV 长度分别执行七组 Byte Range 和随机 Seek 的逐字节 oracle；原 16-byte-IV fixture 保留。前轮独立复审已用独立 Python cryptography AES-128-CTR 重算两组向量并匹配。
- AUD-M5-003：parser 结构与边界用例保留，覆盖多种 box header 形式和嵌套父边界，不只是 FourCC 名称比较。

### AUD-M5-004：已修复

- `require_m5_ranges` 现在要求 `test_ranges` 存在、非空、项目数精确匹配并与指定覆盖集合完全一致；另检查完整样本、非对齐起点与跨 AES block 范围。
- 16-byte-IV 与 8-byte-IV 两组各自保留七项强制范围；8-byte-IV 的起点 3、15、16、29 均保留。
- 新增负向测试，证明空、缺失和不足范围集均失败。
- `verify_m5` 拒绝空 plaintext/ciphertext/source/MP4 boxes、空 parse tree、不完整 top-level/nested structure assertions；top-level box 顺序必须与解析结果一致，关键 nested box 必须实际出现在解析树中。
- 以上实现与测试位于当前候选 `fdabe1771221a6404d69f6b14a2b04a84c2f4559`；当前代码 SHA 与 PR HEAD 均已有精确绿色 CI。AUD-M5-004 关闭。

## Fixture、来源与安全边界

- Fixture provenance 记录数据均为独立生成的合成明文、密文与 MP4 metadata；8-byte-IV AES-CTR oracle 来自独立 Python cryptography 实现。未发现 Go source/test、抓取的线上媒体、真实账号标识、Cookie、Token、设备档案或生产 DRM KeyMaterial。
- `core-media` 入口 `forbid(unsafe_code)`；没有 unsafe 代码或媒体文件写入路径。
- 媒体临时缓冲由 caller-owned Read/Seek 与 Write 接口承载；单次 chunk 有 1 MiB 上限。测试及代码表明范围处理按 chunk 工作，不会把整集媒体载入单个 Vec。
- 合成 Fixture、Fake input 和 CI 只能证明离线候选行为，不能证明 live-upstream、生产 DRM、真实账号、物理设备或真实播放。

## 外部验收门禁（仍阻断最终 M5 接受/合并）

- main `docs/PARITY_MATRIX.md` 的 RU-001 行仍为 `PLANNED`。该路径不在当前 M5 的 `allowed_paths` / `shared_write_allowlist`。本审计未修改矩阵，也未扩大授权。
- 该状态与 M5 退出条件要求的 parity evidence 不一致。必须由维护者授权的矩阵更新，或明确批准的等价治理处置，记录 RU-001 的已实现状态与源/测试/CI 映射。
- 在该门禁解决前：PR #5 保持 Draft / 未合并；Reviewer 不得批准合并；M5 不得标记 PASS/完成。
- 持续保留：`PM-CATALOG-017` 是 M6 KEEP；`PM-FIXTURE-029` 仍待全局 Fixture 审计；`AUD-M0-002` 是公开 Release 前强制来源权利门禁。生产 Legacy signer、Android/iOS host CSPRNG wiring 仍未证明。

## 最终审计结论与下一角色

- M5 当前代码/测试/Fixture/范围/许可技术审计：**PASS，P0=0 / P1=0 / P2=0**。
- M5 最终 parity acceptance：**BLOCKED_PENDING_AUTHORIZED_RU001_DISPOSITION**。这是尚未完成的治理验收门禁，不是把 RU-001 或其他 KEEP 标记改写为通过。
- 下一角色：**REVIEWER**。Reviewer 应重读实时 main、state、PR #5 diff、当前两个精确 CI 和本报告；独立确认当前分支清单和 RU-001 授权处置。不得在矩阵门禁解除前合并 PR #5。
