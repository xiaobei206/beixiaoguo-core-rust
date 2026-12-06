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
