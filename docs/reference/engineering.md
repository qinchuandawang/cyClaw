# 工程验证与风险控制

> 状态：现行。最后核对：2026-12-06。
> 内容从历史 `cyclaw-implementation-plan-v0.1.md` 的测试计划与风险控制章节提取，去掉已过期的阶段状态。

## 1. 单元测试重点

- 配置读取与权限判定。
- 项目扫描规则。
- Git diff 解析与变更分类。
- 知识候选评分与重要性判定。
- Document Patch 与 Fact Patch 生成、应用、撤销。
- SQLite FTS5 索引与字面量安全查询。
- Fact 证据哈希、验证账本与归档恢复。
- Observer 事件合并、Git 快照去重与对账建议。
- 重试队列的指数退避、降级与耗尽处理。

## 2. Fixture 项目

| Fixture | 用途 | 状态 |
|---|---|---|
| `fixtures/node-api` | 依赖、环境变量与配置变化 | 已有 |
| `fixtures/java-spring` | Java / Spring Boot 技术栈识别 | 已有 |
| `fixtures/rust-cli` | Rust 项目扫描与 CLI 行为 | 已有 |
| `fixtures/python-fastapi` | Python 项目识别 | 已有 |
| `fixtures/go-service` | Go 项目识别 | 待补 |

每个 fixture 应包含：初始代码、修改后的 diff、预期变更分析、预期知识候选、预期文档更新。

## 3. 端到端链路

```text
init -> scan -> observer run --once -> inbox -> draft -> apply -> index -> search
```

补充链路：

```text
task begin -> decision / failure -> checkpoint -> reconcile -> close
fact preview -> fact apply -> fact revert
trace list -> trace show -> model calls list
retry list -> retry run -> abandon_retry
```

Windows 端到端验证脚本：

```powershell
.\scripts\smoke-cli.ps1
.\scripts\verify-plugins.ps1
.\scripts\verify-codex-mcp.ps1
.\scripts\verify-model-provider.ps1
.\scripts\test-observer-e2e.ps1
.\scripts\evaluate-task-memory.ps1
```

## 4. 风险控制

### 4.1 噪音过多
风险：cyClaw 产生过多「建议更新文档」，用户逐渐忽略。
控制：初始规则保守；重要性评分；忽略规则；项目级阈值配置。

### 4.2 知识被污染
风险：未经审阅的 AI 草稿污染文档。当前产品不存在自动写入路径，通过显式 Patch 预览与确认控制该风险。
控制：不静默写入；先进入知识收件箱；必须 diff 预览；用户确认后应用；保留撤销路径。

### 4.3 模型输出不稳定
风险：草稿质量不一致。
控制：结构化 Schema 校验；模板化文档格式；模型只做语义和草稿；规则与 AST 优先。

### 4.4 隐私问题
风险：项目代码被上传给模型。
控制：默认离线；模型调用需显式配置；发送前显示上下文摘要；支持本地或自有 Provider。

### 4.5 并发写入
风险：多个 Agent 会话、Observer 与人工同时修改同一 Fact。
控制：Fact `revision` 乐观并发 + 应用前快照指纹校验，后应用者被显式拒绝并要求重新预览。

### 4.6 Rust 开发速度
风险：Rust-first 降低早期迭代速度。
控制：核心模块拆小；CLI 优先；提示词与规则外置为 Markdown / YAML；UI 后置。

## 5. 验证脚本清单

`scripts/` 下的脚本分两类：**已接入 CI** 与 **仅本地手动**。CI 配置见 `.github/workflows/ci.yml`。

| 脚本 | 用途 | CI 状态 |
|---|---|---|
| `evaluate-task-memory.ps1` | 可复现任务记忆基准，产出 `docs/benchmarks.md` 的数据 | 仅本地手动（结果写入文档，非断言型） |
| `install-agent-skills.ps1` | 安装 3 个 Skill 到 Codex / Claude Code | 仅本地手动（写用户环境） |
| `install-codex-mcp.ps1` | 配置 Codex MCP 接入 | 仅本地手动（写用户环境） |
| `package-vscode.ps1` | 打包 VSIX（内置 Windows x64 CLI） | Release 流水线调用 |
| `smoke-cli.ps1` | CLI 初始化 / 扫描 / 候选 / Patch 冒烟 | **已接入 CI**（Windows job） |
| `test-observer-e2e.ps1` | Observer 端到端：事件、游标恢复、去重 | **已接入 CI**（Windows job） |
| `verify-codex-mcp.ps1` | 校验 Codex MCP 配置连通性 | 仅本地手动（需真实客户端） |
| `verify-model-provider.ps1` | 校验模型 Provider 配置 | 仅本地手动（需 API Key） |
| `verify-plugins.ps1` | 校验两个编辑器插件产物 | 仅本地手动（需已构建产物） |
| `check-mcp-tools-doc.ps1` | 核对 MCP 工具文档与 `tools()` 注册一致 | 仅本地手动（文档维护时执行） |

## 6. 发布前检查

- `cargo test` 全绿；`cargo clippy --workspace --all-targets -- -D warnings` 无警告；`cargo fmt --all -- --check` 通过。
- MSRV：`cargo +1.88.0 check --workspace --locked` 通过（`rust-version = "1.88"` 为实测值）。
- `apps/vscode`：`pnpm run check`、`pnpm run lint`、`pnpm run test`、`pnpm run compile` 全部通过。
- `apps/idea`：Gradle 可用时执行 `gradlew.bat buildPlugin`。
- README、定位文档、插件描述、CHANGELOG 口径一致（唯一口径见 `docs/positioning.md`）。
- CHANGELOG 与版本号同步；MCP 工具清单执行 `scripts/check-mcp-tools-doc.ps1` 差异为 0。
- 全仓无失效相对链接、无绝对本地路径。
