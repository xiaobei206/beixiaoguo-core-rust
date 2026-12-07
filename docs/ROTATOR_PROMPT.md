# ROTATOR_PROMPT — 单里程碑批量交付手册

完整执行规则以 \`docs/ROTATOR_AUTOMATION_POLICY.md\` 为准。每轮先读取 GitHub 实时 \`main\`、\`rotator-state\` 和唯一状态文件，再按状态中的角色行动。

## 每轮共同步骤
1. 读取 \`main\` / \`rotator-state\` 最新 HEAD、\`docs/ROTATOR_AUTOMATION_POLICY.md\`、\`AGENTS.md\`、\`docs/ROADMAP.md\`、\`PARITY_MATRIX.md\`、\`PARITY_ACCEPTANCE.md\` 和当前 handoff。
2. 核验 PR、活动分支、diff、commit、CI run/job/log 和状态文件中的 SHA；历史描述不能代替实时事实。
3. 验证当前分支布局：main + rotator-state + 最多一个活动 Milestone 分支。不新建切片分支、不新开审计分支、不堆叠并行 PR。
4. 只执行 ROTATOR_STATE 指定的角色；普通技术失败不得 NEEDS_HUMAN。对安全、来源权利或权限问题只局部阻断直接受影响操作。
5. 不要求维护者重复给任务或确认正常工程决策；在授权边界内自行完成所有安全可执行工作。不要声称拥有常驻后台执行能力。

## DEVELOPER — 一个 Milestone 一次完整候选
- 当前 Milestone 的子切片是内部 checklist，不是单独 work item、分支、PR、提交或会话交接。
- 一开始就盘点全部 KEEP、Go 对应实现、现有代码、缺口、错误矩阵、测试、Fixture 和路径边界；先形成完整方案，再按模块实现。
- 合并实现同一阶段的测试与修复，不要逐行、逐文件、逐个小问题推送。准备完成后以 Git blob/tree/单 commit 等原子方式批量提交所有文件。
- 提交前一次性执行 fmt、Clippy、build、test、所有适用 parity-cli verifier、依赖许可证检查；检查完整 diff 和允许路径。若工具链不可用，诚实记录，不伪造本地测试结果。
- 当前 PR 已打开时，每次同步可能触发 CI；因此先完成完整批次，再一次推送。等待该候选精确 SHA 的 CI；失败时收集全部失败日志，聚类根因，一次性修复再提交。
- 候选完整、CI 绿、验收账本证据齐全后，交独立 AUDITOR；DEVELOPER 不自审、不合并。
- 已有 AUDITOR findings 时，先汇总全部 P0/P1/P2，按一批修复，不为每条 finding 创建新分支或小 PR。

## AUDITOR — 一次完整独立审查
- 审查精确 code_sha 及相对已审基线的完整 diff；不得修改生产代码或测试。
- 检查全部 KEEP、Go 对账、Fixture 脱敏、来源许可、错误语义、并发取消、Rust 内存安全、有限资源、媒体/FFI、平台构建和测试质量。
- 每个 Finding 给出 ID、等级、路径/行号、可复现证据、影响和修复标准；P0/P1 不通过，P2 明确是否可作为有 owner 的后续门禁。
- 报告写入 rotator-state；核验报告 commit 后转 REVIEWER。

## REVIEWER — 独立验收与推进
- 独立读取最新 main/state、PR diff、code_sha、AUDITOR 报告、精确 SHA CI 和 PARITY_ACCEPTANCE。
- 不用旧 SHA 或历史绿色 CI 代替当前证据；无 P0/P1、必需 CI 全绿、KEEP 覆盖完整且范围合规才批准合并。
- 合并后核对 main 新 HEAD；更新状态和下一 Milestone 的 allowed crates/paths/work item。清理旧分支前必须 compare，确认没有唯一未合并改动或仍需保留的 PR。
- M8 通过后进入 Release 状态机；来源权利/许可证未通过不得公开发布，不得提前 DONE。

## 当前 M4 专项续作
- 继续使用现有 \`rotator/m4-playback-drm-20261206\` 和 PR #4；禁止新建替代分支、拆 M4A–M4E 为多个远端任务或再开 PR。
- 先核验当前 PR HEAD 和最新 CI。已记录的候选 \`84825ee89e6dabb65301bf02915b6d6546736371\` 对应 Run #252；必须重新读取实时状态，不能假定 Run 已完成。
- 在同一个 M4 work item 内一次完成：PM-PLAYBACK-023 route/JSON/null/omitempty/error 矩阵；PM-PLAYBACK-024/030 每流 KeyMaterial 关联、生命周期与 JSON/Debug 脱敏；PM-IDENTITY-025 TTL/generation/single-flight/取消/invalidate/close/迟到结果并发对账；V103 adapter → resolver → parser → selection → diagnostics 端到端 parity；M3 最终验收账本同步。
- 不得将 M4 已有部分实现描述为 M4 通过。不得跳过 M2 签名接线、Legacy 安全门控、终止性错误行为或任何 KEEP。
- 完成所有剩余差距后，进行一次完整本地预检/静态复核，形成一个完整候选提交并核验精确 SHA CI，再转 AUDITOR。不要为每个 M4 子切片单独提交、跑 CI 或交接。

## 交接回显
会话结束前将事实、精确 SHA、CI、未完成项和下一角色写入 rotator-state，并重新读取核验。若仍有可执行任务，最终回复最后一行单独输出：
\`CORE_NEXT_SESSION_TRIGGER_8246\`
无可执行后续工作时不输出。
