# ROTATOR_AUTOMATION_POLICY — 永久自动接力、失败恢复与发布治理

状态：由仓库维护者正式授权，自本文件合入 main 起生效。除非维护者以后明确修改本文件，本政策持续适用于 M0–M8、后续修复和 Release；旧交接记录只保留历史事实，不再构成当前门禁。

本文件是自动接力、失败计数、自动换路、深度重规划、CI 清障、安全局部阻断、角色交接和发布闭环的唯一永久规则来源。AGENTS.md、ROTATOR_PROMPT.md、GPT_HANDOFF_PROMPT.md、ROADMAP.md、PARITY_MATRIX.md、PARITY_ACCEPTANCE.md 及状态分支只引用本文件或记录当前事实，不得复制出冲突阈值。

## 1. 规则优先级与分支职责

1. 当前维护者明确指令优先；其次为本政策、AGENTS.md、ROADMAP.md、已批准 ADR 和 rotator-state 当前状态。
2. main 保存代码、测试、项目规范和本政策。rotator-state 只保存 docs/ROTATOR_STATE.md、独立审计报告、失败证据与交接状态。
3. 所有状态、计数、角色和证据都从 GitHub 实时分支读取。写入前核对远端 HEAD；提交后重新读取分支、文件内容和 commit SHA。禁止强推、绕过保护或改写历史。
4. 每次运行只执行状态文件指定的一个角色。DEVELOPER 实现与测试，不自审；AUDITOR 独立审查精确候选 SHA，不修改生产代码或测试；REVIEWER 独立核验并决定是否推进。

## 2. 普通技术失败永不触发人工停机

以下规则永久废止：连续失败六次进入 NEEDS_HUMAN、普通代码或测试失败要求维护者解锁、普通 CI 失败要求人工授权、策略切换次数达到上限停机、通过新建 work item 或拆分任务重置计数。

普通 Rust 编译、格式、Clippy、测试、构建、依赖、cargo-audit/cargo-deny 告警、架构、接口、兼容性和性能问题，均属于自动恢复范围。失败必须留下证据、分类、修复或换路，并继续执行可安全开展的工作。authorization_to_resume 可以为兼容历史状态保留，但它只是维护者授权记录/历史字段，不得成为普通开发、测试、审计或接力的审批门禁。

NEEDS_HUMAN 仅用于经证据确认且不存在自动恢复路径的外部 GitHub 身份认证或仓库权限故障：凭证失效/撤销、API 明确拒绝必要仓库访问、缺少所需写入或分支权限。必须记录实际 HTTP/API 错误、受影响操作和已经尝试的恢复路径；不得把工具暂时不可用、代码失败或 CI 红灯伪装成权限故障。

## 3. 失败计数、三次自动换路与 RCA

1. 每个根因问题使用稳定的 failure_group_id。子任务继承原 failure_group_id 和历史计数，不得因改名、拆分或新建 work item 清零。
2. root_attempt_count 是累计工程根因失败计数，只增不减；strategy_switch_count 是累计实质策略切换次数，只增不减；infra_failure_count 独立累计 GitHub、Runner、网络或服务基础设施失败，不得混入工程失败。
3. 同一根因连续失败 streak 达到 3 时，必须在继续该根因开发前完成自动换路：收集完整失败日志/测试证据，写明根因、已有尝试及失败原因，提出实质不同的实现/验证路线，strategy_switch_count 加 1，保留 failure_group_id，并在状态与交接记录中说明新旧方案差异。仅改名、重排代码或改写表面语法不是换路。
4. 不同根因分别建账，不得把无关问题合并成一次失败，也不得为了规避三次换路而拆分根因。一次经证据确认的修复成功或根因变化可以结束当前连续 streak，但绝不减少累计计数。
5. 失败计数达到任意普通技术阈值都不允许停机。每次失败都继续定位、修复、换路或拆分任务；始终保留完整历史。

## 4. 五十次累计失败后的自动深度重规划

累计 root_attempt_count 首次达到 50，以及此后每新增 50 次时，自动执行一次深度重规划。使用 last_deep_replan_at_root_attempt_count 记录最近一次重规划时的累计值，以避免每轮重复触发；不得为了重规划清零 root_attempt_count、strategy_switch_count、infra_failure_count 或历史 failure_group_id。

深度重规划必须重新拆分工作项，审视架构与依赖图、任务规模和验收定义，评估当前技术路线及替代方案，更新 ROADMAP、状态和交接记录，然后继续执行安全独立的任务。重规划不是审批停机，也不能降低 KEEP、测试、审计或 Release 质量门槛。

## 5. 精确 SHA CI 自动清障

