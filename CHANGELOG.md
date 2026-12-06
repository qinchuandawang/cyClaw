# 更新日志

本项目遵循语义化版本。`0.x` 阶段仍可能调整 MCP 工具、CLI 参数和 `.cyclaw/` 存储格式；破坏性变更会在 Release Notes 中明确说明迁移方式。

## [Unreleased]

### 修复

- 修正安全口径：明确「MCP 不提供任意 Shell 或任意文件写入」，CLI `exec` 为用户显式调用的命令包装器、不受 `policy` 约束；`SECURITY.md` 与 `SUPPORT.md` 的渠道改为 GitHub，Gitee 仅为镜像。
- 修复 `release.yml`：`workflow_dispatch` 的 tag 输入现用于所有 checkout，避免构建默认分支却发布到指定 tag；调换 `vscode` job 中 pnpm 与 setup-node 的顺序。
- 发布前新增 `verify` 门禁（Rust 测试/静态检查 + 前端 check/lint/test/compile），CI 增加 `v*` tag 触发，发布流程不再绕过测试。
- 补齐 MCP 工具清单遗漏的 `list_tasks`，新增 `scripts/check-mcp-tools-doc.ps1` 核对脚本。

### 变更

- 对账口径变更：极性相反的事实优先判为 `Conflict`（推荐 `supersede`），不再被高相似度误判为 `Duplicate` 并推荐 `merge`；报告新增 `polarity_conflict_count` / `truncated` / `total_facts`，历史报告的 duplicate/conflict 计数不再可比。
- MSRV 由声明值 `1.85` 修正为实测值 `1.88`（1.85/1.86/1.87 均因依赖或 `let_chains` 失败，1.88 通过）。
- 新增 `rust-toolchain.toml` 固定 1.96.0；CI 增加 MSRV、依赖审计（`rustsec/audit-check`）、Windows 冒烟（`smoke-cli.ps1`、`test-observer-e2e.ps1`）作业；IDEA 的 CI 由 `compileKotlin` 改为 `buildPlugin`。
- VS Code 插件新增 ESLint 与 6 个纯逻辑单测；`permissionEnabled` / `permissionLabel` / `secretKey` 抽到 `src/logic.ts`。
- README / README.en / quickstart 明确「当前无 GitHub Release，需从源码构建」；`docs/positioning.md` 指标表补充当前验证状态，避免把未测量项误读为已验证收益。
- `docs/roadmap.md` 与 `docs/reference/engineering.md` 更新现状、验证脚本清单与发布前检查。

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
