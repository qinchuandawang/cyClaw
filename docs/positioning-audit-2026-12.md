# cyClaw 定位与文档诊断报告（2026-12-06）

> 本报告是 `PLAN.md` Step 1 的产物，保留为历史记录，不随文档重构删除。
> 判定原则：**代码是事实来源**；文档与代码冲突时，以代码为准。
> 核查范围：README、docs/ 全部 13 份文档、apps/vscode、apps/idea、skills/、crates/ 权限与 MCP 层、git 远端与提交历史。

## 1. 结论摘要

cyClaw 的产品能力已经明显领先于它的对外表达：代码演进到 Fact 乐观并发、链路追踪、失败重试与双角色审查，但定位与文档体系仍停留在 2026-07 的 v0.1.6 叙事，且混入了从未落地或已删除的能力描述。

五个高优先问题：

1. 一句话定位有 5 个版本，彼此不构成包含关系。
2. 7 份带 `v0.1` 后缀的设计文档已过期，其中 2 份描述不存在的模块或已删除的能力。
3. 文档声称存在「自动写文档」与 `Auto` 运行策略，代码中不存在。
4. 对外元数据仍指向 Gitee，而项目主仓库已是 GitHub。
5. 核心主张缺少可复现证据，竞品对比、ICP、公开路线图均为空白。

---

## 2. L1 定位层

| # | 问题 | 证据 | 严重度 | 本轮处理 |
|---|---|---|---|---|
| 1.1 | 一句话定位有 5 个版本 | `README.md:3`「项目记忆、事实治理与上下文控制层」；`docs/cyclaw-positioning-v0.1.md:9`「独立项目知识观察器与治理器」；`docs/cyclaw-implementation-plan-v0.1.md:9`「AI Coding 时代的项目知识维护层」；`docs/cyclaw-tech-architecture-v0.1.md:629`「项目知识的守门人」；`apps/vscode/package.json:4` 另一版 | 高 | 修复：新建唯一口径 `docs/positioning.md` v1.0 |
| 1.2 | 文件名版本与内容版本冲突 | `docs/cyclaw-positioning-v0.1.md:1` 标题为 v0.4；`docs/cyclaw-tech-architecture-v0.1.md:1` 标题为 v0.2 | 高 | 修复：删除旧文件，去版本后缀 |
| 1.3 | 目标用户模糊 | 定位文档写「Coding Agent 与开发团队」，但产品是单机本地优先，无团队/云端能力 | 中 | 修复：明确 ICP 与非 ICP |
| 1.4 | 概念过载 | 对外同时出现 Fact Ledger、五种治理操作、上下文编译、Observer、Change Radar、Inbox、Patch 等 7+ 概念 | 中 | 修复：收敛为 1 个 hero 概念 + 支撑概念 |
| 1.5 | 无反定位 | 未声明「不做什么」，读者容易误认为是通用 Coding Agent 或云记忆服务 | 中 | 修复：新增反定位章节 |
| 1.6 | 无竞品对比 | README 与定位文档均无与 CLAUDE.md / AGENTS.md / Cursor Rules / 云记忆服务的对比 | 高 | 修复：新增对比矩阵，标注未实测项 |

## 3. L2 叙事与证据层

| # | 问题 | 证据 | 严重度 | 本轮处理 |
|---|---|---|---|---|
| 2.1 | 核心主张不可验证 | 「减少文档熵增」「上下文编译」「节省 Token」均为定性表述；仅 `scripts/evaluate-task-memory.ps1` 有跨会话召回测试 | 高 | 修复：扩展为可复现基准，产出 `docs/benchmarks.md` |
| 2.2 | 指标只写在文档里 | `docs/cyclaw-positioning-v0.1.md:176-186` 列出 7 项指标，无采集实现 | 中 | 修复：指标定义与采集方式写入定位 v1.0 和基准文档 |
| 2.3 | 缺少入门视图 | README 直接给出 40+ 命令，没有 5 分钟路径 | 中 | 修复：README 重排 + `docs/guide/quickstart.md` |
| 2.4 | 无英文版 | 全仓仅中文 README，与 GitHub 面向的国际开发者不匹配 | 中 | 修复：新增 `README.en.md` |

## 4. L3 文档信息架构层

| # | 问题 | 证据 | 严重度 | 本轮处理 |
|---|---|---|---|---|
| 3.1 | 阶段计划严重过期 | `docs/cyclaw-implementation-plan-v0.1.md:953-964` 仍写「下一步：补齐 IDEA 插件构建验证」，而提交历史显示 observability / trace / retry / 双角色审查 / Fact 乐观并发均已完成 | 高 | 修复：提取有效内容后删除，改写为真实 roadmap |
| 3.2 | 架构文档描述不存在的模块 | `docs/cyclaw-tech-architecture-v0.1.md:245-292` 列出 `packages/`、`apps/desktop`（Tauri）；实际仓库无这两个目录 | 高 | 修复：只保留选型理由，压缩为 ADR，删除原文 |
| 3.3 | 架构文档漏掉真实模块 | 同文档未包含 `cyclaw-memory`、`apps/idea`、`skills/`、Observer runtime、trace/retry | 高 | 修复：更新 `docs/architecture.md` |
| 3.4 | 变更记录重复 | `docs/changelog.md` 是被架空的兼容桩，与根 `CHANGELOG.md` 重复 | 中 | 修复：删除 |
| 3.5 | 操作说明重复且混杂 | 根目录 `操作文档.md` 与 README 功能重叠，开发态/使用态混写，含本地绝对路径 | 中 | 修复：提取唯一内容后删除 |
| 3.6 | 绝对本地路径链接 | `docs/cyclaw-agent-interview-drill-v0.1.md:226` 链接为 `/D:/Git/Job%20Search%20Preparation/cyClaw/docs/cyclaw-positioning-v0.1.md:1`，换机器即断 | 高 | 修复：改为相对链接并指向新定位文档 |
| 3.7 | 文档无状态标记 | 13 份文档均无「现行 / 归档」状态与最后核对日期 | 中 | 修复：统一状态头 |
| 3.8 | 文档入口缺失 | `docs/` 无导航页，读者无法判断哪份权威 | 中 | 修复：新增 `docs/README.md` |