1. 只有在重新读取 GitHub 实时 main HEAD 后，确认全部必需 Workflow Run 均为 completed、conclusion=success，且每个 Run 的 head_sha 与当前 main HEAD 完全一致，才可记为该 HEAD 的必需 CI 通过。
2. 核实每个必需 job/step 的实际状态；不得用旧提交、父提交、代码相似提交或历史绿色 Run 代替当前 SHA。CI 绿色只解除对应编译/格式/Clippy/构建/测试/依赖检查阻塞，不等于 Milestone 验收、独立审计或 REVIEWER 批准。
3. 若 docs-only 提交被 paths-ignore 过滤，优先使用仓库已启用的 workflow_dispatch，并确认 Run 的 head_sha 等于触发时 main HEAD。执行期间 main 前进时，必须针对新 HEAD 重新触发和核验。
4. 如果执行环境没有 workflow_dispatch 写操作能力，必须如实记录具体工具能力或 GitHub 权限限制；不得伪造 Run、空提交或无意义代码改动。可继续进行不依赖该 CI 结论的安全工作，但不得提前通过需要精确 SHA CI 的验收/审计门槛。
5. 任何需要 CI 的代码、测试、依赖、Workflow 或构建脚本修改，均以最新 main HEAD 为基线，提交后重新核验精确 SHA Run。

## 6. 永久质量底线

- 不得删除、跳过、屏蔽既有测试，不得降低断言，不得用修改测试迁就错误实现。
- 不得删除或弱化 PARITY_ACCEPTANCE 中的任何 KEEP，不得把未实现功能、TODO、空壳、mock 成功或硬编码 PASS 冒充真实实现。
- 不得伪造测试、CI、验收、审计、提交、Tag、Release 或 SHA-256 结果。
- 不得跳过独立 AUDITOR；DEVELOPER 不得自审，AUDITOR 不得修改生产代码/测试，REVIEWER 必须独立核实。
- 不得绕过分支保护、强推、改写历史、篡改失败计数或历史证据。
- MIT-only、clean-room、来源权利、Fixture 脱敏、Go KEEP、Rust 安全、FFI、媒体有界内存、取消回收和发布资产完整性要求持续有效。

## 7. 安全问题只局部阻断

发现密钥/Token 泄露、签名密钥泄露、恶意依赖或真实供应链攻击、未授权数据外传、已确认数据破坏、严重安全漏洞或发布完整性风险时，只阻止直接涉及风险的危险操作。必须提供可复核证据并自动调查、修复和验证。与此同时继续执行与风险无依赖关系的安全工作；安全局部阻断不得被转换成全局技术停机状态。

## 8. 状态字段兼容与恢复

旧 NEEDS_HUMAN、六次熔断、strategy_switch_count 上限和授权等待文字仅作为历史记录保留。当前有效状态必须按本政策解释；不得把旧记录当作现行门禁。authorization_to_resume 可保留为历史兼容字段，但普通任务不检查它。

状态文件应记录 status、role、milestone、work_item_id、failure_group_id、root_attempt_count、strategy_switch_count、infra_failure_count、same_root_failure_streak、last_deep_replan_at_root_attempt_count、code_sha、audit_sha、精确 CI 证据和下一执行角色。字段缺失时按可验证历史补齐；不能确认时明确标 unknown/null，禁止猜测。

## 9. 独立审计、里程碑推进与 Release

每个 Milestone 按 ROADMAP 顺序闭环：DEVELOPER 实现 → 测试 → main 提交 → 精确 SHA CI → KEEP/验收证据 → 独立 AUDITOR → REVIEWER。AUDITOR 仅对明确候选 SHA 审查代码、差异、测试、Fixture、全部 KEEP、CI 和交付要求；只有独立通过才写 audit_sha。审计失败回 DEVELOPER 修复后重新走测试、CI 和独立审计。禁止跳阶段。

M8 通过后仍须经过 RELEASE_CANDIDATE、候选 SHA、完整测试/CI/验收、最终独立审计、RELEASE_IN_FLIGHT、正式 Tag/Release、逐资产 SHA-256 与校验清单核对。每件资产分别核对自己的 SHA-256；所有资产、Tag、Release 和审计代码版本一致后才可 DONE。

## 10. 接力与会话边界

每轮结束前必须把可恢复状态、精确 SHA、已验证证据、失败根因、未完成工作、当前/下一角色写入 rotator-state，并重新核验远端提交。若还有可执行任务，最终回复最后一行单独输出 CORE_NEXT_SESSION_TRIGGER_8246。

本政策约束每次 Rotator 被调用时的行为；它本身不会创建常驻守护进程，也不能保证在本轮会话结束后自动启动另一个模型会话。不得声称已经后台持续运行。接力标记与持久化状态用于由外部调度器/下一次调用恢复，任何尚未实际触发的下一轮都必须如实标记为待启动。
