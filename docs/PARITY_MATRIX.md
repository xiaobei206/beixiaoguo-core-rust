# PARITY_MATRIX — Go Core 业务兼容与 Rust 升级矩阵

状态：UNINITIALIZED（M0 由 DEVELOPER 以实时 Go Core 源码/测试填充，AUDITOR 复核，REVIEWER 冻结）。

## 基线溯源（M0 必填）
- 仓库：https://github.com/xiaobei206/beixiaoguo-core
- main 精确 commit SHA：待采集
- 代码/测试 SHA 与仅文档提交 SHA 分开记录
- 采集时间 UTC：待采集
- 参考 OpenHongguo SDK/协议版本：以当前源码文档与实际依赖核实，不凭历史对话猜测

## 分类
- KEEP：Go Core 已存在的公开行为/API/字段语义/安全不变量必须保持；Agent 不得删除、跳过、降级或改标。
- UPGRADE：Go Core 尚无的 Rust 新增能力，必须标明新增性质并有独立测试。
- DROP：仅 M0 由 REVIEWER 根据实际证据与维护者授权批准，或之后由维护者明确批准。禁止 Agent 自行决定。

## M0 填写规则
必须从源码与测试生成逐项清单，不可只写模块大类。覆盖所有导出 Client 方法、Options、公共 DTO、错误码、设备生命周期、签名输入输出、Transport 约束、目录 API、分页、播放路线、DRM/KeyMaterial、诊断、Mobile façade/API selector 和所有可观察 null/empty/default 语义。记录源文件/API、目标 crate/milestone、KEEP/UPGRADE/DROP、兼容契约、Fixture、验证命令与限制。

| ID | 域 | Go 源码/导出 API | 目标组件 | 阶段 | 标签 | 契约/边界 | Fixture | 状态 |
|---|---|---|---|---|---|---|---|---|
| PM-TEMPLATE-001 | M0 占位示例，必须替换 | 待采集 | core-model | M1 | KEEP | 仅示例，不代表真实盘点 | 待采集 | UNINITIALIZED |

严禁把该模板行当作完整覆盖证明。Fixtures 只允许脱敏或合成数据；不得导出任何真实 Cookie、Token、设备标识/凭证、私有签名密钥或 DRM KeyMaterial。
