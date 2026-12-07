# M5 独立 AUDITOR 报告 — M5-MEDIA-CENC-RANGE-001

日期：2026-12-07  
仓库：`xiaobei206/beixiaoguo-core-rust`  
审计对象：PR #5，分支 `rotator/m5-media-cenc-range-20261207`  
基线：`main` / `e5c99a51d8f09bd0754a489dc82150191d47773b`  
当前 PR HEAD（含验收账本文档）：`69d5a803e12c9eed1d93afb4d376a10db7e6d274`  
代码实现 SHA：`4cf596ab978900fed3a21f717a70a52ef1f5d6a6`

## 决定

**AUDIT_RETURN_TO_DEVELOPER** — P0: 0，P1: 1，P2: 2。  
PR #5 必须保持 Draft / 未合并。将以下三个发现合并为同一 M5 work item 的一次修复批次；不要创建替代分支或第二个 PR。当前审计未修改任何生产代码或测试。

## 实时 PR、分支与 CI 证据

- 实时 PR #5 为 OPEN / DRAFT，base 是 `main` SHA `e5c99a51d8f09bd0754a489dc82150191d47773b`，HEAD 是 `69d5a803e12c9eed1d93afb4d376a10db7e6d274`。
- 实时分支清单只有 `main`、`rotator-state`、`rotator/m5-media-cenc-range-20261207`；满足两个常驻分支加一个活动里程碑分支，PR #5 是唯一打开的活动里程碑 PR。
- 代码 SHA `4cf596ab978900fed3a21f717a70a52ef1f5d6a6`：Rust Fast CI run [#47800211579](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47800211579)，job `146564003868`，API 返回 `head_sha=4cf596ab978900fed3a21f717a70a52ef1f5d6a6`、completed/success。panic/unsafe policy、Format、Clippy、Build、Test、dependency license/advisory 全部成功。
- PR 文档 HEAD `69d5a803e12c9eed1d93afb4d376a10db7e6d274`：Rust Fast CI run [#47800473950](https://github.com/xiaobei206/beixiaoguo-core-rust/actions/runs/47800473950)，job `146564926667`，API 返回 `head_sha=69d5a803e12c9eed1d93afb4d376a10db7e6d274`、completed/success；相同必需步骤全部成功。两次 run 均核对了真实 job steps 和完整 job 日志。日志中的各 Rust test binary 合计 194 passed、0 failed；cargo-deny 输出 advisories/bans/licenses/sources 均为 `ok`。
- 本地执行容器没有 `cargo`、`rustc`、`rustfmt`，本报告不声称本地 Rust 预检通过。
- 独立复核 M5 Fixture 的 143-byte plaintext/ciphertext 对：使用本环境的 Python `cryptography` AES-128-CTR，以 Fixture 中的 16-byte key/IV 重新加密，所得 ciphertext 与 `fixtures/m5/encrypted_sample.json` 完全相同。
- 十个 PR 变更文件均属于本阶段允许范围：Workspace/Cargo lock、`core-media`、`parity-cli`、`fixtures/m5` 与 `docs/PARITY_ACCEPTANCE.md`；未发现无关路径变更。CI 证明自动化构建与离线合成测试通过，不证明 live upstream、生产 DRM、真机或真实播放。

## 发现

### AUD-M5-001 — P1 — AES-CTR offset / counter exhaustion 缺少可验证的拒绝边界

**证据**

- `crates/core-media/src/lib.rs:227-252`：`CencCipher::apply_at` 检查了初始 counter 与 `offset / 16` 的加法，但没有先验证半开字节范围 `offset + bytes.len()` 是否可由该 API 的 `u64` sample-relative offset 域表达。循环在每一块处理完之后才于第 249 行尝试递增 counter。
- 同一函数在 counter exhaustion 时可能先 XOR 完当前块，再返回 `MediaError::CounterOverflow`。例如 initial counter 为 `[0xff; 16]`、offset 为 0、输入长度为 17 时，前 16 字节已被修改，随后第 249 行递增失败。
- `docs/PARITY_MATRIX.md:61` 的 RU-001 验收明确要求 offset/block-boundary **overflow tests**。目前 `crates/core-media/src/lib.rs:568-625` 覆盖普通越界、7-byte IV 拒绝和 chunk cap，却没有测试 offset/length 溢出、counter exhaustion 或失败时输入缓冲区的状态。`verify_m5` 的所有 Fixture range 都是有效小范围。

**影响**

当前实现包含若干 checked arithmetic 分支，但这些关键失败路径没有被验收测试证明；公共的 `apply_at` 也未提前拒绝不可表示的半开范围。调用者在处理 `Err` 时若错误地复用被部分修改的 buffer，会得到混合变换数据。它不应被当作 M5 overflow 验收已完成。

**修复标准**

在同一批次内为 `apply_at` 定义并执行明确的 overflow 语义：至少在变更输入前检查字节范围和所需 counter block 是否可表示；对 counter exhaustion 做确定性回归测试，并断言错误不会留下未声明的部分转换（推荐预检后再变更）。添加 `source_offset + sample_len` 溢出与相关 Range 边界测试，且不得降低现有检查或把失败转成成功。随后重新跑完整 verifier 和新的精确 SHA CI。

### AUD-M5-002 — P2 — CENC 8-byte IV 路径缺少独立向量验收

**证据**

- `crates/core-media/src/lib.rs:255-262` 接受 8-byte 与 16-byte IV；8-byte 路径通过保留前 8 字节并将低 64 位 counter 清零来扩展。
- 当前测试常量 `IV` 是 16 bytes；`crates/core-media/src/lib.rs:568-590` 只验证 7-byte IV 被拒绝。Fixture 的 `iv_hex` 也是 16 bytes，`parity-cli verify-m5`（`crates/parity-cli/src/main.rs:341-345`）只使用该单一 IV。

**影响**

代码意图与 CENC 的 8-byte IV 处理路径可读，但当前精确 CI 没有证明 8-byte IV 在非对齐 Range、AES block 边界和随机 Seek 下的字节级兼容。

**修复标准**

在同一批次添加独立生成的 8-byte-IV 合成向量（显式记录 counter 约定与 provenance），至少覆盖非对齐 offset、跨 block Range 以及 `CencReader` 随机 Seek；保留当前 16-byte-IV oracle 和非法长度测试，并让 `verify-m5` 实际读取/验证新向量，而不是硬编码通过。

### AUD-M5-003 — P2 — MP4 box-tree 声称支持的边界格式缺少正向回归向量

**证据**

- `crates/core-media/src/lib.rs:123-146` 实现 extended-size、size-zero 与 UUID header 分支；`163-169` 对 `meta` full-box 前缀跳过 4 bytes。
- 当前 `parses_nested_boxes_and_rejects_invalid_sizes`（`crates/core-media/src/lib.rs:526-565`）验证的是普通 32-bit size 嵌套树，以及截断 extended-size/小于 header 的错误；没有有效的 extended-size box、size-zero box、UUID box 或 `meta` full-box + children 的 fixture/test。默认 `max_source_bytes` 限制也没有单独回归测试。

**影响**

安全实现路径目前主要依赖静态阅读而非可复现测试；后续重构可能破坏这些边界而仍由当前样本保持绿色。

**修复标准**

增加小型合成盒测试覆盖有效 extended-size、size-zero 到 parent/file end、普通与 extended UUID header、`meta` FullBox 前缀、source-size 上限和必要的 parent-boundary 拒绝。检查每项断言确实对树的 offset/size/payload/children 做精确验证，不只验证 FourCC 在任意深度出现。

## 已核对且未发现阻断项的区域

- MP4 size/parent bounds、checked box end/payload offset、nesting depth、box count 与默认 metadata cap 的主要实现路径有边界检查；没有发现由当前解析循环直接导致的越界索引路径。
- 默认 chunk 为 256 KiB，最大 chunk 为 1 MiB；`decrypt_range` 工作缓冲区按 `min(range length, chunk_size)` 分配，`CencReader` 每次读取不超过 chunk_size。PR 没有加入 media filesystem/cache API。
- 合成向量的 16-byte-IV 加密数据与独立 AES-CTR 计算匹配，非零 source offset、跨 block Range、读/Seek 与默认/显式 `verify-m5` CI 均有覆盖。
- 根许可证/新 crate policy 未被改写；两次精确 SHA CI 的依赖 license/advisory 检查成功。没有观察到 Go 源码、Go tests、真实媒体、生产 DRM key 或凭证进入本次 diff。
- 以下全局门禁仍保留，不能因 M5 技术审计而关闭：`PM-CATALOG-017` 是 M6 KEEP；`PM-FIXTURE-029` 仍需全局 Fixture 审计；`AUD-M0-002` 是公开 Release 前的来源权利门禁。当前证据不主张 live-upstream / physical-device / production playback 验收。

## 下一角色

**DEVELOPER**：在现有 PR #5 / 现有 M5 分支中一次性修复 AUD-M5-001/002/003；完整复核 KEEP 与变更路径，进行一次完整预检（工具链不可用时如实记录），一次性批量提交并核验新代码 SHA 与更新后 PR HEAD 的精确 CI。新候选完成后再交独立 AUDITOR；本 AUDITOR 不批准、不合并。
