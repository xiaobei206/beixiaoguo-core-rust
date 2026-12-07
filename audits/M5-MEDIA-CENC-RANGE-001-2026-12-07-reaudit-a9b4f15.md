# M5 独立 AUDITOR 复审报告 — M5-MEDIA-CENC-RANGE-001

日期：2026-12-07  
仓库：xiaobei206/beixiaoguo-core-rust  
基线 main：e5c99a51d8f09bd0754a489dc82150191d47773b  
当前代码候选：a9b4f15ba59f7c8f7f3a0887177277fbea5793ce  
当前 PR #5 HEAD（含验收账本）：25c5b6b3b78c1f58b41c204cf91ddb717b062b7a

## 决定

**AUDIT_RETURN_TO_DEVELOPER — P0: 0，P1: 0，P2: 1。**

上轮 AUD-M5-001（counter/range 预检）、AUD-M5-002（8-byte IV 独立向量）、AUD-M5-003（MP4 结构边界测试）在当前候选中已有可核验修复。本轮发现新的 P2 验收器健壮性缺口：verify-m5 可接受空的范围 Fixture 并跳过对应字节级验证。PR #5 必须继续保持 Draft / 未合并；在同一 M5 work item 批量修复后再交独立复审。

## 实时 PR、分支和精确 SHA CI

- 实时 PR #4 已关闭并合并，merge SHA 为 128ba6b04a6b4670dd7f1124cc34d68a74ac9e06。没有活动 M4 PR 可继续写入；本轮没有重开或替代 PR #4。
- 实时 PR #5 为 OPEN / DRAFT，base main=e5c99a51d8f09bd0754a489dc82150191d47773b，活动分支 rotator/m5-media-cenc-range-20261207，精确 HEAD 为 25c5b6b3b78c1f58b41c204cf91ddb717b062b7a。
- 实时分支库存仅有 main、rotator-state、该唯一活动 M5 分支；唯一打开 PR 为 #5，符合两个常驻分支加最多一个活动里程碑分支的约束。
- 代码 SHA a9b4f15ba59f7c8f7f3a0887177277fbea5793ce：Rust Fast CI run 47802671448 / job 146572493769。Actions API 的 head_sha 与该精确 SHA 匹配，status=completed、conclusion=success。panic/unsafe policy、Format、Clippy、Build、Test、dependency license/advisory 均成功。
- 当前 PR HEAD 25c5b6b3b78c1f58b41c204cf91ddb717b062b7a：Rust Fast CI run 47803595461 / job 146575650917。Actions API 的 head_sha 与该 PR HEAD 精确匹配，status=completed、conclusion=success。所有必需步骤成功。
- 两次当前候选 workflow 各报告 197 passed / 0 failed，cargo-deny advisories/bans/licenses/sources 均为 ok。先前文档快照 05ab0a08d2272c2dd72f826bd69168bc44233a39 的 run 只作为历史证据，不替代当前 PR HEAD CI。
- 本节点环境未提供 cargo/rustc/rustfmt；不声称本地 Rust 预检通过。CI 和合成测试不等同 live-upstream、生产 DRM、真机或真实播放验收。

## 上轮 Finding 复核

### AUD-M5-001 — 已修复

crates/core-media/src/lib.rs 中 CencCipher::apply_at 在 XOR 前检查 offset + len、最后所需 counter block 和初始 counter 的加法。测试覆盖 all-FF counter 的 17-byte 输入、错误时输入缓冲区不变、最终 counter block 的最后一个字节可用、跨 counter 边界拒绝和 u64 半开 range 溢出。另有 source_offset + sample_len 溢出拒绝，并断言 sink 没有收到输出。

### AUD-M5-002 — 已修复

fixtures/m5/cenc_8byte_iv.json 包含独立生成的合成向量，并明确记录 IV || 0000000000000000 的 counter 约定。verify-m5 读取该向量并驱动七个 range 与随机 Seek 检查，原 16-byte-IV oracle 保留。我使用独立 Python cryptography AES-128-CTR 分别重新生成两个 Fixture 的密文；16-byte-IV 的 143 bytes 和 8-byte-IV 的 108 bytes 均精确匹配。

