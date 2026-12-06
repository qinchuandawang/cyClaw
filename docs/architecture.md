# cyClaw 架构概览

> 状态：现行。最后核对：2026-12-06。定位口径见 [定位 v1.0](positioning.md)。

## 设计目标

cyClaw 是面向 Coding Agent 的本地项目记忆与知识治理层：任务开始前编译有来源、受预算的上下文，任务结束后把项目变化沉淀为可审计、可撤销的知识 Patch，防止项目文档随 AI 编码不断熵增。核心运行在本地，不注入整个仓库。

## 分层

```text
CLI / MCP / VS Code / IDEA / Skills
              |
        cyclaw-core
  ┌───────────┼────────────┐
扫描与变更   事实与任务    文档与检索
radar        memory       docs/retrieval
  └───────────┼────────────┘
       policy / events / model
              |
       <project>/.cyclaw/
```

## 核心模块

| 模块 | 职责 |
| --- | --- |
| `cyclaw-cli` | 命令行入口、任务命令、Fact 五种治理快捷命令、结构化证据参数、证据验证分页与账本诊断、事务诊断、Fact Patch 过滤分页、Watch 和本地 MCP 服务启动。 |
| `cyclaw-core` | 项目生命周期、上下文编译、Fact Patch 与文档 Patch 治理编排，并统一暴露事务恢复诊断、最近恢复报告和证据验证分页。 |
| `cyclaw-memory` | Task Record、Fact Ledger、跨文件事务恢复与诊断、最近恢复报告、结构化证据验证账本、归档 sidecar 索引及损坏恢复、跨任务召回和知识对账。 |
| `cyclaw-mcp` | 面向 Coding Agent 的本地 stdio JSON-RPC 接口，所有事实写入复用 Core；`doctor` 区分必需健康检查与可选能力降级，并暴露事务和最近恢复诊断。 |
| `cyclaw-policy` | 文档写入、模型联网、自动化、路径和 Shell 权限，以及跨进程项目锁。 |
| `cyclaw-events` | 追加式审计事件，包括 Fact Patch 创建、应用、撤销、恢复完成和恢复阻塞；执行事件记录命令、测试、构建和 Patch 的结果及 session/trace 关联；TraceSpan 与 ModelCallRecord 提供本地链路追踪和大模型推理明细。 |
| `cyclaw-scanner` | 项目扫描、技术栈与依赖识别。 |
| `cyclaw-change-radar` | 文件事件、Git 快照和变更分类。 |
| `cyclaw-agent` | 常驻 Observer 运行时：事件采集、候选生成、事实验证与周期对账；`auto_applied_patches` 是遗留计数，恒为 0，不构成自动写入能力。 |
| `cyclaw-docs` | Markdown 章节解析和五种文档治理操作。 |
| `cyclaw-retrieval` | SQLite FTS5 索引、字面量安全查询和项目知识检索。 |
| `cyclaw-model` | OpenAI-compatible Provider 配置、限流、重试和缓存，支持主 Provider 失败时自动降级到备用 Provider。 |

Fact 与 Fact Patch ID 在存储层执行长度、字符集和前缀校验，Patch 与事务文件还会校验文件名和内部 ID 一致，防止外部接口输入形成路径穿越。Fact Patch 在应用和撤销前先写入 `.cyclaw/memory/fact-transactions/` 事务日志，并进入 `applying` 或 `reverting` 中间状态。恢复过程逐条隔离事务：账本匹配操作前快照时幂等重放，匹配操作后快照时补齐 Patch 状态；两者都不匹配或日志损坏时保留原日志并报告阻塞，不影响 MCP 启动和只读诊断。恢复结果原子写入 `.cyclaw/memory/latest-fact-recovery.json`，完成与阻塞分别产生审计事件；相同阻塞结果不会重复发事件。写操作会在存在阻塞事务时拒绝继续，避免覆盖并发修改。Windows 下已存在锁文件可能表现为 `PermissionDenied`，项目锁仅在路径确实存在时将其视为正常竞争。

