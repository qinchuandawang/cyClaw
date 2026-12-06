# CLI 速查

> 状态：现行。最后核对：2026-12-06。
> 完整参数以 `cyclaw --help` 与子命令 `--help` 为准。所有命令均可用 `--path <项目路径>` 指定目标项目。

## 项目生命周期

| 命令 | 用途 |
|---|---|
| `cyclaw init` | 初始化项目的 `.cyclaw/` |
| `cyclaw scan` | 扫描技术栈、依赖、文档与配置，生成项目画像 |
| `cyclaw status` | 查看项目状态、候选知识与建议 |
| `cyclaw diff` | 从 Git diff 识别 API / Schema / 依赖 / 配置 / 环境变量等变化 |
| `cyclaw exec --kind <kind> -- <command>` | 统一命令包装器，记录退出码、耗时、Git commit、session 与 trace |

## 观察与知识收件箱

| 命令 | 用途 |
|---|---|
| `cyclaw observer run` / `run --once` | 启动常驻 Observer 或运行一次 |
| `cyclaw observer status` / `install` / `uninstall` | 状态与 Windows 登录自启管理 |
| `cyclaw watch --once` | 兼容入口：检查一次文件变化 |
| `cyclaw inbox generate` / `list` / `accept` / `ignore` | 候选知识生成与处理 |

## 文档与事实治理

| 命令 | 用途 |
|---|---|
| `cyclaw draft generate` / `list` / `apply` / `revert` | 文档草稿生命周期，支持 `create/update/merge/supersede/delete` |
| `cyclaw fact preview` / `list` / `apply` / `revert` / `verify` / `transactions` | Fact Ledger 治理、证据验证与事务诊断 |

## 检索

| 命令 | 用途 |
|---|---|
| `cyclaw index` | 建立 SQLite FTS5 索引 |
| `cyclaw search <query>` | 本地检索，返回来源路径与片段 |

## 任务、可观测性与可靠性

| 命令 | 用途 |
|---|---|
| `cyclaw task begin/decision/failure/checkpoint/context/reconcile/close` | 任务记忆与上下文编译 |
| `cyclaw agent run --once` / `agent runs list` / `clean` | Agent 运行记录 |
| `cyclaw trace list` / `show <trace-id>` | 链路追踪 |
| `cyclaw model calls list` | 大模型推理明细 |
| `cyclaw retry list` / `run` / `abandon` | 失败重试队列 |
| `cyclaw events list` | 审计事件 |

## 配置与集成

| 命令 | 用途 |
|---|---|
| `cyclaw mcp` | 启动本地 stdio MCP Server |
| `cyclaw model add` / `list` / `use` / `test` | 模型 Provider 配置 |
| `cyclaw policy show` / `check` / `set` | 权限策略查看与调整 |
| `cyclaw hooks run` / `install-git` / `status` | 会话与 Git Hook |

`cyclaw policy show` 展示的 `default_level`、`write_scopes`、`denied_paths` 与 YAML 配置实时一致。`allow_network` 与 `allow_model_call` 必须**同时开启**才允许模型调用（模型调用是本项目唯一的联网行为）；`read_scope` 为预留字段，当前不参与权限判定。写入范围设为 `["."]` 表示允许项目内全部写入，仍受 `denied_paths` 约束。

## 写入边界

- 只写 `docs/` 与 `.cyclaw/`；不改业务源码。
- `allow_docs_apply` 默认 `false`，文档写入必须显式执行 `draft apply`。
- 没有 `policy enable-auto-docs` 子命令；不存在自动写入文档的策略。
