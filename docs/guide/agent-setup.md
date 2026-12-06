# Agent 接入配置

> 状态：现行。最后核对：2026-12-06。
> 本文给安装步骤；协议与工具语义见 [Agent 集成方案](agent-integrations.md)。

## 1. 注册本地 stdio MCP（Codex）

在 cyClaw 仓库根目录：

```powershell
.\scripts\install-codex-mcp.ps1
```

注册结果等价于：

```toml
[mcp_servers.cyclaw]
command = "<cyclaw 二进制路径>"
args = ["mcp"]
```

注册后新建 Codex 会话或重启客户端；已打开的会话不会动态加载 MCP 工具。

需要把 MCP 固定到单个项目时：

```toml
[mcp_servers.cyclaw]
command = "<cyclaw 二进制路径>"
args = ["mcp", "--path", "<项目路径>"]
```

不固定 `--path` 时，cyClaw 使用 MCP 启动时的当前工作目录作为项目边界。

传输格式已符合 MCP stdio 规范：请求与响应均为**换行分隔 JSON**（`serde_json::to_string` 保证无内嵌换行）。读端仍兼容旧式 `Content-Length` 帧，已按旧格式接入的客户端无需立即迁移。

## 2. 安装 Skills

```powershell
.\scripts\install-agent-skills.ps1 -Target Both -ProjectPath "<项目路径>"
```

会安装三个 Skill：

- `cyclaw-project-knowledge`：代码 / API / Schema / 依赖 / 配置 / 架构变化后维护非代码知识。
- `cyclaw-session-close`：会话结束时收尾与对账。
- `cyclaw-doc-audit`：文档审计。

Skills 中只允许 `observe` / `review` / `smart` 三种运行策略，**没有 `auto` 策略**，也不存在自动写入文档的路径。

## 3. 安装 Git Hook

```powershell
cyclaw hooks install-git --path "<项目路径>"
cyclaw hooks status --path "<项目路径>"
```

默认 `pre-commit` 只提示；设置 `CYCLAW_HOOK_STRICT=1` 后，本轮 staged 变化产生高置信度知识候选时会阻止提交。

## 4. Claude Code / Codex 会话 Hook

具体 `SessionStart` / `Stop` 配置见 [Agent 集成方案](agent-integrations.md)。Hook 只作为会话开始展示待处理知识、会话结束轻量收尾的交互点；即使 Hook 未执行，Observer 仍可根据项目事件工作。

## 5. 模型 Provider（可选）

```powershell
cyclaw model add deepseek `
  --base-url https://api.deepseek.com `
  --model deepseek-v4-flash `
  --api-key-env DEEPSEEK_API_KEY

cyclaw model test deepseek
```

cyClaw 只把**环境变量名**写入 `.cyclaw/model-providers.yaml`，不写入 API Key。联网与模型调用默认关闭，需显式授权。

## 6. 验证

```powershell
.\scripts\verify-codex-mcp.ps1
.\scripts\verify-model-provider.ps1
cyclaw doctor --path "<项目路径>"
```
