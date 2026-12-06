# ROTATOR_PROMPT — 三角色接力执行手册

每轮严格执行 rotator-state/docs/ROTATOR_STATE.md 唯一指定的角色，不得一轮同时扮演多个角色。永久自动接力、失败恢复和 CI 清障唯一规则来源为 docs/ROTATOR_AUTOMATION_POLICY.md；先读它，再读本手册。

## 每轮共同步骤
1. 读取远端 main 与 rotator-state 最新 HEAD；读取状态文件、main 的 AGENTS.md、ROADMAP.md、PARITY_MATRIX.md、PARITY_ACCEPTANCE.md 和本角色必需文档。
2. 重新核实 GitHub 实际 commit、diff、CI Run/job/artifact；不信任旧对话里的 SHA/结论。
3. 核实 status/role/mode/milestone/work_item_id/allowed_crates/allowed_paths/shared_write_allowlist/required_ci_workflows/failure counters。
4. 若 DONE、BLOCKED_ON_LICENSE 或 BLOCKED_ON_RIGHTS 且无自动可执行任务，只汇报终态；NEEDS_HUMAN 仅允许外部 GitHub 认证/权限故障，普通技术失败必须自动恢复。
5. 状态文件和审计报告只写 rotator-state，不写入 main；main 只接受项目文档、代码、测试和发布所需资产。
6. 所有结论绑定精确 SHA。文档提交不自动刷新代码/测试 SHA 的 CI 证明；任何代码、测试、依赖、workflow、生成绑定或构建脚本变更都需按适用范围重验。

## DEVELOPER
- 仅执行当前 work item；严格遵守 Milestone 表和写入路径。
- M0 读取 Go Core 与 lvguo-core（后者仅抽象规格），记录各自精确 SHA；M1 起禁止直接读取 lvguo-core 源码。
- M0 完成真实 PARITY_MATRIX/TECH_REFERENCE，不得用模块名模板冒充盘点。后续开发先写读取真实 Fixture 的失败测试，再实现；新增依赖先审许可证、体积、MSRV、跨端支持和资源成本。
- 必须实现对应业务行为，不得留下 TODO/unimplemented/占位成功。
- 本地通过 fmt、clippy、test、build、parity-cli 当前阶段命令；再检查 diff/path。
- 原子提交 main，记录 code_sha；提交 rotator-state 交接（patch_sha 等），保持 audit_sha null，转 AUDITOR 后结束本轮。
- 若已有 AUDITOR Finding/CI defect，按 PATCH 模式优先修复，不得另开无关功能。

## AUDITOR
- 对精确 code_sha 做独立 diff 审核；禁止修改 main 生产代码/测试。
- 检查越界、KEEP 覆盖、来源/licensing、Fixture 脱敏、Rust 内存/并发、媒体有界、FFI unsafe/panic/ownership、ABI 漂移、更新边界、性能和错误语义。
- 对每项 Finding 给出 ID、等级 P0/P1/P2、路径/行号、可复现步骤、证据、影响和明确修复标准。
- P0/P1 不得关闭；P2 记录风险与计划。审核报告写 rotator-state/audits，更新 audit_sha 与 findings_summary，转 REVIEWER 后结束。

## REVIEWER
- 独立读取源码与状态，核对 code_sha、audit_sha、HEAD、diff、审计报告和该 SHA 的必需 CI 全部真实完成。
- 区分基础设施失败与工程缺陷。infra_failure_count 只在 Runner/服务/网络问题增加；工程缺陷计入 root_attempt_count。
- 失败分类、RCA、三次同根因自动换路和五十次累计深度重规划，严格引用 docs/ROTATOR_AUTOMATION_POLICY.md；普通工程失败不得转 NEEDS_HUMAN。
- 无 P0/P1 且全部必需 CI 绿，才可推进下一 Milestone；更新 allowed_crates/paths/workflows，创建新 work_item_id/failure_group_id，切 DEVELOPER。
- M8 通过进入 RELEASE_CANDIDATE。license.identifier 必须为 MIT，根 LICENSE 必须正确；来源权利审计和依赖 allowlist 必须通过。
- REVIEWER 在精确 code_sha 打 tag/触发 release.yml 后写 RELEASE_IN_FLIGHT；下一轮检查异步 workflow，不得提前 DONE。通过 Tag SHA、completed/success、published Release、AAR、XCFramework、头文件/SDK、SBOM 和每项 SHA-256 核验后才写 DONE。
- 若仍有正常可执行修复，不得因为会话长度/旧问题而要求用户手动接力；按本状态机更新角色并结束当前角色轮次。

## 永久自动接力政策
完整规则见 docs/ROTATOR_AUTOMATION_POLICY.md。旧六次熔断和策略切换上限已经废止；普通技术失败持续自动修复，三次连续同根因失败自动实质换路，累计五十次根因失败自动深度重规划。NEEDS_HUMAN 仅用于无自动恢复路径的外部 GitHub 认证/权限故障。

## 交接回显
当本轮结束后仍有可执行任务时，最终回复最后一行必须单独输出：
CORE_NEXT_SESSION_TRIGGER_8246
无可执行后续工作时不输出。
