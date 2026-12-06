# Architecture — beixiaoguo-core-rust

## 1. 原则
轻量模块化单体；直接调用优先；无循环依赖；公共模型不携带 UI/平台对象或隐式 I/O。crate 只在职责真正独立时拆分，不为预设目录而提前实现空壳。

## 2. Workspace 拓扑与阶段

| 组件 | 路径 | 职责 | 解锁 |
|---|---|---|---|
| core-model | crates/core-model | DTO、配置、错误码、序列化契约 | M1 |
| parity-cli | crates/parity-cli | 读取真实 Golden/Synthetic Fixture、按阶段执行对账 | M1 起 |
| core-protocol | crates/core-protocol | HTTP Transport、设备生命周期/注册恢复、签名、目录/搜索/详情等业务接口 | M2–M3 |
| core-playback | crates/core-playback | 播放路线、Dynamic/DASH、播放身份、DRM/KeyMaterial、诊断 | M4 |
| core-media | crates/core-media | MP4 Box、CENC/AES-CTR、Byte Range/Seek 流式解密 | M5 |
| core-runtime | crates/core-runtime | Facade、生命周期、有界并发、缓存、预加载调度 | M6 |
| rpc-http | crates/rpc-http | 本地 HTTP RPC 与媒体 Range 服务接口 | M6 |
| core-ffi | crates/core-ffi | C-ABI、JNI 导出、ABI 与更新元数据接口 | M7 |
| bindings | bindings/ios, bindings/android | XCFramework/AAR 打包与 Swift/Kotlin 轻量 SDK | M7 |

M8 允许全仓范围内的审计修复与 Release 配置修改，但不能改变 KEEP、已冻结 ABI 或业务语义；改变必须由维护者授权。

## 3. 依赖方向
core-model 不依赖其他业务 crate。core-protocol 依赖 core-model。core-playback 依赖 core-model 与 protocol 的窄接口。core-media 依赖 core-model，不依赖 UI。core-runtime 组合 protocol/playback/media。rpc-http 与 core-ffi 依赖 runtime 的稳定 Facade。parity-cli 仅依赖当阶段已解锁组件。禁止循环依赖；接口只在隔离外部 I/O、可测替身或 ABI 边界时引入。

## 4. 运行与播放边界
Core 返回协议结果、候选播放资源、编码/清晰度、URL/有效期、受保护状态及安全的密钥交付材料。Core 不创建播放器、不解码视频帧、不实现 UI/倍速控制。播放路线由显式状态机/策略表驱动，具有总 deadline、请求预算、可取消和可观测的诊断，不并行轰炸所有路线。

## 5. DRM 不变量
区分内容受保护、存在受保护 stream、当前选中 stream 受保护。每个受保护 stream 必须绑定正确 KeyMaterial 上下文；不得跨 stream 随意合并不同密钥材料。密钥不进入普通 UI DTO、日志、fixture、常规缓存或持久化。无法证明一致性时返回独立候选或安全失败，不伪装成功。

## 6. 有界媒体流
MP4 元数据解析、CENC 分块解密、HTTP Range 与随机 Seek 必须正确处理块偏移/块内偏移/加密样本边界。只保留有硬上限的必要元数据与滑动窗口缓冲；不得整集读取到单个 Vec，不得将明文/密文媒体写入临时文件。对客户端断连、取消和上游错误及时释放连接与缓冲。具体格式/算法契约以 M0 技术参考抽象和公开规范、合成向量为准。

## 7. 运行时资源
缓存有容量与淘汰策略；请求、重试、连接、响应体、队列、spawn_blocking、预加载和并发都有限。异步 I/O 与 CPU 密集任务分开调度，阻塞池有上限并支持取消/停止。禁止默认后台高频轮询、启动预热和无界任务。

## 8. FFI / RPC
控制面采用 UTF-8 JSON 与稳定错误码。所有返回堆字符串只由 bxg_free_string 释放。数据面使用受控句柄/回调或本地 HTTP Range，不跨 ABI 拷贝整片媒体。C ABI/JNI 不允许 panic 穿越边界；ABI 主版本与业务版本分离。实际动态库更新切换及崩溃回退由宿主执行，Core 只校验并提供待更新状态。

## 9. Rust lint 与 panic
Workspace unsafe_code = deny；仅 core-ffi 必要位置可通过局部 #[expect(unsafe_code, reason = "...")] 例外，且必须有安全不变量注释及测试。Release 显式 panic = unwind，FFI 入口 catch_unwind 并处理 poisoned 状态。不可恢复的内存破坏或进程中止不能被 catch_unwind 修复。

## 10. 防止过度设计
无证据不引入微服务、DB server、消息总线、泛化插件系统、复杂 DI、全域事件框架、整片媒体缓存、所有播放路线并行尝试或客户端 UI。
