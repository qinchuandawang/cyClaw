# 更新日志

本项目遵循语义化版本。`0.x` 阶段仍可能调整 MCP 工具、CLI 参数和 `.cyclaw/` 存储格式；破坏性变更会在 Release Notes 中明确说明迁移方式。

## [Unreleased]

### 修复

- 修正安全口径：明确「MCP 不提供任意 Shell 或任意文件写入」，CLI `exec` 为用户显式调用的命令包装器、不受 `policy` 约束；`SECURITY.md` 与 `SUPPORT.md` 的渠道改为 GitHub，Gitee 仅为镜像。
- 修复 `release.yml`：`workflow_dispatch` 的 tag 输入现用于所有 checkout，避免构建默认分支却发布到指定 tag；调换 `vscode` job 中 pnpm 与 setup-node 的顺序。
- 发布前新增 `verify` 门禁（Rust 测试/静态检查 + 前端 check/lint/test/compile），CI 增加 `v*` tag 触发，发布流程不再绕过测试。
- 补齐 MCP 工具清单遗漏的 `list_tasks`，新增 `scripts/check-mcp-tools-doc.ps1` 核对脚本。
- MCP stdio 写端改为规范要求的换行分隔 JSON，读端保留 Content-Length 兼容；VS Code 与 IDEA 插件改为按行解析，修复含中文多帧被按字节切分导致的解析失败。
- 修复项目锁 TOCTOU：空锁文件在写入宽限期内不再判陈旧，Drop 仅在 nonce 匹配时删除，进程状态不可判定时保守视为存活；并发应用回归测试扩展到 200 轮。
- `task_id` / 文档 `patch_id` 全链路标识符校验，MCP schema 补 `pattern` / `maxLength`；文档目标路径改为 canonicalize + 组件级 `..` 判断，合法双点文件名不再被误拒。
- 事件日志追加加锁并报告坏行号；文档 Patch 增加事务日志与原子写，MCP 启动时恢复；task / 对账 / 草稿 / 配置写入统一使用公共 `atomic_write`。
- 证据校验覆盖 `evidence` 全集；脱敏支持中文键名、裸凭据与 YAML 多行值；文档草稿 ID 纳入时间戳与内容摘要，显式操作路径也执行去重。
- 修复 Observer 文件监听自激风暴：事件相关性过滤改为在指标写盘前执行，避免 `observer-state.json` 的写入事件反复触发循环、淹没真实文件变更；`test-observer-e2e.ps1` 连续 3 轮通过。
- 修正陈旧锁判定反转：仅在明确判定持有进程已退出时才将锁判为陈旧，`Running` / `Unknown` 一律保守视为存活；补「已退出进程残留锁可重新获取」回归测试。此项修正上一轮引入的判定反转。
- `test-observer-e2e.ps1` 统一以 UTF-8 解码子进程输出，修复中文 Windows 下「变更=否」等断言因编码错乱而失败。

### 变更

- **行为变更 · MCP 帧格式**：写端改为换行分隔 JSON；读端同时接受旧式 Content-Length 帧，既有客户端无需立即迁移。
- **行为变更 · `allow_network`**：模型调用现在要求 `allow_model_call` 与 `allow_network` 同时开启；此前该开关仅显示不生效。
- **行为变更 · 指纹**：新草稿使用 SHA-256 稳定指纹并写入 `fingerprint_version=1`；存量草稿按 `fingerprint_version=0` 用旧算法校验，不会批量失效。
- **行为变更 · Token 估算**：统一为 CJK 感知启发式（ASCII ÷4、CJK ×1，含 20% 安全系数），中文估算量级修正；`FactContext` 新增 `requested_budget_tokens` 回传原始请求预算。
- `config.yaml` 的 `schema_version` / `default_level` / `read_scope` / `denied_paths` 现被解析；`write_scopes: ["."]` 表示项目内全部允许（仍受 `denied_paths` 约束）；`read_scope` 为预留字段，暂不参与判定。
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
