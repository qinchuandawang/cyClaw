# 5 分钟快速开始

> 状态：现行。最后核对：2026-12-06。
> 前提：本机已有 **Rust 1.88+**（MSRV，实测值；见 `Cargo.toml` 的 `rust-version`）与 Git。**当前无 GitHub Release，需从源码构建**（仓库尚未打 `v0.2.0` tag）；发布后可直接下载预编译二进制，届时本节会同步更新。

## 1. 从源码构建 CLI

```bash
cargo build -p cyclaw-cli --release
```

产物：`target/release/cyclaw.exe`（Windows）或 `target/release/cyclaw`（Linux / macOS）。

## 2. 在一个 Git 项目里初始化

```powershell
cyclaw init --path <项目路径>
cyclaw scan --path <项目路径>
cyclaw status --path <项目路径>
```

初始化会创建项目级 `.cyclaw/`，包含画像、配置、索引、候选、Patch 与事件。`.cyclaw/` 默认不应提交到 Git。

## 3. 让 cyClaw 旁路观察变化

```powershell
cyclaw observer run --path <项目路径> --once
# 常驻运行
cyclaw observer run --path <项目路径> --debounce-ms 600
```

Observer 通过文件系统事件监听，再用 Git 内容快照确认真实变化；空闲时会验证事实证据并执行知识对账。它不会自动修改项目文档。

## 4. 走一遍任务记忆闭环

```powershell
cyclaw task begin "接口改造" --objective "保持兼容性" --path <项目路径>
cyclaw task decision "退款请求必须携带 idempotency_key" --rationale "避免重复退款" --evidence src/refund.rs --path <项目路径>
cyclaw task failure "仅依赖客户端重试" --reason "无法覆盖服务端超时" --path <项目路径>
cyclaw task context --query "退款兼容约束" --budget-tokens 2000 --path <项目路径>
cyclaw task reconcile --path <项目路径>
cyclaw task close "接口改造完成" --path <项目路径>
```

## 5. 处理知识候选与文档 Patch

```powershell
cyclaw inbox list --pending --path <项目路径>
cyclaw draft generate --include-pending --path <项目路径>
cyclaw draft list --path <项目路径>
cyclaw draft apply <patch-id> --path <项目路径>
```

写入始终经过 Patch + diff 预览 + 显式确认；`allow_docs_apply` 默认关闭。

## 6. 检索

```powershell
cyclaw index --path <项目路径>
cyclaw search "退款" --path <项目路径>
```

## 7. 接入编辑器与 Agent

- VS Code / Cursor：见 [插件说明](../../apps/vscode/README.md)。
- Codex / Claude Code / Skills / Hooks：见 [Agent 接入配置](agent-setup.md) 与 [集成方案](agent-integrations.md)。

## 8. 自检

```powershell
cyclaw doctor --path <项目路径>
cyclaw policy show --path <项目路径>
cyclaw status --path <项目路径>
```

更多命令见 [CLI 速查](../reference/cli.md)。
