# MCP 工具与 resources

> 状态：现行。最后核对：2026-12-06。
> 清单依据 `crates/cyclaw-mcp/src/lib.rs` 的 `tools()` 注册；实际能力以客户端 `tools/list` 返回为准。
> 传输方式：本地 stdio JSON-RPC，请求与响应均为换行分隔 JSON（MCP 规范）；读端仍兼容旧式 `Content-Length` 帧。默认以 MCP 启动时的当前目录为项目边界。
> 一致性核对：`powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\check-mcp-tools-doc.ps1`，退出码 0 表示文档清单与 `tools()` 注册完全一致。

## 1. 状态与检索

| 工具 | 用途 |
|---|---|
| `get_project_status` | 项目状态、待处理知识与建议下一步 |
| `get_project_profile` | 读取 `.cyclaw/project-profile.json` |
| `search_project_knowledge` | 检索本地知识索引，返回来源路径 |
| `list_pending_knowledge` | 列出待处理候选知识 |
| `list_document_patches` | 列出待应用文档草稿 |
| `get_policy` | 读取权限策略（不含 API Key） |
| `get_model_providers` / `get_model_usage` | Provider 配置与当日用量 |
| `doctor` | 诊断 Git、配置、模型、权限、知识目录与文档写入状态 |

## 2. 变化分析与候选审查

| 工具 | 用途 |
|---|---|
| `analyze_changes` | 执行一次增量知识分析 |
| `get_candidate_detail` | 查看候选、证据与已有草稿 |
| `review_candidate` | 接受或忽略候选，可生成草稿 |
| `record_execution_event` | 记录命令 / 构建 / 测试 / Patch 结果，可关联 trace 与 session |

## 3. 文档 Patch（写入受 `allow_docs_apply` 约束）

| 工具 | 用途 |
|---|---|
| `preview_document_patch` | 生成或读取草稿，不修改目标文档；支持五种操作 |
| `apply_document_patch` | 应用草稿 |
| `revert_document_patch` | 撤销已应用草稿 |

## 4. Fact Ledger 治理

| 工具 | 用途 |
|---|---|
| `list_project_facts` | 读取结构化事实 |
| `preview_fact_patch` / `apply_fact_patch` / `revert_fact_patch` | Fact Patch 生命周期 |
| `create_fact` / `update_fact` / `merge_facts` / `supersede_fact` / `delete_fact` | 五种事实操作草稿 |
| `list_fact_patches` | 分页查看 Fact Patch |
| `verify_fact_evidence` / `list_evidence_verifications` | 证据验证与独立账本 |
| `list_fact_transactions` | 只读诊断待恢复事务 |

## 5. 任务记忆与上下文

| 工具 | 用途 |
|---|---|
| `begin_task` / `get_active_task` / `close_task` | 任务生命周期（按 session 隔离） |
| `get_task_context` | 按查询与 Token 预算编译最小上下文包 |
| `record_decision` / `record_failed_approach` / `checkpoint_task` / `set_task_phase` | 任务过程记录 |
| `reconcile_project_knowledge` / `get_latest_reconciliation` | 知识对账与报告 |
| `list_tasks` | 读取最近任务记录（limit 1–100） |

## 6. 可观测性与可靠性

| 工具 | 用途 |
|---|---|
| `list_events` | 审计事件 |
| `list_traces` / `get_trace` | 链路索引与完整调用链 |
| `list_model_calls` | 模型推理明细 |
| `list_retries` / `run_retries` / `abandon_retry` | 重试队列管理 |
| `list_agent_runs` / `run_agent` | Agent 运行记录与一次运行 |
| `get_observer_health` | Observer 最近成功时间、错误与状态健康 |

## 7. 运行时策略

`set_runtime_strategy` 仅接受：

```text
observe  # 只报告候选，不写文档
review   # 生成草稿，由用户确认后写入
smart    # 模型辅助审阅，文档仍需确认
```

**不存在 `auto` 策略**；该工具描述明确写「不会自动写入项目文档」。

## 8. Resources

允许的只读资源路径包括：

- `.cyclaw/project.md`
- `.cyclaw/knowledge-inbox.jsonl`
- `.cyclaw/doc-patches/*.json`
- `.cyclaw/memory/`
- `.cyclaw/tasks/`
- `.cyclaw/reconciliation/`
- `docs/**/*.md`

路径越界会被拒绝；resources 不提供任何写入能力。