## 5. L4 仓库与元数据层

| # | 问题 | 证据 | 严重度 | 本轮处理 |
|---|---|---|---|---|
| 4.1 | 对外链接仍指向 Gitee | `Cargo.toml:25,26`、`apps/idea/.../plugin.xml:4`、`apps/vscode/package.json:8,11,14`、`README.md:31` 共 7 处 | 高 | 修复：全部改 GitHub，Gitee 降级为镜像 |
| 4.2 | 双远端无说明 | `origin`=Gitee、`github`=GitHub；无文档说明哪个是主 | 中 | 修复：README 与 docs 明确 |
| 4.3 | 命名四种写法 | cyClaw / cyclaw / cyclaw-vscode / cy-claw 混用 | 中 | 修复：命名规范写入定位文档 |
| 4.4 | 版本与提交历史脱节 | CHANGELOG 最后为 0.1.6（2026-07-22），其后 13 个提交未发布；本地无任何 tag | 高 | 修复：升 0.2.0 并补 CHANGELOG；**不打 tag** |

## 6. L5 验证与演进层

| # | 问题 | 证据 | 严重度 | 本轮处理 |
|---|---|---|---|---|
| 5.1 | 定位文档落后代码约 4 个月 | 定位文档 2026-07-19；之后新增 trace / retry / 双角色审查 / Fact revision | 高 | 修复：重写 v1.0 |
| 5.2 | 无公开路线图 | `docs/cyclaw-implementation-plan-v0.1.md` 是历史计划而非当前路线图 | 中 | 修复：新建 `docs/roadmap.md` |
| 5.3 | 无定位一致性检查机制 | README、插件描述、CHANGELOG 可各自漂移 | 中 | 修复：PLAN.md §9 十项检查表，Step 6 逐项打勾 |

---

## 7. 关键冲突裁决：自动写文档与 Auto 策略

### 裁决结论
**当前代码不存在自动写文档能力，也不存在 `auto` 运行时策略。**

### 证据链
| 证据 | 位置 | 说明 |
|---|---|---|
| `pub struct AutomationPolicy {}` | `crates/cyclaw-policy/src/lib.rs:203` | 空结构体，无任何可配置字段 |
| 无 `allow_auto_apply_docs` / `auto_apply_min_confidence` | 全仓 `crates/**` 检索 | 0 命中 |
| `set_runtime_strategy` 枚举仅 `observe/review/smart` | `crates/cyclaw-mcp/src/lib.rs:272` | 工具描述明确写「不会自动写入项目文档」 |
| 扩展策略仅 3 种 | `apps/vscode/src/extension.ts:950-952` | 观察 / 审阅 / 智能审阅，无自动文档 |
| 高级权限仅 3 项 | `apps/vscode/src/extension.ts:935-939` | 本地知识维护 / 文档写入 / 模型 API 与联网 |
| 无 `cyclaw policy enable-auto-docs` | 全仓 `crates/**` 检索 | CLI 不存在该子命令 |
| 写入受 `allow_docs_apply` 约束，默认 false | `crates/cyclaw-core/src/lib.rs:906,972`；`crates/cyclaw-policy/src/lib.rs:148,338` | 写入必须显式调用 `draft apply` / MCP `apply_document_patch` |
| `min_confidence` 属于草稿生成过滤 | `crates/cyclaw-core/src/lib.rs:261,286` | 不是自动写入阈值 |
| `auto_applied_patches` 是遗留字段 | `crates/cyclaw-core/src/lib.rs:159,1536,1555` | 仅初始化为 0，全仓无自增；不构成自动写入能力 |

### 需要修正的错误表述
| 位置 | 错误内容 | 处理 |
|---|---|---|
| `docs/cyclaw-agent-runtime-design-v0.1.md:199-216` | `allow_auto_apply_docs`、`auto_apply_min_confidence`、自动应用门槛 | 删除整节，改为「文档写入必须显式触发」 |
| `skills/cyclaw-project-knowledge/SKILL.md:26-31` | 第 4 种策略 `Auto` | 删除 Auto 条目 |
| `apps/vscode/README.md:19,75,80-95` | 四种运行策略、自动管理文档权限、`enable-auto-docs` 命令 | 改为三种策略与三项高级权限 |
| `README.md:63` | 「不会依据路径规则候选自动写入文档」 | 改为更准确的表述 |
| `SECURITY.md:23` | 「自动文档」由权限控制 | 改为「文档 Patch 应用」由权限控制 |

### 保留的正确表述
- `docs/cyclaw-agent-interview-drill-v0.1.md:14`：Observer 不自动改业务代码和项目文档，文档与 Fact 变更必须经受控 Patch 流程。

---

## 8. 本轮修复范围

修复：L1 全部、L2 全部、L3 全部、L4 全部、L5 全部，以及 §7 的冲突裁决。
未修复（明确超出边界）：产品逻辑、`AutomationPolicy` 遗留空结构体与 `auto_applied_patches` 遗留字段（需代码变更，本轮不动）、许可证内容、远端配置本身。
