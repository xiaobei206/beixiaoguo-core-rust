# AGENTS.md — beixiaoguo-core-rust 工程铁律

本文件约束所有人工贡献者及 DEVELOPER、AUDITOR、REVIEWER。冲突时，维护者当前明确指令优先，其次为本文件、已批准 ADR 和当前 ROTATOR_STATE。

## 1. 项目定位与边界
- 仓库：xiaobei206/beixiaoguo-core-rust；默认分支 main。
- 交付独立、平台无关的 Rust Core：C-ABI / iOS 15.0 XCFramework、JNI / Android AAR、本地 HTTP RPC 与 SDK 文档。
- 不包含 Android/iOS UI、播放器渲染、客户端倍速控制或 App 生命周期实现。Core 提供协议、播放资源、必要的 DRM 数据/解密、切集和稳定的跨端调用契约。
- Go 版 xiaobei206/beixiaoguo-core 是业务兼容基线；Amor5207/lvguo-core（GPL-3.0）仅为技术参考。不得用技术参考推翻 Go Core 已验证的正确业务语义。

## 2. MIT 许可与来源合规
- 仓库采用且仅采用 MIT License。根目录必须有完整 LICENSE；Cargo 包元数据必须声明 license = "MIT"。
- 不得生成 MIT OR Apache-2.0、Apache-2.0、双许可证或其他替代表述。
- MIT 决策不自动授予 Go Core、上游 OpenHongguo、第三方贡献、素材或外部项目代码的再许可权。默认独立实现；逐项记录来源、许可证、归属和可用权利。未确认可再许可的第三方实现不得复制进本仓库。
- 依赖策略禁止 GPL/AGPL 及其他与本项目 MIT 分发目标不兼容的依赖；例外必须由维护者书面授权并在 Release 前重新评估。不得把外部参考仓库作为运行时依赖。
- M0–M8 可以继续推进；公开 Release 前，AUDITOR/REVIEWER 必须确认根 LICENSE、代码来源清单、依赖许可证、NOTICE/归属要求和再许可权利审查全部通过。存在未解决来源权利问题时进入 BLOCKED_ON_RIGHTS，不得发布。

## 3. Clean-room 技术参考边界
- 仅 M0 的 DEVELOPER 可读取 lvguo-core 源码，用于提炼抽象规格到 docs/TECH_REFERENCE.md，并记录读取日期、精确 commit SHA、主题和审计结论。
- TECH_REFERENCE 只能记录能力边界、协议级可观察行为、数据流、性能思路、安全约束和本项目验收条件；禁止粘贴 GPL 源码、逐行翻译、同构伪代码、原样测试向量或受保护实现表达。
- M1–M8 的 DEVELOPER 与 AUDITOR 不得直接读取/拉取 lvguo-core 源码。必须补充新外部参考时，由 REVIEWER 显式开启 TECH_REFERENCE_UPDATE，限定资料与范围并由 AUDITOR 审查合规。
- 此纪律降低复制风险，不构成法律意义上的洁净室保证。

## 4. 角色和唯一状态源
- 任务状态唯一来源：rotator-state 分支的 docs/ROTATOR_STATE.md。每轮先读状态，再读 main 的本文件、docs/ROTATOR_PROMPT.md、docs/ROADMAP.md 和当前工作项所需文档。
- DEVELOPER：只改 allowed_crates、allowed_paths 和 shared_write_allowlist；实现功能/测试/修复，不得自审或宣布审核通过。
- AUDITOR：只审精确 code_sha 及相对已审基线的 diff；不得修改生产代码、测试代码或替开发者修复。
- REVIEWER：独立核验 GitHub 真实提交、diff、AUDITOR 报告、精确 SHA 上必需 CI；作出推进、退回、重审、熔断和 Release 决策。
- 任何角色每轮只执行状态文件指定的一个角色任务，完成交接后结束本轮。

## 5. Milestone 与写入范围
- M0–M8 编号及退出标准仅以 docs/ROADMAP.md 为准。
- M1 起 parity-cli 必须逐阶段扩展并读取真实 fixtures；不得用硬编码断言伪造 parity 结果。
- M1–M8 的受控共享白名单仅为 Cargo.toml、Cargo.lock、docs/PARITY_ACCEPTANCE.md；只允许追加当前阶段必须的 workspace member、依赖及验收证据。
- 未经 REVIEWER 重新授权不得跨 Milestone 偷跑、改变冻结公共契约或扩大 allowed_paths。
- 不得通过删除、跳过、降级或改标 DROP 来绕过 PARITY_MATRIX 中任何 KEEP 项。只有维护者可以改变兼容目标。
- 不得把未实现功能用 TODO、todo!、unimplemented! 或空壳返回伪装成完成。

