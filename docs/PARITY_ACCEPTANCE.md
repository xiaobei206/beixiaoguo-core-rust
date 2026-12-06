# PARITY_ACCEPTANCE — 兼容与阶段验收证据账本

这是 AUDITOR/REVIEWER 的机检证据入口。cargo test 全绿不等于业务兼容全绿。

## 强制检查
1. 每项 KEEP API 与真实 Go 源码映射，无遗漏；KEEP 不允许删除或降级。
2. JSON key、大小写、类型、缺省值、null/省略/空字符串语义、数字边界和未知字段处理。
3. 分页、游标、排序、超时、重试、取消、错误码和请求预算。
4. 设备生成/注册/激活/持久化/拒绝/轮换/恢复生命周期。
5. 签名算法族、签名输入规范化、Header/Query/Body 与请求顺序。
6. 播放路线优先级/终止条件/Dynamic-DASH/身份隔离/每 stream KeyMaterial 语义。
7. UPGRADE 能力的独立测试、峰值内存/并发/磁盘行为与取消回收。
8. Fixture 已脱敏/合成；无真实凭证或密钥。

## 证据表（逐阶段追加，不覆盖历史）
| Milestone | 矩阵 ID | 命令/Fixture | code_sha | CI Run URL/结论 | AUDITOR | REVIEWER | 限制/未验证 |
|---|---|---|---|---|---|---|---|
| M0 | 基线/参考/CI | 待执行 | PENDING | PENDING | PENDING | PENDING | 不表示功能已迁移 |
| M1 | core-model | parity-cli verify-m1 | PENDING | PENDING | PENDING | PENDING | 待实现 |
| M2 | protocol device/sign | parity-cli verify-m2 | PENDING | PENDING | PENDING | PENDING | 合成签名向量 |
| M3 | protocol APIs | parity-cli verify-m3 | PENDING | PENDING | PENDING | PENDING | 离线 Fake Server |
| M4 | playback/DRM | parity-cli verify-m4 | PENDING | PENDING | PENDING | PENDING | 真实服务待验 |
| M5 | media/CENC/Range | parity-cli verify-m5 | PENDING | PENDING | PENDING | PENDING | 合成媒体向量 |
| M6 | runtime/RPC | parity-cli verify-m6 | PENDING | PENDING | PENDING | PENDING | 压测方法待定义 |
| M7 | FFI/bindings | mobile-bindings-ci.yml | PENDING | PENDING | PENDING | PENDING | CI 不等于真机 |
| M8 | audit/RC/release | 全部必需 Workflow | PENDING | PENDING | PENDING | PENDING | Release 另行核验 |

任何状态变更须附精确 SHA 和 CI run；不得将 PENDING 改成 PASS 而没有证据。
