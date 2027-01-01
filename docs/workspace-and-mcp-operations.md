# Workspace 工作树操作与受限 MCP 调用

2027-01-01 · 两项独立提案 · 待办。当前实现与 spec 仍为现状依据。下文的方法、字段和能力尚未发布，正式变更先评审契约和兼容样例。两个功能分别协商，互不要求对方启用。

<a id="git"></a>
## 1　Workspace Service 管理单仓工作树

跟踪 [#190](https://github.com/TekesApps/TekesKernel/issues/190)。参考 [Workspace Service](workspace-service-wse.md)、[请求分派](../crates/workspace-service/src/main.rs)、[Git 查询与授权](../crates/workspace-service/src/git.rs)。工作树属于工作区服务。无需改变 Session Endpoint 的核心会话方法。

### 所有权与授权

宿主选择仓库、起点、占用者和保留策略。服务负责一个仓库的 Git 动作、实际身份、冲突、结果核对及记录。宿主汇总多个仓库，服务不承诺跨仓事务。先支持受管本地服务。其他实现只有显式提供同等能力时才启用。

- 沿用已注册 workspaceId、规范化的源仓库根、authority 的 allowed_repository_roots 和 state_root。拟新增受管目录根、工作树操作许可及授权代次，仅通过可信启动配置注入。不得由请求覆盖路径、Git 参数、授权文件或环境。现有 branch.create、branch.switch、commit 或 allowFileWrites 都不隐含本授权。
- 读检查与变更分开。prepare、release 分别要求 `worktree.prepare`、`worktree.release`。每次操作复核当前权限，服务实例和主机身份必须匹配。用户提供的既有目录允许检查，不能因路径在受管根下自动变成可回收对象。
- 现有 helper 对未知字段严格拒绝。新方法走独立的请求解码和显式 mutation 分派，不能让未知 git 前缀落入可执行的通用路径。旧端继续原查询。先通过可信二进制能力描述或服务能力列表确认 `worktree.v1`，不能用一次创建探测支持。
- 先校验已登记仓库和真实 git common-dir，再按公共目录身份对关联元数据操作串行。不得只按工作树路径加锁。复用原 Git 变更锁并统一冲突域。重新校验根、目标父目录及授权代次，拒绝别名越界、符号链接替换和目标已存在。锁只能约束合作进程，真实 Git 状态仍需操作前后核对。

### 拟议请求与回执

继续使用现有 `{method, request}` 包装。所有请求含 workspaceId、仓库相对标识 repositoryPath。服务端解析 repoId。受管目录由授权根和服务生成的 treeId 派生。Git 的绝对目录不作为可跨端点使用的身份。

| 方法 | 额外输入 | 结果和约束 |
|---|---|---|
| gitWorktreeInspect | 可选 treeId、预期起点引用 | 返回 repoId、精确 baseOid、分支占用、treeId、generation、当前 HEAD 和阻塞原因。对释放返回一次检查版本 |
| gitWorktreePrepare | operationId、baseOid、可选 sourceRef、独立新 branch、授权代次 | 仅从已确认提交创建新分支和工作树。验证引用仍解析至 baseOid。不得复用或重置已有分支。返回 treeId、工作区引用、generation 与实际 HEAD |
| gitWorktreeOperation | operationId | 只读返回原请求的状态和可见回执。仅在同一授权域可查询，未知或丢失不能当作未执行 |
| gitWorktreeRelease | 新 operationId、treeId、预期 generation、检查版本、预期 HEAD、宿主释放许可 | 在锁内重新核对后仅移除本服务创建且仍拥有的干净目录。保留分支，禁止强制移除或自动 prune |

例如同一源库的两个 prepare 使用不同 operationId 和分支，自同一 baseOid 创建两个目标。一个分支被其他工作树占用时仅该请求失败，另一个的身份不会改变。新目录需经宿主重新注册为工作区才能用于后续工具执行，不自动扩大源会话权限。

### 操作恢复与回收

1. 在受保护的 state_root 下记录操作域、operationId、规范化请求摘要、目标身份、预先检查、计划分支和意图。先持久化再调用 Git。相同键不同内容返回冲突，同键同内容返回原记录或核对进度，不二次执行。
2. Git 命令使用已有参数构造方式、明确的 cwd、非交互环境和时限。规划阶段不执行项目提供的初始化脚本。创建前说明 checkout 可能触发过滤器或钩子，未获相应目录信任时拒绝。新树不复制暂存差异、未跟踪文件或凭据。
3. 重新枚举 Git 已登记的工作树、分支、HEAD、目录身份与所有权，再提交回执。状态分 prepared、released、blocked、failed、outcome-unknown；在途为 pending。保留底层可披露错误。若仅分支创建或路径存在但登记不符，报告部分结果并保留现场。
4. 崩溃后先从收据与 Git 注册双向核对。只有原操作与受管身份、分支、提交完全吻合才能补回成功。仅凭同名目录、消失的路径或最近的时间不能判成功。超时或结果不明不重跑 Git。
5. 回收必须同时满足授权有效、宿主已释放占用、无运行任务、路径仍归本服务、Git 未锁定、状态无变动、无冲突或进行中的 Git 操作、无未跟踪或忽略文件、无未保全成果。检查子模块和嵌套仓库，无法证明安全时保留。确保预期分支仍指向被保留的提交。外部写入风险无法排除时只提示手工处理。永不使用强制清理。
6. 错误类别至少区分不支持、未授权、操作键冲突、基线变化、已占用、需保留、结果不明和实际 Git 失败。释放被阻塞要附原因和可恢复动作，不返回无条件成功。

**验证。** 临时真实 Git 仓覆盖同一 common-dir 不同路径并发、同键复读、工作树中再选源库、分支变化、符号链接替换、仅创建分支后中断、Git 完成未写回执、忽略文件和外部占用。以现有单次及常驻进程分别验证。检查失败前后原目录、索引、引用及外部文件无损。保留旧查询、分支、提交和缺授权拒绝的回归。

<a id="mcp"></a>
## 2　为受限 MCP 工具绑定调用来源

跟踪 [#191](https://github.com/TekesApps/TekesKernel/issues/191)，恢复调查沿用 [#159](https://github.com/TekesApps/TekesKernel/issues/159)。当前 [MCP 运行契约](../spec/mcp-runtime.md)、[执行快照](../spec/session-execution.md) 与 [审批规则](runtime/tool-permissions.md) 优先。面向任意需要逐次确认的本地工具，不为具体插件增加专用工具名、平台权限或业务判断。

### 先用现有机制验证

1. 在受信任的宿主 stdio 通道上验证独立根会话、服务实例代次、工具子集以及禁止子会话继承的能力。按现有规则检查 Folder trust、目录摘要、执行快照、工具可见性和授权。管理接口、原始服务 bearer 和外部目标选择均留在宿主。不能为了本机服务放宽生产 HTTP 或沙箱规则。
2. 宿主中继必须能从可信连接和已批准的调用记录确认根会话、turn、call、实际工具及有效参数摘要。模型提供的 arguments、文本和自填 metadata 不构成身份。先验证现有一对一通道及审批回调能否承载。如果缺少可证实的关联，提出可选的 supervisor 到宿主私有调用上下文，冻结版本后开放。旧端点不能因此获得新权限。
3. 提案中的关联值为 channelGeneration、rootSession、turn、call、工具、effectiveArgumentsDigest、policyRevision、expiry、operationKey。只在授权通道内部使用。审批基于 hooks 处理后的有效参数，变化时旧许可作废。写动作必须取得对应的一次明确确认，即便普通工具策略较宽松。已有审批可证明同等范围时只确认一次。
4. 受限调用的服务端工具集合还要与用户选择取交集，默认不授权。缺失来源证明、过期、子运行借用、目录变化或撤销都在发送前停止。校验在等待连接锁和审批之后再次进行。只读工具仍受授权范围约束。

### 外部效果与恢复矩阵

沿用 `io.tekes/externalEffect` version 1、同目录只读 reconcileTool 及 `_meta["io.tekes/idempotencyKey"]`。稳定键由运行时生成并落盘。宿主中继必须在当前授权域内提供真实查询和去重。若服务不能保证这两项，变更类工具不进入可执行集合，不能伪装成只读。

| 时刻或查询结果 | 可执行动作 |
|---|---|
| 审批拒绝、取消且证实未派发 | 明确未执行，关闭许可 |
| 已派发，连接断开或取消 | 对原 authority 查询同一个键。取消请求与外部效果分别记录 |
| confirmed | 恢复原结果，避免再次输入。外部系统是否达到用户目标仍需上层检查 |
| not_found | 必须有权威未接纳证明。通用规范允许的再次执行仍受当前授权约束，受限交互的单次许可已作废，需重新确认 |
| unknown、conflicted、查询不可用、代次变化 | 保留未知或冲突，禁止重放。不得用新服务代次代替旧实例回答 |
| 外部完成、worker 尚未写 tool_result | 优先核对 supervisor 收据和动态目录，再按同一键查询，覆盖 #159 的故障窗口 |

保留 JSON-RPC ID 与业务 operationKey 的区别。普通通知或关连接不能证明目标未变化。输出走既有内容限制、敏感信息处理和结果存储。检查无授权信息写入工具输出。读取权限撤回后仍允许宿主在受限范围查询先前动作是否发生，不允许据此再次执行。

**验收。** 静态检查与故障注入分别记录。用真实宿主通道与可计数的测试服务证明重复确认只发生一次外部效果。逐一验证审批后改参、跨子会话借用、取消前后、目录变更、服务重启、结果丢失和恢复。覆盖零 MCP、既有 stdio/HTTP、不同版本客户端、macOS 与 Linux。平台 UI 和实际授权验收由消费者单列。未验证能力继续关闭。
