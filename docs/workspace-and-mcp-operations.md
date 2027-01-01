# 独立文件型 Harness 的外部访问、工作树和受限 MCP

2027-01-01 · 修订提案 · [#192](https://github.com/TekesApps/TekesKernel/issues/192)、[#190](https://github.com/TekesApps/TekesKernel/issues/190)、[#191](https://github.com/TekesApps/TekesKernel/issues/191) · 待办。本文定义目标和验收，不宣称新接口已可用。正式改动先更新 spec 与兼容样例。

**原生 Hooks 验收后复评。** [#193](https://github.com/TekesApps/TekesKernel/issues/193) 已在本地候选完成直连和 Native 透传对照。[五项 P0 的职责分解](https://github.com/TekesApps/TekesAgentKit/blob/docs/p0-agent-workflows/docs/p0-component-boundaries.md)区分可选外部工具与原生执行职责。以[CLI 和外部消费者独立运行](native-hooks.md#boundary)为准。Kernel 的 Agent 任务执行不要求 Workspace。

- **#190 仅作外部服务候选，移出 Kernel 核心验收。** 现有 Git 与文件接口继续可用。受管单仓服务需要独立检查、准备、按键查询、切换有效写者和保守回收。服务核验实际仓库与授权代次，多仓计划留给调用者。guard 通过无法防止旧写者继续通过终端或其他工具写入。缺少实际写路径约束时只承诺协作占用。
- **#191** 工具前后控制与原生操作可查询，仍须核对最终参数、许可和服务效果。受限操作若依赖持续强制条件，应由执行路径保障。已绑定等待失联时拒绝，不足以证明未来未绑定的请求也会拒绝。不得根据扣留结果宣称外部动作已经撤销。

<a id="files"></a>
## 0　独立运行和完整外部访问

Kernel 是可以独立使用的文件型 Harness。命令行、备份工具、审计程序或另一个客户端，只要获得对应数据根和权限，就应能了解 Kernel 保存的全部业务事实，找到关联文件，核对版本，并通过受支持的方式操作。无须安装某个 App、启动图形界面或引入多引擎 SDK。Kernel 不导入 AgentKit、UI 或某个产品的会话格式，也不负责管理其他 Harness。

### 文件是数据依据

每类持久事实必须说明逻辑身份、文件布局、格式和版本、写入者、读取边界、派生方式、可修改入口、归档和备份规则。今后新增持久能力时同时扩展公开清单、样本和恢复用例。先复用 [存储说明](data/storage.md)、[事件契约](data/events.md)、[store](../crates/store/src/lib.rs) 和 [Session Endpoint](../spec/session-endpoint.md)。下表给出首批覆盖范围，尚需按实际版本逐项验证。根目录由调用方显式选择。

| 事实 | 文件与读取要点 | 操作归属 |
|---|---|---|
| 清单、主线、子线、轮次、模型与工具轨迹 | 活动 threads、归档 archive 中的 main.jsonl 和子线 JSONL。按 genesis、spawn、child_result、settle 等事件解释，保留未知事件与原始位置 | Kernel 单写者和既有创建、提交、停止、恢复、归档等命令 |
| 附件、模型输入和大输出 | 同一线程下 assets 的内容寻址对象，从事件引用展开并校验完整性，缺件单列 | 原有资产存储和受控导出 |
| 队列、审批、控制和重试 | 按对应日志及 control、endpoint-management 中有协议意义的记录核对接纳和执行结果。派生索引可重建，独有回执必须保留 | 对应权威写入接口，不能靠编辑投影改变实际执行 |
| Goal 和任务关联 | [session-controls](../crates/session-controls/src/lib.rs) 的 goals/sessions 与 goals/log.jsonl 按既有规则折叠。引用线程外记录时显式说明 | 原生 Goal 和委派由 Kernel 维护。外部工作流可关联原键，无权回写虚构的引擎事实 |
| 会话执行范围、配置、资源、作业、操作记录 | 按当前有效的配置及服务根列举原生定义、执行时快照、工具和服务操作记录。区分全局和项目来源。外部凭据仅按原授权系统解析 | 各自服务的配置和生命周期接口。外部 Git、MCP 服务和其他引擎的事实仍属于原来源 |
| 投影和临时状态 | endpoint.jsonl、搜索索引、可重建缓存、当前进程或流式预览分别标明。端点序号与原日志序号不可混用 | 源日志可重放，连接和未持久化的实时状态由在线接口说明。离线时不猜测进程是否仍在执行 |

### 三种使用方式

1. **离线直读。** 外部工具既可按公开格式自行读取，也可复用 Kernel 仓内的 schema/store 读取组件。建议提供列举、读取指定线与序号范围、解析资产、发现外部关联、验证完整性及导出清单等入口。读取和校验无副作用，不能创建辅助文件、重写投影、修复日志或启动 worker。对只读挂载也应可用。
2. **在线观察和控制。** 已运行的 supervisor 通过公开接口接受外部客户端。观察走带游标的公开投影，发起执行、修改目标、回应审批、停止、创建分叉等通过有权限和回执的命令完成。逐项列出尚无接口的操作，明确补在 Kernel。远程客户端走授权接口，不假设远端磁盘可挂载。可编辑的声明式配置文件要说明何时生效，对已冻结的会话不追溯改写。
3. **离线维护。** 备份、导入、迁移、重建、损坏修复分别定义一致性和排他条件。先只读诊断，明确要求维护后由 Kernel 的工具或公共库在规定锁和版本检查下完成。保持「一条执行线一个写入者」。复制目录用于查阅与备份，重新并行执行须分配新身份或完成静止迁移。写普通文件的权限不能证明一个执行中的命令已经完成。

### 一致性和对等验证

- 引用使用数据根身份、thread、line、seq 或 turn，加格式版本。固定读取范围，报告每条线最后验证到的序号及完整性。分别标记进行中尾部、损坏、缺资产、不兼容版本、重写中和不允许访问。遇到未知必要语义，保留已验证前缀，不能宣称完整。多线各自的最新序号不天然构成一致快照，必要时通过运行时导出或静止快照获取。
- [tail](../crates/store/src/tail.rs) 提供 scan_valid_prefix。现有 [validated_line_projection](../crates/store/src/folder.rs) 会进入 read_ledger_repaired 路径，不能直接作为无副作用的离线读取入口。附带空白目录和文件摘要对照，验证读取前后字节、目录项完全相同。
- 核对同一份数据在独立解析器、Kernel 读取库和在线投影里的语义对应。对比的是来源与结果，不能要求投影逐行原样等同原始日志。线程目录的独立回放与整个数据根备份分开验证，Goal 等跨目录依赖不得漏报。授权查看原始内容不自动允许转发到模型或外部服务。
- 验收样本至少包含一个有子线、目标、附件、一次批准和一次失败的真实可重放线程。停止所有桌面客户端后，独立程序从只读根还原事件和关联。重新联机能从同一线程接续，失联时不重发未核对的命令。新功能如果只能由一个桌面产品解释，文件契约仍未完成。

<a id="hooks"></a>
### 原生 Hooks 和外部消费者

Kernel 保持原生协议与文件格式的所有权。外部可参考 [AgentKit 的统一语义](https://github.com/TekesApps/TekesAgentKit/blob/docs/p0-agent-workflows/docs/unified-hooks.md) 做适配。Kernel 不依赖该库，不要求 CLI 或第三方程序注册外部调度器。下列前两项为现有源码核对，清单和跨端验收仍是提案。

- [format 1](../crates/tools/src/hook.rs) 由 [worker](../crates/worker/src/tool_calls.rs) 按获授权的指令快照装入。[工具管线](../crates/tools/src/pipeline.rs) 在执行前支持允许、拒绝、改写、询问。保留原 tool_call 和存在时的 effective_execution。执行后可注释或扣留结果。故障策略可放行或拒绝，不能只以「启用了 hook」证明强限制。
- [format 2](../crates/tools/src/lifecycle_hook.rs) 的 [worker 实现](../crates/worker/src/lifecycle_hooks.rs) 区分 turn.before、context.prepare、tool.completed、context.before_compact、turn.settled。只有 context.prepare 返回上下文增补。外部处理者以 event_id 去重，已有成功收据与效果完成但未记账的崩溃窗口分开处理。
- #192 需列明 hooks 来源与版本、冻结快照引用、生命周期基线与收据、原调用及实际执行记录的关联和敏感字段边界。离线读取既不触发回调，也不写基线或补齐收据。在线监听与文件读取同源时只核对事实。正在等待的审批必须向在线执行者确认。
- #190 通过类型化服务操作返回真实仓库及 generation。收到工作区变化只能触发 inspect，不能隐式创建或回收。#191 的审批绑定所有变换后的参数和操作键。强制限制不能依赖可失败放行的回调。post 扣留结果后仍须查外部效果。

**独立验收。** 使用不带 AgentKit 的命令行查看同一调用的原始参数、实际参数、授权引用、结果和生命周期收据。只读前后目录内容不变，普通聊天和既有钩子仍工作。再由外部消费者核对同一批事实，模拟重投不产生第二次外部操作。

### 下文的调用方含义

「宿主」指使用 Kernel 公开服务的任意调用程序或组件，可以是独立 CLI、MCP 中继或工作区协调组件。Kernel 自己持有原生执行事实和服务端权限。调用方不需要另外实现 Session、运行日志、Git 结果库或审批状态机。工作树服务独立于会话使用，受限 MCP 也可单独协商。

<a id="git"></a>
## 1　Workspace Service 管理单仓工作树

**范围限定。** 以下是选择自动管理 Git 工作树时的独立服务提案。普通会话在 execution 中显式传入已有目录。此提案不要求 Kernel 的会话、worker、supervisor 或 Native Hooks 认识 Git 工作树生命周期，不增加运行时必选依赖。服务操作和结果由服务公开，见[最小原生边界](native-hooks.md#minimal)。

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
| gitWorktreeSetWriter（单独协商） | operationId、treeId、预期 generation、预期写者、目标写者或解除、授权引用 | 服务在锁内核对旧占用与停写依据，冲突则保持原状。成功返回新代次和有效写者，旧代次失效。解除占用保留目录 |
| gitWorktreeRelease | 新 operationId、treeId、预期 generation、检查版本、预期 HEAD、宿主释放许可 | 在锁内重新核对后仅移除本服务创建且仍拥有的干净目录。保留分支，禁止强制移除或自动 prune |

写者变更另需明确授权。inspect 同时返回当前受管占用或未知。只支持准备和释放的旧服务不接收写者变更。一次交接若只完成部分仓库，调用者必须重查全组，不能恢复旧引用。受管占用只约束核验该代次的路径。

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
