# 更新日志

本项目遵循语义化版本。`0.x` 阶段仍可能调整 MCP 工具、CLI 参数和 `.cyclaw/` 存储格式；破坏性变更会在 Release Notes 中明确说明迁移方式。

## [0.2.0] - 2026-12-06

### 新增

- 独立 Observer 运行时：文件事件采集、Git 快照确认、证据验证、周期对账与事务恢复。
- Fact Ledger 治理：五种 Patch 操作、结构化证据、验证账本、归档索引与 `revision` 乐观并发。
- 可观测性：链路追踪、大模型推理明细与执行事件；失败重试队列、Provider 降级与双角色审查。
- 跨会话任务记忆：决策、失败方案、检查点、知识对账与按 Token 预算的上下文编译。
- 可复现基准与文档基准报告（见 `docs/benchmarks.md`）。

### 变更

- 定位统一为「面向 Coding Agent 的本地项目记忆与知识治理层」，唯一口径见 `docs/positioning.md`。
- 文档体系重构为 `guide` / `reference` / `design` / `portfolio`；删除 5 份重复或过期文档，历史可从 git 追溯。
- 删除所有「自动写文档 / Auto 策略」的失效表述；运行时策略仅 `observe` / `review` / `smart`。
- 主仓库切换为 GitHub，Gitee 降为镜像；元数据与 README 链接同步。
- 版本号同步至 0.2.0（Rust workspace、VS Code 插件、IDEA 插件）。

### 修复

- 修复面试稿中的绝对本地路径链接，改为相对链接。
- 修复 `docs/architecture.md` 中描述不存在模块与失效链接的问题。
- 修复 `apps/vscode/README.md` 与 `SECURITY.md` 中关于自动写文档的错误描述。

### 已知限制

- 官方 VSIX 当前只内置 Windows x64 CLI。
- 无 GitHub Release 与 tag（本轮不执行发布动作）。
- 仓库标签与 GitHub topic 需在网页端手动维护。

## [0.1.6] - 2026-07-22

### 新增

- 任务生命周期协议：开始任务、上下文编译、决策/失败方案记录、检查点、知识对账和关闭任务。
- 跨任务 Fact Ledger，以及重复、冲突、失效事实的治理建议。
- VS Code 任务中心和 Codex MCP 任务工具。
- GitHub 开源基线：CI、Release、社区、安全和依赖更新配置。

### 变更

- 文档 Patch 支持 `create`、`update`、`merge`、`supersede`、`delete`。
- Watch 改为文件系统事件驱动，并保留 Git 快照去重。

### 已知限制

- 官方 VSIX 当前只内置 Windows x64 CLI。
- 知识冲突识别是启发式建议，必须结合证据人工或由 Agent 审阅。