### AUD-M5-003 — 已修复

core-media parser 测试已覆盖有效 extended-size、size-zero、普通与 extended UUID、meta FullBox 子盒偏移、metadata source cap 和父容器越界；断言核对 box size/header/payload range/child offset，不仅比较 FourCC。

## 新发现

### AUD-M5-004 — P2 — verify-m5 可因空范围数组而跳过字节级 parity

**位置：** crates/parity-cli/src/main.rs 的 390–393、501–504 行附近（当前 PR HEAD 文件）。

**证据：**
- verify-m5 只确认 sample["test_ranges"] 和 eight["test_ranges"] 是数组，然后遍历；没有要求非空、最少项目数或必要覆盖。
- 若 8-byte-IV 的 ranges 数组为空，对应 decrypt_range、CencReader 随机 Seek 的比对循环完全不运行。当前 8-byte-IV 字节级验收就是由这个循环驱动。
- MP4 样本的 boxes_hex、expected_top_level 与 expected_nested 也没有强制非空：空 tree 与空 expected_top_level 可相等通过，expected_nested 对空数组的 any 检查也通过。
- 当前签入 Fixture 实际包含有效范围和结构数据，当前 CI 全绿；此 finding 是防止未来误编辑 Fixture 造成验收静默失效的缺口，并非声称当前 Fixture 已失败。

**影响：** verify-m5 可能在不再证明计划要求的非对齐 Range、AES block 边界跨越和 8-byte-IV 随机 Seek 的情况下继续返回成功，从而削弱 M5 的可重复验收证据。

**修复标准：** 在同一批次中要求 plaintext/ciphertext 与 MP4 box Fixture 非空、expected structural assertions 非空；明确验证范围覆盖，不得仅接受任意数组。至少包括整样本、非对齐 offset、跨 AES block 边界的范围，并保留当前 8-byte-IV 七个测试点（包括起始 offset 3、15、16、29）。添加负向回归以证明空/缺失/不足范围集会失败。不得硬编码 PASS、削弱现有断言或绕过 verifier。

## 范围、来源和持续门禁

- PR 变更文件为 Cargo workspace/lock、core-media、parity-cli、fixtures/m5 与 docs/PARITY_ACCEPTANCE.md，均位于当前授权路径或共享白名单。没有发现无关路径变更。
- Cargo 包保持 MIT；当前精确 SHA 的依赖 license/advisory 检查通过。Fixture 明确声明使用合成数据，不包含真实媒体、凭证或生产 DRM KeyMaterial；未发现 Go 源码/测试进入本次 diff。
- **外部验收阻断仍打开：** live main 的 docs/PARITY_MATRIX.md 中 RU-001 仍是 PLANNED，且该路径不在当前 M5 allowlist。本审计没有编辑矩阵，也没有扩大授权。该门禁须由授权的矩阵更新或明确批准的等价治理处置解决；在解决前不得宣称 M5 parity 完整接受，也不得合并 PR #5。
- PM-CATALOG-017 仍是 M6 KEEP；PM-FIXTURE-029 仍待全局 Fixture 审计；AUD-M0-002 仍是公开 Release 前强制来源权利门禁。生产 Legacy signer 和宿主 CSPRNG wiring 仍未证明。没有 live-upstream、真机或生产播放声明。

## 下一角色

**DEVELOPER：**继续同一 M5 work item、分支和 PR #5；在一个批次中修复 AUD-M5-004，做完整允许路径/KEEP 检查，并对新代码 SHA 与更新后 PR HEAD 核验精确 CI。不要改 docs/PARITY_MATRIX.md，不创建替代分支或新 PR。随后交独立 AUDITOR；在 RU-001 矩阵门禁获得授权处置前，REVIEWER 不得合并。
