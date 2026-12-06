[中文](README.md) | [English](README.en.md)

# cyClaw

> **cyClaw 是面向 Coding Agent 的本地项目记忆与知识治理层：任务开始前编译有来源、受预算的上下文，任务结束后把项目变化沉淀为可审计、可撤销的知识 Patch，防止项目文档随 AI 编码不断熵增。**

- 主仓库：[GitHub](https://github.com/qinchuandawang/cyClaw)
- 镜像：[Gitee](https://gitee.com/zhu-chengyuu/cy-claw)
- 当前版本：`0.2.0`（`v0.x` 阶段，MCP 工具、CLI 参数与 `.cyclaw/` 存储格式仍可能调整）
- 当前状态：**暂无 GitHub Release**，请从源码构建（见下方快速开始）；`0.2.0` 尚未打 tag。
- 许可证：[MIT](LICENSE)

## 解决什么问题

1. **跨会话记忆丢失**：新会话反复探索项目约束、架构决策和踩过的坑。
2. **文档熵增**：知识只有 append，没有 merge / supersede / delete，重复和过期内容越积越多。
3. **上下文浪费**：为「安全」把整个仓库塞给模型，有效信息密度低、成本高。

cyClaw 在旁路观察文件、Git 和测试变化，把它们变成**有证据的项目事实**；任务开始时只编译最相关的上下文，任务结束时用可 diff、可撤销的 Patch 治理知识——不是再追加一段文档。

```text
任务开始 -> 上下文编译 -> Agent 执行
        -> 事实捕获 -> 冲突与重复检查 -> 知识治理
        -> 下一次任务继续使用
```

## 与替代方案的对比

| 维度 | cyClaw | CLAUDE.md / AGENTS.md | Cursor Rules | 云端记忆服务 | repo-map 类工具 |
|---|---|---|---|---|---|
| 数据位置 | 项目本地 `.cyclaw/` | 仓库内 Markdown | 仓库 / 编辑器内 | 云端 | 本地 |
| 自动写文档 | **否**，Patch 显式应用 | 否，人工维护 | 否，手动维护 | 视产品而定（未实测） | 不适用 |
| 知识治理（合并 / 取代 / 删除） | 五操作为一等能力 | 无 | 无 | 部分具备（未实测） | 无 |
| 证据与可审计 | Fact 证据 + 事件 + 可撤销 | 无 | 无 | 视产品而定（未实测） | 无 |
| 跨 Agent 复用 | MCP + Skills 共用同一份事实 | 各工具分别配置 | 绑定编辑器 | 视产品而定（未实测） | 视工具而定 |
| 联网依赖 | 默认不联网 | 不需要 | 不需要 | 需要 | 不需要 |

只需要一份静态说明时，`CLAUDE.md` / `AGENTS.md` 更简单；需要多人实时共享记忆时，本项目的本地优先设计不适合。完整对比与依据见 [定位 v1.0 §8](docs/positioning.md#8-与替代方案的对比)。

## 5 分钟快速开始

```bash
git clone https://github.com/qinchuandawang/cyClaw.git
cd cyClaw
cargo build -p cyclaw-cli --release
```

在你的目标 Git 项目中：

```powershell
cyclaw init --path <项目路径>
cyclaw scan --path <项目路径>
cyclaw status --path <项目路径>
cyclaw observer run --path <项目路径> --once
cyclaw index --path <项目路径>
cyclaw search "你的问题" --path <项目路径>
```

任务记忆闭环：

```powershell
cyclaw task begin "接口改造" --objective "保持兼容性" --path <项目路径>
cyclaw task decision "退款请求必须携带 idempotency_key" --rationale "避免重复退款" --evidence src/refund.rs --path <项目路径>
cyclaw task failure "仅依赖客户端重试" --reason "无法覆盖服务端超时" --path <项目路径>
cyclaw task context --query "退款兼容约束" --budget-tokens 2000 --path <项目路径>
cyclaw task reconcile --path <项目路径>
cyclaw task close "接口改造完成" --path <项目路径>
```

接入 Codex / Claude Code：

```powershell
.\scripts\install-codex-mcp.ps1
.\scripts\install-agent-skills.ps1 -Target Both -ProjectPath "<项目路径>"
```

详细步骤见 [5 分钟快速开始](docs/guide/quickstart.md) 与 [Agent 接入配置](docs/guide/agent-setup.md)。

## 能力清单

- **Rust Core + CLI**：扫描、变更雷达、知识收件箱、文档 Patch、Fact Ledger、本地检索。
- **旁路 Observer**：文件事件 + Git 快照确认 + 证据验证 + 周期对账；不依赖 MCP 是否被 Agent 启动。
- **上下文编译**：按任务目标与 Token 预算生成带来源、有关联原因的最小上下文包。
- **知识治理五操作**：`create` / `update` / `merge` / `supersede` / `delete`，全部可 preview / apply / revert。
- **跨 Agent 接入**：stdio MCP、3 个 Skills、Git `pre-commit`、会话 Hook、VS Code / Cursor 与 IDEA 插件。
- **可观测与恢复**：链路追踪、模型推理明细、失败重试队列、Provider 降级、可选双角色审查。

完整命令见 [CLI 速查](docs/reference/cli.md) 与 [MCP 工具清单](docs/reference/mcp-tools.md)。

## 安全与边界

- 默认本地：状态、事实、任务、Patch、索引、事件都写在项目 `.cyclaw/`，不应提交到 Git。
- 默认不联网：模型调用与联网需显式配置 Provider 并授权；API Key 只保存环境变量名或编辑器 SecretStorage。
- 知识写入只涉及 `docs/` 与 `.cyclaw/`，不改业务源码；**MCP 不提供任意 Shell 或任意文件写入**。CLI 的 `cyclaw exec -- <command>` 是用户显式调用的命令包装器，仅记录执行结果，不受 `policy` 约束，不是受限沙箱。
- **不存在自动写入文档的路径**：没有 `auto` 策略、没有 `allow_auto_apply_docs`；文档写入必须经 Patch 显式应用并受 `allow_docs_apply`（默认关闭）约束。
- 所有写操作保留 Patch、事件与撤销能力，可从 Git diff 和 `.cyclaw/events.jsonl` 追溯。

详见 [SECURITY.md](SECURITY.md)、[PRIVACY.md](PRIVACY.md) 与 [定位 v1.0 §13](docs/positioning.md#13-安全与权限边界)。

## 文档导航

- [定位 v1.0](docs/positioning.md) — 唯一口径来源：是什么、为谁做、不做什么。
- [文档入口](docs/README.md) — 全部文档的分类与阅读顺序。
- [架构概览](docs/architecture.md) / [路线图](docs/roadmap.md) / [基准结果](docs/benchmarks.md)。
- [定位诊断报告](docs/positioning-audit-2026-12.md) — 本轮重构的问题清单与证据。

## 路线图与现状

当前 `v0.x` 预稳定：核心闭环、MCP、两个编辑器插件、可观测性与可靠性已实现；非 Windows 发布物、桌面客户端与团队协作仍在处理或后置。详见 [路线图](docs/roadmap.md)。

## 贡献与许可

欢迎 Issue、讨论与 PR。贡献前请阅读 [CONTRIBUTING.md](CONTRIBUTING.md) 与 [行为准则](CODE_OF_CONDUCT.md)。安全漏洞请按 [SECURITY.md](SECURITY.md) 私下报告，不要公开 Issue。

本项目以 [MIT](LICENSE) 许可证开源。
