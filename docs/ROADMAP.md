# ROADMAP — M0–M8 唯一里程碑调度基准

本文件是 Milestone 编号、目标、允许 Crate 和退出标准的唯一真源。ROTATOR_STATE 必须引用本表，不得重编号。

## 共享写入白名单
M1–M8 可在当前阶段必要时受控修改：Cargo.toml（只添加本阶段 crate/member/依赖）、Cargo.lock（对应锁文件）、docs/PARITY_ACCEPTANCE.md（追加证据）。除此之外严格执行 allowed_crates 与 allowed_paths。

## M0–M8 总控表

| 阶段 | allowed_crates / 路径 | 工作内容 | 必须验收 |
|---|---|---|---|
| M0 | 全仓初始化 | 读取 Go Core 源码/测试，记录精确 SHA；M0 独立读取 lvguo-core 并提炼 TECH_REFERENCE；冻结 PARITY_MATRIX；建立脱敏/合成 Fixture 规则、Cargo Workspace 初始骨架、deny.toml、Rotator 状态与 CI | 基线矩阵覆盖真实 Go 导出 API/关键内部状态机；Clean-room 审计通过；rust-ci 首绿；不声称业务代码已迁移 |
| M1 | core-model, parity-cli | DTO、配置、稳定错误码、公共序列化/空值语义；对账 CLI 骨架 | Golden JSON、缺省值、null/省略/空字符串、错误模型读取真实 Fixture 对账 |
| M2 | core-protocol, parity-cli | HTTP Transport、连接/响应预算、设备画像/注册/激活/恢复、签名族与请求契约 | 合成签名向量、Fake Transport、设备状态机/取消/拒绝恢复测试全绿 |
| M3 | core-protocol, parity-cli | 目录、搜索、联想、详情、分季、人物、推荐、榜单、筛选及 Go KEEP API | 每个 KEEP API 映射、脱敏 Golden 响应/Fake server/分页/错误边界对账通过 |
| M4 | core-playback, parity-cli | 播放路线、Dynamic/DASH 解析、播放身份、DRM/KeyMaterial 关联和诊断 | 路线顺序、请求预算、错误降级、密钥上下文/生命周期回归全绿 |
| M5 | core-media, parity-cli | MP4 Box 解析、CENC AES-CTR、分块解密、任意 Byte Range/随机 Seek | 合成加密样本字节级对账；非零 offset 与块边界覆盖；有界峰值内存、零媒体落盘 |
| M6 | core-runtime, rpc-http, parity-cli | 统一 Facade、生命周期、有界并发/取消、内存缓存与窗口预加载、本地 HTTP RPC、Range 206 媒体端点 | 生命周期/并发断连/取消/资源回收/并发 Range 集成测试通过 |
| M7 | core-ffi, bindings/, parity-cli | C-ABI、cbindgen 头文件、JNI、Swift/Kotlin 轻量 SDK、版本与更新 Manifest/校验接口、AAR/XCFramework | C ABI/符号表/所有权/panic 边界测试；Android AAR 和 iOS 15.0 XCFramework + 冒烟构建成功 |
| M8 | 全仓受控审计 | 全域安全、并发、性能、依赖/license、来源权利、API/ABI、文档与 Release Candidate；只修复已发现问题和完善发布流程 | 全部 P0/P1 关闭、KEEP 全覆盖、Fast/Mobile CI 精确 SHA 全绿、Release 预检通过，进入 RELEASE_CANDIDATE |


## M4 深度重规划与垂直工作切片（root_attempt_count 首次达到 100）

M4 仍严格属于 `core-playback` 与 `parity-cli`；本拆分不扩大允许 Crate，不改变 M4 退出标准，不把 CI 通过当作业务验收，也不改变任何 KEEP。Go Core 兼容基线固定为 `xiaobei206/beixiaoguo-core@b4e4685d1f41246b2d418c68322853c4b88a3541`。lvguo-core 仅允许 M0 clean-room 技术参考，本阶段禁止读取或复制。MIT-only 继续生效。

