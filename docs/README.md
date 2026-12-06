# cyClaw 文档导航

> 最后核对：2026-12-06。
> 定位以 [positioning.md](positioning.md) 为唯一口径来源；架构以 [architecture.md](architecture.md) 为准；变更记录以仓库根目录 `CHANGELOG.md` 为准。

## 阅读顺序（新用户）

1. [定位 v1.0](positioning.md) — 它是什么、为谁做、不做什么。
2. [5 分钟快速开始](guide/quickstart.md) — 跑通最小闭环。
3. [Agent 接入配置](guide/agent-setup.md) — Codex / Claude Code / Skills / Hooks。
4. [CLI 速查](reference/cli.md) / [MCP 工具清单](reference/mcp-tools.md) — 按需查阅。

## 文档分类

### 指南（guide）
- [5 分钟快速开始](guide/quickstart.md)
- [Agent 接入配置](guide/agent-setup.md)
- [Agent 集成方案](guide/agent-integrations.md)
- [环境依赖安装说明](guide/environment-setup.md)
- [发布指南](guide/release.md)

### 参考（reference）
- [CLI 速查](reference/cli.md)
- [MCP 工具与 resources](reference/mcp-tools.md)
- [知识治理操作](reference/knowledge-operations.md)
- [依赖与构建环境](reference/dependencies.md)
- [工程验证与风险控制](reference/engineering.md)

### 设计（design）
- [ADR-001：Rust 作为本地可信核心](design/adr-001-rust-core.md)
- [Agent Runtime 设计](design/agent-runtime.md)
- [可观测性设计](design/observability.md)
- [可靠性设计](design/reliability.md)

### 其它
- [架构概览](architecture.md)
- [路线图](roadmap.md)
- [基准结果](benchmarks.md)
- [定位诊断报告（2026-12）](positioning-audit-2026-12.md)
- [面试稿（求职资产，非产品文档）](portfolio/interview-drill.md)

## 文档约定

- 每份文档顶部标注 `状态：现行 / 归档` 与最后核对日期。
- 已过期文档不直接丢弃内容：先提取有效部分，再用 `git rm` 删除，历史可查。
- 文件名不带 `v0.1` 等版本后缀；版本写在正文与变更记录中。
- 涉及「自动写文档 / Auto 策略」的表述一律以 [定位 v1.0 §12](positioning.md#12-运行时策略与写入边界) 为准：当前代码不支持。
