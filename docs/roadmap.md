# cyClaw 路线图

> 状态：现行。最后核对：2026-12-06。
> 本文件取代历史 `cyclaw-implementation-plan-v0.1.md` 中的阶段计划与「下一步」章节；历史计划已删除，git 历史可查。

## 1. 当前状态

版本基线：`0.2.0`（已写入 `Cargo.toml` 与两个插件，**尚未打 tag、无 GitHub Release**；上一稳定记录为 `0.1.6`，2026-07-22）。
当前阶段：`v0.x` 预稳定。MCP 工具、CLI 参数与 `.cyclaw/` 存储格式仍可能调整，破坏性变更会在 Release Notes 说明迁移方式。
最低支持 Rust 版本：**1.88**（实测：`cargo +1.87.0 check` 因 `let_chains` 与 `icu_*` 依赖失败，`+1.88.0` 通过）。

| 能力 | 状态 | 说明 |
|---|---|---|
| Rust Core + CLI | 已实现 | `init` / `scan` / `status` / `diff` / `index` / `search` / `task` / `fact` / `trace` / `retry` / `policy` 等 |
| 变更检测 | 已实现 | Change Radar 识别 API / Schema / 依赖 / 配置 / 环境变量等变化 |
| 旁路观察 | 已实现 | 独立 Observer：文件事件 + Git 快照确认 + 证据验证 + 周期对账 |
| 知识收件箱与文档 Patch | 已实现 | 五种治理操作 `create/update/merge/supersede/delete`，可 preview / apply / revert |
| Fact Ledger | 已实现 | 结构化事实、证据、取代关系、`revision` 乐观并发、事务恢复 |
| 本地检索 | 已实现 | SQLite FTS5 + 结构化元数据 |
| MCP Server | 已实现 | stdio JSON-RPC，工具与 resources 见 [MCP 工具清单](reference/mcp-tools.md) |
| 可观测性 | 已实现 | `.cyclaw/traces.jsonl`、`.cyclaw/model-calls.jsonl`、执行事件与 trace 关联 |
| 可靠性 | 已实现 | 失败重试队列、指数退避、Provider 降级、双角色审查（`critic`） |
| VS Code / Cursor 插件 | 已实现（Windows x64 内置 CLI） | 其他平台可从源码运行并配置外部 CLI |
| IntelliJ IDEA 插件 | 已实现基础版 | Java 17，IDEA Community 2023.3 及兼容版本 |
| Skills / Hooks | 已实现 | 3 个 Skill；`session-start` / `session-stop` / Git `pre-commit` |
| 可复现基准 | 已建立 | 见 [基准结果](benchmarks.md) |
| CI / 工程护栏 | 已建立 | 三平台 Rust 测试、MSRV 校验、依赖审计、Secret scan、Windows 冒烟、前端 check/lint/test/compile；发布前必经 `verify` job |
| Tauri / React 桌面端 | 未开始（后置） | 核心协议与能力稳定后再做 |
| 云端同步 / 团队协作 | 不做（当前阶段） | 与本地优先定位冲突 |

## 2. 下一步（按优先级）

### P0：让新用户能在 5 分钟内跑通
- **当前无 Release**：README 与 quickstart 已明确「需从源码构建」。首次发布需由维护者手动打 `v0.2.0` tag（tag 会触发 `release.yml`，其中已包含 `verify` 门禁与正确的 checkout ref）。
- 补齐非 Windows 平台的 CLI 发布物，让 VSIX 不再只内置 Windows x64 CLI。
- 在 GitHub Releases 提供清晰的安装矩阵与校验信息。
- 启用 GitHub Private Vulnerability Reporting（`SECURITY.md` 已按此撰写，需在网页端开启）。
- 持续维护 README / 定位文档 / 插件描述 / CHANGELOG 的口径一致（验收标准见本文件与 `docs/positioning.md`）。

### P1：让主张可验证
- 扩充 `docs/benchmarks.md` 的样本：从仓库 fixtures 扩展到真实开源项目。
- 增加「同一任务有 / 无 cyClaw 上下文」的对照实验，量化重复探索与 Token 消耗。
- 增加 Patch 接受率的长期统计口径。

### P2：能力增强
- 证据验证归档的查询性能与 retention 策略。
- Provider 生态扩展（在现有 OpenAI-compatible 通用适配之上）。
- 可选的向量检索作为 FTS5 的语义补充，不作为唯一检索路径。

### P3：明确后置
- Tauri + React 桌面工作台。
- 团队协作与云端同步（需重新评估是否仍符合定位）。

## 3. 明确不做

- 不改业务源码；MCP 不暴露任意 Shell 或任意路径写入；不静默写文档。CLI 的 `exec` 由用户显式调用，仅记录执行结果。
- 不做自动写入文档策略（代码中无 `auto` 策略，无 `allow_auto_apply_docs`）。
- 不做通用 Coding Agent，不与 Codex / Claude Code 竞争代码生成能力。

## 4. 发布与分支

- 主仓库：`https://github.com/qinchuandawang/cyClaw`
- 镜像：`https://gitee.com/zhu-chengyuu/cy-claw`
- 版本策略：`0.x` 使用 minor 版本承载能力与格式变化；发布由维护者手动打 tag（tag 会触发 `.github/workflows/release.yml`）。