## 6. 业务兼容、Fixture 与隐私
- Go Core 的 KEEP 项必须保持 JSON 字段名/类型/大小写、null/省略/空字符串语义、分页、错误分类、设备生命周期和播放路线等可观察行为。
- 真实 Cookie、token、设备凭证、个人资料、私有签名密钥和真实 DRM KeyMaterial 禁止入库。使用脱敏快照、合成凭证及合成媒体向量。
- Observed、Hypothesis、Tested、Live-upstream-verified、Physical-device-verified 必须分开标记；CI 成功不得描述为真实线上/设备通过。

## 7. Rust 安全、异步、媒体与 FFI
- Workspace rust lint 必须 unsafe_code = "deny"；Clippy 至少拒绝 unwrap_used、expect_used、panic、todo、unimplemented，并保持 -D warnings。
- Release profile 显式 panic = "unwind"。不得以 panic=abort 配合 catch_unwind 的假安全策略。
- unsafe 仅允许在 core-ffi 的最小边界；每个 unsafe 操作必须局部 #[expect(unsafe_code, reason = "...")]，说明并证明指针有效性、长度、别名、生命周期、线程安全与所有权不变量，并有针对性测试。不得整 crate blanket allow。
- 所有 C ABI/JNI 入口校验空指针、长度、UTF-8、句柄状态和线程/重入限制；用 catch_unwind 捕获可展开 panic，不允许 Rust panic 穿越 ABI；可能已损坏的有状态句柄须标记 poisoned，禁止继续复用。
- 跨 FFI 返回的堆字符串只能由 bxg_free_string 释放；不得混用 Rust/C/Java/Swift allocator。
- CENC/MP4 数据路径必须分块、有界缓冲、支持正确 Byte Range/Seek；严禁整集读入单个 Vec 或写明文/密文视频临时文件。必要 MP4 元数据缓冲必须有硬上限。
- Tokio 异步路径不能无界 spawn_blocking；阻塞池、CPU 任务、预加载、缓存、请求数、并发和响应体都必须有限并可取消。
- Core 的热更新只负责版本/ABI/Manifest/长度/SHA-256/目标平台校验和状态；动态库安全切换、启动探活、attempt 标记与崩溃回退由宿主负责。运行中的库不得自覆盖。

## 8. 失败升级与硬熔断
- 同一根因问题簇使用 failure_group_id；所有拆分子任务继承 root_attempt_count、strategy_switch_count 和 failure_group_id，不得重置。
- 代码/测试/架构失败：第 1–2 次常规修复；第 3 次必须提交独立 RCA 且禁止重复前次方案；第 4–5 次允许切换方案或拆分任务但不得降低 KEEP；第 6 次仍失败或 strategy_switch_count > 2 时 NEEDS_HUMAN。
- Runner/网络/GitHub 服务临时故障记入 infra_failure_count，不消耗 root_attempt_count；必须记录日志并在恢复后重验精确 SHA。
- 新 work item 才可重置计数。不得靠改 work_item_id 或拆任务规避熔断。

## 9. Release 闭环
- M8 全域审计通过后进入 RELEASE_CANDIDATE；REVIEWER 仅在 MIT 来源/许可证合规门禁通过后创建 Tag/触发 release.yml，并记录 RELEASE_IN_FLIGHT。
- 不得在异步 Workflow 未完成时写 DONE。后续 REVIEWER 必须核对 Tag SHA、release.yml success、published Release、AAR、iOS 15 XCFramework、C 头文件/SDK 文档及每件产物 SHA-256，全部通过才写 DONE。
- Release Notes 必须区分自动化验证、合成测试、授权线上验证和真机验收；不得夸大。

## 10. 交接回显记号
- 若本轮结束后仍有可执行任务，最终回复最后一行必须单独输出：CORE_NEXT_SESSION_TRIGGER_8246
- 若 status 为 DONE、NEEDS_HUMAN、BLOCKED_ON_LICENSE 或 BLOCKED_ON_RIGHTS 且没有可执行后续工作，不输出该记号。