证据验证结果追加到 `.cyclaw/memory/evidence-verifications.jsonl`，不会修改 Fact 本体。主账本达到 4 MiB 时滚动到 `.cyclaw/memory/evidence-verifications/`，默认保留最近 12 个归档。新归档同时生成 `.index.json` sidecar，记录 Fact ID、验证时间和 JSONL 字节范围；查询先用索引完成过滤、排序和总数计算，只读取当前页对应的记录。旧归档、损坏索引或元数据不匹配的索引自动回退严格全量解析，归档裁剪时同步删除 sidecar。主账本因进程中断留下的无换行不完整尾行会在读取时跳过，并在下次持锁追加前截断；归档损坏或完整坏行严格报错。`FactEvidence.hash_scope` 支持 `file`、`line_range` 和 `symbol`；CLI 可直接提供符号、行范围、哈希范围和证据类型。文件级 SHA-256 采用流式读取，单个证据文件默认限制为 16 MiB。

知识对账区分有效期、证据消失和证据漂移：`valid_until` 到期具有最高优先级并产生 `stale/delete` 建议；未到期事实只有在全部可验证证据缺失时才建议删除；`hash_mismatch` 和 `invalid_location` 产生 `evidence_drift/update` 建议；`outside_project`、`unsupported` 和 `too_large` 不触发破坏性建议。VS Code 同步展示漂移计数。FTS5 查询会先转换为安全字面量词项，解析类错误降级到转义 LIKE，其他数据库错误继续向调用方返回。

## 集成层

| 层 | 位置 | 职责 |
|---|---|---|
| CLI | `crates/cyclaw-cli` | 调试与自动化入口，不是最终用户形态 |
| MCP Server | `crates/cyclaw-mcp` | stdio JSON-RPC，工具与 resources 见 [MCP 工具清单](reference/mcp-tools.md) |
| VS Code / Cursor | `apps/vscode` | 编辑器面板、候选审查、Patch 预览与应用 |
| IntelliJ IDEA | `apps/idea` | IDEA Tool Window，复用 CLI / MCP，不复制核心逻辑 |
| Skills | `skills/` | `cyclaw-project-knowledge` / `cyclaw-session-close` / `cyclaw-doc-audit` |
| Git / Session Hooks | `scripts/`、`crates/cyclaw-cli` | `pre-commit`、`SessionStart` / `Stop`，仅作辅助入口 |

## 数据边界

所有运行状态按项目写入 `<project>/.cyclaw/`。任务记录、Fact Ledger、对账报告、候选、Patch、索引和事件均不跨项目共享；带 `session_id` 的活动任务指针按窗口隔离，项目级 Fact 仍可共享。Agent 模型审查状态写入 `.cyclaw/agent-run-state.json`，失败后可按相同 run_id 恢复；审查失败同时进入 `.cyclaw/retry-queue.json` 重试队列，按指数退避异步重试，耗尽后降级为人工处理并写入审计事件。模型审查支持可选的双角色模式：审查者结论经独立怀疑者对抗性复核后按确定性规则融合，怀疑者失败自动降级为单角色结果。模型调用只发生在用户配置 Provider 并授权后。链路追踪数据写入 `.cyclaw/traces.jsonl` 与 `.cyclaw/model-calls.jsonl`，run_id 兼作 trace_id，推理明细仅保留脱敏预览，写入失败不阻断主链路。Fact Ledger 具备乐观并发控制：每条 Fact 携带单调递增的 `revision`，草稿预览时记录目标快照指纹，应用时校验——多个写入者（多会话 Agent、Observer、人工）并发修改同一事实时，后应用者被显式拒绝并要求重新预览，不会静默覆盖。

详细设计、技术选择和阶段计划见 [ADR-001：Rust 作为本地可信核心](design/adr-001-rust-core.md)、[运行时设计](design/agent-runtime.md)、[Agent 集成方案](guide/agent-integrations.md) 和 [路线图](roadmap.md)。
