# TECH_REFERENCE — Clean-room 技术参考抽象

状态：UNINITIALIZED。仅 M0 授权读取 Amor5207/lvguo-core 源码并提炼本文件；M1–M8 不得直接读取其源码。

## 参考快照（M0 必填）
- 仓库：https://github.com/Amor5207/lvguo-core
- 精确 main commit SHA：待 M0 采集
- 当时许可证：GPL-3.0（M0 必须重新核实仓库实际 LICENSE 与 Cargo 元数据）
- 提炼日期 UTC：待采集
- Reviewer/Auditor 合规检查：PENDING

## 可记录内容
只记录技术能力、适用场景、协议可观察行为、模块责任、抽象数据流、资源/性能预算、安全约束和本项目独立验收标准。
禁止任何 GPL 源码片段、逐行翻译、同构伪代码、原样测试向量、受版权保护的实现表达或将其作为运行时依赖。

## 抽象主题（M0 按证据填充）
### Tokio 异步运行时与背压
场景、任务生命周期、取消、并发/队列上限、CPU/阻塞任务隔离、本项目验收：待采集。

### MP4 / CENC / AES-CTR / Byte Range
只记录公开规范可验证的数据行为、样本/分片/偏移关系、随机 Seek 要求、必要元数据缓存上限、零落盘与合成向量验收：待采集。

### C-ABI / JNI / HTTP RPC
控制面/数据面边界、UTF-8/所有权/错误/线程规则、ABI 版本、跨端打包验收：待采集。

### 单文件热更新
Manifest、平台目标、长度/SHA-256/ABI/version 校验；Core 元数据职责与宿主原子替换/探活/回滚责任分开：待采集。

## 冻结规则
M0 完成后不得随意改写。M1–M8 如需新知识，REVIEWER 必须启动 TECH_REFERENCE_UPDATE，记录来源和新 SHA，经 AUDITOR 检查后才可合并。
