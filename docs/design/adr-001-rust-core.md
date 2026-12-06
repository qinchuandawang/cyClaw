# ADR-001：Rust 作为本地可信核心

> 状态：已接受。日期：2026-12-06（从历史 `cyclaw-tech-architecture-v0.2.md` 提取并重写）。

## 背景

cyClaw 需要在用户本机长期运行，负责文件系统扫描、Git diff 分析、文档 Patch、本地索引、Git Hook、后台监听、权限控制、本地命令包装与 MCP Server。它不是一个 Web 聊天应用，而是一个「本地可信知识引擎」。

核心约束：

- 单二进制或低依赖分发，避免用户机器上的运行时版本差异。
- 文件扫描、Patch、索引、权限边界必须稳定、可审计。
- CLI、MCP、编辑器插件复用同一个核心，不复制逻辑。

## 决策

```text
核心引擎 / CLI / MCP Server：Rust
插件与配置界面：TypeScript（VS Code / Cursor）、Kotlin（IDEA）
知识规则与提示词：Markdown / YAML
存储：Markdown + SQLite + JSONL
桌面客户端：Tauri + React，后置
```

## 备选方案

| 方案 | 优点 | 不采用的原因 |
|---|---|---|
| TypeScript / Node.js Core | 迭代快、生态丰富、模型支持好 | Node 运行时与 npm 依赖增加分发与安全成本；文件监听与权限边界跨平台差异大 |
| Go | 单二进制、并发与 CLI 体验好、效率高 | 与 Tauri 生态不如 Rust 自然；AST / patch / 索引生态贴合度较低 |
| Python | LLM/RAG 生态强、原型快 | 桌面分发与 Windows 环境差异大；长期守护进程体验不稳定 |
| Kotlin / JVM | 适合 JetBrains 插件、企业生态强 | CLI 与轻量桌面分发重，冷启动与体积偏大 |

## 理由

1. 成熟 AI Coding 工具普遍把本地执行、权限边界、分发体验和跨平台稳定性放在更高优先级；cyClaw 的核心问题与之同类。
2. Rust 对文件系统、Git、SQLite、patch、索引、长期后台服务与权限边界更贴合。
3. CLI 是调试与自动化入口，不是最终用户形态；一个稳定的 native core 可以复用到 CLI、MCP、Hook 与插件。
4. TypeScript 仍在插件、配置与提示词层发挥效率优势，不是被排除。

## 后果

正面：分发形态简单、边界清晰、核心可复用、供应链更可控。
代价：核心层开发速度低于脚本语言；UI 必须用 Web 技术单独构建；贡献门槛相对较高。

## 已撤销的历史设计

旧版架构文档曾规划 `packages/`、`apps/desktop`（Tauri）、`apps/cli` 等目录，均与当前仓库不符。当前实际结构为 `crates/`、`apps/vscode`、`apps/idea`、`skills/`。桌面端保持后置，不在此 ADR 的交付范围内。