由于 M4 连续出现多轮单体解析/路由实现与逐段格式修补造成的构建回归，执行路线改为按模块边界推进，每个垂直切片先完成完整失败证据收集，再一次性修复该切片并以精确 SHA 等待 CI 完成：

1. **M4A — 播放模型、选流与媒体响应解析**：补齐播放/流候选模型、设备能力选流、Dynamic/DASH 响应解析、每条受保护流的独立 KeyMaterial 关联、密钥派生及 Debug/序列化脱敏。使用纯合成 Fixture；不得出现真实账号、Cookie、身份值或生产 DRM 密文。
2. **M4B — 播放身份生命周期**：与持久化目录设备画像隔离；实现 TTL、generation、single-flight 刷新、失效/关闭和迟到结果防发布。明确区分单个调用方取消、共享刷新取消及 cache invalidate/close，并用并发回归测试验证。
3. **M4C — 通用播放路由协调器**：独立维护路线顺序、每路线尝试上限、单一不可重置请求预算、响应体上限、错误分类、降级条件、fallback 上限与诊断。认证/限流/服务端/超时/取消等终止性错误不得静默降级。
4. **M4D — V103 协议适配器**：独立验证 VideoTab、SingleV5、DynamicV5、MultiV5、NoSceneMultiV5、Legacy 的请求方法、路径、Query、Gzip body、headers、origin failover 与 fallback URL 语义。必须核验与 M2 `core-protocol` 签名器/Transport 的真实接线；没有明确可验证的签名后端时，Legacy 保持禁用，不得用 mock 成功冒充。
5. **M4E — 端到端 parity 与验收闭环**：用脱敏 Golden Fixture 和 Fake Transport 覆盖真实 V103 adapter → resolver → parser → selection → diagnostics 全链路；执行 `parity-cli verify-m4`、全 KEEP 对账和精确候选 SHA CI。完成后交给独立 AUDITOR，再由 REVIEWER 独立核验；未审计前不得进入 M5。

当前候选已有 M4A/M4B/M4C 的主体实现与 V103 adapter 原型；这只表示实现进度，不表示 M4D/M4E 完成或 M4 技术验收通过。后续执行必须逐项验证、修复和留证，不得跳过 M2 签名接线、身份取消并发语义或独立审计。

本次深度重规划保留既有 failure_group_id 与累计失败计数：`root_attempt_count=100` 时记录重规划点，之后从原累计值继续递增；下一次重规划门槛为 150。策略切换和失败 streak 只按永久 `ROTATOR_AUTOMATION_POLICY.md` 更新。

## 每阶段的通用退出条件
1. 当前阶段代码与测试有精确 code_sha；所有适用 CI 必须在该 SHA 上 completed/success。
2. AUDITOR 审计同一 SHA，报告列出 P0/P1/P2 和证据。REVIEWER 独立复核。
3. 业务 parity 证据写入 docs/PARITY_ACCEPTANCE.md；不得以 CI 绿色替代上游/真机验证。
4. 无未关闭 P0/P1、无越界、无敏感数据、无 KEEP 降级。
5. 通过后 REVIEWER 原子更新 rotator-state，自动创建下一 work item 并切回 DEVELOPER。

## 永久自动接力与失败恢复
失败计数、连续三次同根因自动换路、累计五十次深度重规划、精确 SHA CI 清障及 NEEDS_HUMAN 外部权限边界，唯一遵守 [ROTATOR_AUTOMATION_POLICY.md](ROTATOR_AUTOMATION_POLICY.md)。历史六次熔断和策略切换上限已废止；不得重置累计失败计数或降低 KEEP。

## Release 状态机
M8 通过 → RELEASE_CANDIDATE。若来源权利/依赖许可门禁未通过，转 BLOCKED_ON_RIGHTS。通过后在精确 code_sha 打版本 Tag 并触发 release.yml → RELEASE_IN_FLIGHT。下一轮 REVIEWER 核验 workflow success、Tag 指向、published Release、AAR、iOS XCFramework、C 头文件、SDK 文档、SBOM 与每件资产 SHA-256。全部通过才写 DONE。失败按基础设施或工程缺陷分类；工程修复必须重新走开发/审计/审核。
