# cyClaw 定位与文档体系优化执行方案（PLAN）

- 制定日期：2026-12-06
- 适用对象：cyClaw 仓库（`D:/Git/Job Search Preparation/cyClaw`）
- 当前版本：`0.1.6`（CHANGELOG 最后条目 2026-07-22），此后已有 13 个提交未发布
- 方案性质：**只做文档、定位、元数据与可验证证据；不改产品逻辑**
- 决策状态：已由项目负责人拍板（见 §1），执行者无需再询问，直接照做

---

## 1. 已拍板的决策基线

| 决策项 | 结论 |
|---|---|
| 目标优先级 | 开源产品为主，兼顾求职作品集 |
| 执行深度 | 六步全做（诊断 → 定位重写 → 文档架构 → 对外物料 → 证据度量 → 落地回归） |
| 主仓库 | **GitHub 为主**：`https://github.com/qinchuandawang/cyClaw`；Gitee 降级为镜像 |
| 文档处置 | **删除**多余、重复、有歧义、互相冲突以及多版本历史残留文档（先提取有效内容，再删除） |
| 本方案交付 | 只产出本 PLAN.md；由另一个窗口按本方案执行 |

---

## 2. 硬性边界（违反即视为执行失败）

1. **不改产品逻辑**：不动 `crates/**` 下的业务代码、不改 MCP 工具行为、不改 `.cyclaw/` 存储格式。
   - 唯一允许的代码触碰：①版本号字段；②`cargo fmt`/`cargo check` 引起的 `Cargo.lock` 刷新；③因删除文档导致测试失败时，**仅调整测试夹具中的字符串常量**，不得改判定逻辑。
2. **不改许可证**（保持 MIT）、不改 `CODE_OF_CONDUCT.md` 实质内容。
3. **不 push、不打 tag、不创建 Release**：`tag` 会触发 `.github/workflows/release.yml`。所有提交只在本地完成，最后把 push/tag 命令交给负责人手动执行。
4. **删除用 `git rm`**（保留 git 历史，可回溯），禁止 `rm` 绕过 git；删除前必须先完成「提取」并单独提交一次，便于回滚。
5. **不编造数据**：任何指标、对比结论、竞品特性必须来自代码实测或官方公开文档；无法验证的一律标注「未实测 / 以官方文档为准」。
6. **不引入新依赖**（文档与脚本除外，脚本不得新增第三方运行时依赖）。
7. 中文为默认语言；英文版仅在明确要求处提供（`README.en.md`）。

---

## 3. 已核实的事实清单（执行前不必重新调研，可直接采信）

### 3.1 仓库结构
- 13 个 crate：`cyclaw-agent / change-radar / cli / core / docs / events / knowledge / memory / mcp / model / policy / retrieval / scanner`
- `apps/vscode`（TS 插件，version 0.1.6）、`apps/idea`（Kotlin，Gradle，version 0.1.6）
- `skills/`：`cyclaw-project-knowledge`、`cyclaw-session-close`、`cyclaw-doc-audit`（各含 `SKILL.md` 与 `agents/openai.yaml`）
- `.github/workflows/{ci.yml,release.yml}`
- **不存在** `packages/`、`apps/desktop`（Tauri）、`apps/cli`（CLI 在 `crates/cyclaw-cli`）

### 3.2 远端与版本
- `origin` = `https://gitee.com/zhu-chengyuu/cy-claw.git`；`github` = `git@github.com:qinchuandawang/cyClaw.git`
- 本地**无任何 git tag**；`git status` 干净
- 0.1.6 之后的主要提交：observability + trace + retry + 双角色审查、session 级任务恢复、Observer 自治运行时、Fact Ledger patch 生命周期、Fact 乐观并发（fact revision）、执行包装器与成本控制

### 3.3 定位口径分裂（一句话定位有 5 个版本）
| 出处 | 表述 |
|---|---|
| `README.md:3` | 面向 Coding Agent 的项目记忆、事实治理与上下文控制层 |
| `docs/cyclaw-positioning-v0.1.md:9`（内容标 v0.4） | 面向 Coding Agent 与开发团队的独立项目知识观察器与治理器 |
| `docs/cyclaw-implementation-plan-v0.1.md:9` | AI Coding 时代的项目知识维护层 |
| `docs/cyclaw-tech-architecture-v0.1.md:629` | 项目知识的守门人 |
| `apps/vscode/package.json:4` | Coding Agent 的项目记忆、事实治理与上下文控制层 |

### 3.4 文档过期与幻觉
- `docs/cyclaw-implementation-plan-v0.1.md:953-964`「当前最应该先做什么」仍写「补齐 IDEA 插件构建验证」，与提交历史矛盾（相关工作已完成，且已推进到可观测性/可靠性）。
- `docs/cyclaw-tech-architecture-v0.1.md:245-292` 描述了不存在的 `packages/`、`apps/desktop`；且漏掉实际存在的 `cyclaw-memory`、`apps/idea`、`skills/`、Observer/trace/retry。
- `docs/cyclaw-tech-architecture-v0.1.md:1` 标题写 v0.2，`docs/cyclaw-positioning-v0.1.md:1` 标题写 v0.4，**文件名与内容版本不一致**。
- `docs/cyclaw-agent-interview-drill-v0.1.md:226` 存在**绝对本地路径链接**：`/D:/Git/Job%20Search%20Preparation/cyClaw/docs/cyclaw-positioning-v0.1.md:1`（换机器即失效）。
- `docs/changelog.md` 是兼容桩，正文只有一句「正式记录在根目录 CHANGELOG.md」。
- 根目录 `操作文档.md` 与 `README.md` 内容重叠，且混有开发态与使用态说明、本地绝对路径。

### 3.5 ⚠️ 代码与文档的硬冲突（必须按代码裁决）
**结论：当前代码不存在「自动写文档」能力，也不存在 `auto` 运行时策略。**

证据：
- `crates/cyclaw-policy/src/lib.rs:203` → `pub struct AutomationPolicy {}`（**空结构体**，无任何字段）
- 全仓 `crates/**` 无 `allow_auto_apply_docs`、无 `auto_apply_min_confidence`
- `crates/cyclaw-mcp/src/lib.rs:272` → `set_runtime_strategy` 的枚举**只有** `["observe","review","smart"]`，描述明确写「不会自动写入项目文档」
- 文档写入唯一入口受 `allow_docs_apply`（默认 `false`）约束：`crates/cyclaw-core/src/lib.rs:906`、`:972`；`crates/cyclaw-policy/src/lib.rs:148`、`:338`
- `min_confidence` 属于 `DraftOptions`（草稿生成过滤），**不是**自动写入阈值：`crates/cyclaw-core/src/lib.rs:261`、`:286`

因此以下四处表述**错误，必须修正**：
| 位置 | 错误表述 | 处置 |
|---|---|---|
| `docs/cyclaw-agent-runtime-design-v0.1.md:204-213` | `allow_auto_apply_docs=true` 允许自动生成并应用文档草稿；`automation.auto_apply_min_confidence` 默认 90 | 删除该段，改为「文档写入必须显式触发（`draft apply` / MCP `apply_document_patch`）且受 `allow_docs_apply` 约束」 |
| `skills/cyclaw-project-knowledge/SKILL.md:26-31` | 列出 Observe/Review/Smart/**Auto** 四种策略，Auto 描述为「由策略和置信度决定」 | 删除 Auto 条目，只保留 observe/review/smart，与 `set_runtime_strategy` 对齐 |
| `apps/vscode/README.md:85-87` | 「自动文档：调用模型并自动写入 `docs/`，属于高风险模式」，并给出置信度阈值建议 | 先核实扩展与 CLI 是否仍有该能力（`apps/vscode/src/**` 中检索 auto/自动文档）；若无，删除该段 |
| `README.md:63` | 「cyClaw 不会依据路径规则候选自动写入文档」 | 表述方向正确但不够准确，改为「cyClaw 不存在自动写入文档的路径；所有文档变更必须经 Patch 显式应用」 |

以下一处表述**正确，保留**（作为裁决基准）：
- `docs/cyclaw-agent-interview-drill-v0.1.md:14`「Observer 不自动改业务代码和项目文档；文档与 Fact 的变更必须经受控 Patch 流程」

### 3.6 元数据仍指向 Gitee（共 6 行，需全部改为 GitHub）
- `Cargo.toml:25` `repository`
- `Cargo.toml:26` `homepage`
- `apps/idea/src/main/resources/META-INF/plugin.xml:4` `vendor url`
- `apps/vscode/package.json:8` `homepage`
- `apps/vscode/package.json:11` `repository.url`
- `apps/vscode/package.json:14` `bugs.url`
- 另：`README.md:31` 的 `git clone` 地址

### 3.7 命名与品牌不一致
`cyClaw`（产品名）/ `cyclaw`（二进制、crate、命令）/ `cyclaw-vscode`（扩展 id）/ `cy-claw`（Gitee 仓库 slug）。需在 §5 统一规范并写进文档。

### 3.8 其它
- 缺少：竞品对比、ICP/非 ICP、公开 roadmap、英文 README、可复现基准（`scripts/evaluate-task-memory.ps1` 可作为种子）
- `gitee-two-factor.png` 位于仓库根目录，**未被 git 跟踪**且已被 `.gitignore`（`/gitee-two-factor.png`）忽略，属本地残留

---

## 4. 目标状态（执行完成后的仓库）

```text
cyClaw/
  README.md                     # 重排：价值 → 对比 → 5 分钟上手 → 能力 → 边界 → 路线图
  README.en.md                  # 英文版，顶部双向语言切换
  CHANGELOG.md                  # 新增 0.2.0 条目
  LICENSE / SECURITY.md / PRIVACY.md / SUPPORT.md / CONTRIBUTING.md / CODE_OF_CONDUCT.md
  docs/
    README.md                   # 文档入口与导航（新增）
    positioning.md              # 定位 v1.0（唯一口径来源）
    roadmap.md                  # 当前状态 + 下一步（真实）
    architecture.md             # 架构入口，与真实 crate 一致
    guide/
      quickstart.md             # 5 分钟上手（从 操作文档.md 提取）
      agent-setup.md            # Codex / Claude Code / Skills / Hooks 安装
      agent-integrations.md     # 原 cyclaw-agent-integrations-v0.1.md
      environment-setup.md      # 原 cyclaw-environment-setup-v0.1.md
      release.md                # 原 release-guide.md
    reference/
      knowledge-operations.md   # 原 cyclaw-knowledge-operations-v0.1.md
      dependencies.md           # 原 dependencies.md
      cli.md                    # CLI 命令速查（新增，可从 README 提取）
      mcp-tools.md              # MCP 工具与 resources 清单（新增）
      engineering.md            # 测试计划 + 风险控制 + fixture 要求（从 implementation-plan 提取）
    design/
      adr-001-rust-core.md      # 选型理由（从 tech-architecture 提取，≤80 行）
      agent-runtime.md          # 原 cyclaw-agent-runtime-design-v0.1.md（删自动写入段）
      observability.md          # 原 cyclaw-observability-v0.1.md
      reliability.md            # 原 cyclaw-reliability-v0.1.md
    portfolio/
      interview-drill.md        # 原 cyclaw-agent-interview-drill-v0.1.md（修链接）
    benchmarks.md               # 可复现基准结果（Step 5）
```

已删除（`git rm`，历史保留）：`docs/cyclaw-positioning-v0.1.md`、`docs/cyclaw-implementation-plan-v0.1.md`、`docs/cyclaw-tech-architecture-v0.1.md`、`docs/changelog.md`、`操作文档.md`。

---

## 5. 定位基线（必须照此统一口径；措辞可微调，但五处必须一致）

### 5.1 一句话定位（唯一版本）
> **cyClaw 是面向 Coding Agent 的本地项目记忆与知识治理层：任务开始前编译有来源、受预算的上下文，任务结束后把项目变化沉淀为可审计、可撤销的知识 Patch，防止项目文档随 AI 编码不断熵增。**

### 5.2 30 秒电梯陈述
> Codex、Claude Code 这类工具很会写代码，但记不住项目为什么这样写：跨会话的决策、踩过的坑、已经失效的约定会反复丢失，文档越追加越乱。cyClaw 在旁路持续观察文件、Git 和测试变化，把它们变成有证据的项目事实；任务开始时只给 Agent 最相关的上下文，任务结束时用可 diff、可撤销的 Patch 治理知识（新增/更新/合并/取代/删除），而不是再追加一段文档。数据默认留在项目本地 `.cyclaw/`，不联网也能用。

### 5.3 ICP（目标用户）
- 长期维护多模块项目、频繁使用 Codex / Claude Code / Cursor 的**个人开发者与小团队**
- 已经有 `docs/`、`CLAUDE.md`、`AGENTS.md`，但内容与代码漂移、重复、过期
- 经历过「同一个坑被 AI 重复踩」「文档越写越多没人看」
- 愿意用 CLI / MCP / 编辑器插件，不要求开箱即用 GUI

### 5.4 非 ICP（明确不服务）
- 一次性脚本、demo、比赛项目
- 需要云端同步、团队权限、多人实时协作 SaaS 的场景（当前阶段不做）
- 希望 AI 自动改业务代码或自动重写文档的用户
- 需要零配置图形界面的非技术用户

### 5.5 三个差异化（每条必须能对应到代码/文档证据）
| 差异化 | 内涵 | 证据锚点 |
|---|---|---|
| 本地优先、默认不联网 | 知识、索引、事件、trace 全部在项目 `.cyclaw/`；模型调用与联网需显式授权 | `PRIVACY.md`、`crates/cyclaw-policy` |
| 可审计、可撤销的写入 | 一切文档/Fact 变更都是 Patch + 事件 + 指纹校验，可 preview/apply/revert | `crates/cyclaw-core` apply/revert、`docs/reference/knowledge-operations.md` |
| 跨 Agent 事实一致 | 通过 stdio MCP + Skills 让 Codex / Claude Code / Cursor / VS Code / IDEA 共用同一份项目事实 | `crates/cyclaw-mcp`、`skills/`、`apps/` |

### 5.6 反定位（明确不做什么）
- 不改业务源码（只写 `docs/` 与 `.cyclaw/`，且受权限与路径策略约束）
- 不做第二个通用 Coding Agent，不做代码生成
- **不存在自动写入文档的路径**（无 `auto` 策略、无 `allow_auto_apply_docs`）
- 当前阶段不做云端同步、团队协作、插件市场、桌面客户端

### 5.7 术语与命名规范
| 规范项 | 统一写法 |
|---|---|
| 产品名 | `cyClaw`（句首/标题可用 CyClaw，正文一律 cyClaw） |
| 二进制 / 命令 / crate / 配置目录 | `cyclaw`、`cyclaw-*`、`.cyclaw/`（保持现状，不改） |
| VS Code 扩展 id | `cyclaw-vscode`（保持现状，不改） |
| GitHub 仓库 | `qinchuandawang/cyClaw`（主） |
| Gitee 仓库 | `zhu-chengyuu/cy-claw`（镜像，slug 不改） |
| hero 概念 | **项目记忆治理**（Project Memory Governance） |
| 支撑概念 | Fact Ledger、上下文编译、Observer、Patch 生命周期、知识治理五操作 |
| 运行时策略 | 仅 `observe` / `review` / `smart`（**禁止再出现 auto**） |

### 5.8 指标（必须能被 Step 5 测量或明确标注未测量）
1. 上下文 token 压缩比（编译后上下文 token / 全量相关文档 token）
2. 同一问题被重复探索的次数（跨会话）
3. 发现的冲突 / 失效 / 重复知识数量
4. Patch 接受率（applied / generated）
5. 新会话恢复项目上下文的耗时

---

## 6. 文档处置清单（逐条执行，先提取后删除）

> 规则：**提取 → 单独提交 → `git rm` → 修链接 → 验证**。若某文档「唯一有效内容」无法证明价值，直接删除，不必强行提取。

| # | 当前路径 | 动作 | 目标路径 | 理由与提取要求 |
|---|---|---|---|---|
| 1 | `docs/cyclaw-positioning-v0.1.md` | 提取后删除 | `docs/positioning.md` | 文件名 v0.1 / 内容 v0.4 冲突；被新定位取代。**必须保留**：五种知识治理操作表、四类记忆模型、上下文编译要求、产品指标（§9） |
| 2 | `docs/cyclaw-implementation-plan-v0.1.md` | 提取后删除 | `docs/roadmap.md` + `docs/reference/engineering.md` | 第 20 节「下一步」与提交历史矛盾；阶段状态大面积过期。**必须保留**：测试计划（§16）、风险与控制（§17）、fixture 要求（§16.2）、当前真实状态（改写为 roadmap） |
| 3 | `docs/cyclaw-tech-architecture-v0.1.md` | 提取后删除 | `docs/design/adr-001-rust-core.md` | 描述不存在的 `packages/`、`apps/desktop`；漏 `cyclaw-memory`/`apps/idea`/`skills/`；已被 `docs/architecture.md` 取代。**只保留**：为什么 Rust core（§4 语言对比结论 + §8/§9 取舍），压缩到 ≤80 行 |
| 4 | `docs/changelog.md` | 直接删除 | — | 兼容桩，与根 `CHANGELOG.md` 重复。代码中仅以**字符串**出现（`crates/cyclaw-change-radar/src/lib.rs:405,445`、`crates/cyclaw-knowledge/src/lib.rs:314`），删文件不影响编译；删后必须 `cargo test` 验证 |
| 5 | `操作文档.md` | 提取后删除 | `docs/guide/quickstart.md` + `docs/guide/agent-setup.md` + `apps/vscode/README.md` | 与 README 重叠；开发态/使用态混杂；含本地绝对路径。**必须保留**：VSIX 打包步骤、插件配置项（`cyclaw.useCargoRun` / `cyclaw.command` / `cyclaw.autoWatch` / `cyclaw.watchDebounceMilliseconds`）、Skills 与 Git Hook 安装、五种治理操作 CLI 示例 |
| 6 | `docs/cyclaw-agent-integrations-v0.1.md` | 改名移动 | `docs/guide/agent-integrations.md` | 去版本后缀 |
| 7 | `docs/cyclaw-environment-setup-v0.1.md` | 改名移动 | `docs/guide/environment-setup.md` | 去版本后缀 |
| 8 | `docs/cyclaw-knowledge-operations-v0.1.md` | 改名移动 | `docs/reference/knowledge-operations.md` | 去版本后缀；核对 `allow_docs_apply` 表述与代码一致 |
| 9 | `docs/cyclaw-agent-runtime-design-v0.1.md` | 改名移动 + 删段 | `docs/design/agent-runtime.md` | **删除 204-213 行**（`allow_auto_apply_docs` / `auto_apply_min_confidence` 已不存在，见 §3.5） |
| 10 | `docs/cyclaw-observability-v0.1.md` | 改名移动 | `docs/design/observability.md` | — |
| 11 | `docs/cyclaw-reliability-v0.1.md` | 改名移动 | `docs/design/reliability.md` | — |
| 12 | `docs/cyclaw-agent-interview-drill-v0.1.md` | 改名移动 + 修链接 | `docs/portfolio/interview-drill.md` | 求职资产，非产品文档。**必须修**：第 226 行绝对路径链接 → 相对链接指向 `../positioning.md`；保留其「Observer 不自动写文档」的正确结论 |
| 13 | `docs/dependencies.md` | 改名移动 | `docs/reference/dependencies.md` | — |
| 14 | `docs/release-guide.md` | 改名移动 | `docs/guide/release.md` | — |
| 15 | `docs/architecture.md` | 保留并更新 | `docs/architecture.md` | 作为架构入口：补 `cyclaw-memory`、Observer/trace/retry、`apps/idea`、`skills/`；修掉指向被删/改名文档的链接（第 47 行） |
| 16 | `skills/cyclaw-project-knowledge/SKILL.md` | 修正内容 | 同路径 | 删除 `Auto` 策略条目（第 26-31 行），与 `set_runtime_strategy` 的 `observe/review/smart` 对齐 |
| 17 | `apps/vscode/README.md` | 核实并修正 | 同路径 | 第 85-87 行「自动文档模式」：先在 `apps/vscode/src/**` 与 CLI 中核实是否仍存在；不存在则删除 |
| 18 | `gitee-two-factor.png` | 本地删除（可选） | — | 未跟踪 + 已忽略的本地残留 |
| 19 | — | 新增 | `docs/README.md` | 文档导航入口（四类目录 + 阅读顺序 + 「哪份是权威」） |
| 20 | — | 新增 | `docs/reference/cli.md`、`docs/reference/mcp-tools.md` | 从 README 与代码提取，避免 README 过长 |

---

## 7. 分步执行（每步含验收标准，必须逐步通过）

### Step 1 · 定位诊断报告
- 产出：`docs/positioning-audit-2026-12.md`（**保留为历史记录**，不删除）
- 内容：五层问题清单（定位 / 叙事证据 / 文档架构 / 仓库元数据 / 验证演进），每条含严重度、证据路径+行号、建议动作、是否本轮修复
- 直接复用本 PLAN §3 的事实，不必重新调研；补充执行中新发现的问题
- **验收**：报告中每条问题都能在仓库里找到对应文件与行号

### Step 2 · 定位重写 v1.0
- 产出：`docs/positioning.md`（结构见附录 A）
- 必须包含：§5 的全部内容 + 五种治理操作表 + 四类记忆 + 上下文编译要求 + 竞品对比矩阵（附录 B）+ 指标与验证方式 + 术语表 + 「本文档是唯一定位口径来源」声明
- **验收**：`README.md` 首屏、`apps/vscode/package.json` description、`apps/idea` plugin.xml description、`CHANGELOG.md`/Release Notes 四处表述与 §5.1 完全一致（用 §9 检查表逐项打勾）

### Step 3 · 文档信息架构重构
- 按 §6 清单执行；建立 `docs/{guide,reference,design,portfolio}/`
- 提取内容时保留原文事实，只做重组与去重，**不得改变技术结论**
- 全仓断链修复：检索所有指向被删/改名文件的链接（`README.md`、`docs/architecture.md:47`、`docs/portfolio/interview-drill.md:226`、`操作文档.md`、`apps/*/README.md`、`scripts/**`）
- **验收**：
  - `docs/` 下不再出现「描述不存在模块」和「下一步已完成」的矛盾
  - 全仓无失效相对链接（用 `grep -rn "](\.\?/" docs README.md apps/*/README.md` + 人工核对，或写一次性脚本检查链接目标是否存在）
  - 所有保留文档顶部有统一状态头：`状态：现行 / 归档`、`最后核对：2026-12-06`

### Step 4 · 对外物料与仓库元数据
- `README.md` 重排为：定位一句话 → 解决什么问题（3 条痛点）→ 与替代方案对比表 → 5 分钟快速开始 → 能力清单 → 安全与边界 → 路线图 → 文档导航 → 贡献/许可
- 新增 `README.en.md`，两份顶部互相链接（`[中文](README.md) | [English](README.en.md)`）
- 元数据改为 GitHub（§3.6 的 6 行 + README clone 地址）；README 与 `docs/README.md` 明确「GitHub 为主仓库，Gitee 为镜像」
- 品牌命名按 §5.7 统一；Gitee slug `cy-claw` 保持不变，仅在文档中说明
- 版本：`0.1.6` → **`0.2.0`**
  - 需同步：`Cargo.toml:20`、`apps/vscode/package.json:5`、`apps/idea/build.gradle.kts:8`
  - `CHANGELOG.md` 新增 `[0.2.0] - 2026-12-06` 条目，分「新增 / 变更 / 修复 / 文档 / 已知限制」，如实描述 0.1.6 之后的提交与本次文档重构
  - 执行 `cargo check` 刷新 `Cargo.lock`
  - **不要打 tag、不要 push**
- **验收**：从 GitHub 首页进入，30 秒内能回答「是什么 / 为什么用 / 怎么装」；六处元数据均指向 GitHub

### Step 5 · 证据与度量
- 目标：把「减少熵增 / 上下文编译」从主张变成可复现证据
- 以 `scripts/evaluate-task-memory.ps1` 为种子，扩展为一个**可重复执行的基准脚本**（不新增第三方依赖），在 `fixtures/` 上运行，输出 `docs/benchmarks.md`
- 必须测量的指标见 §5.8；每个数字必须附「复现命令 + 运行环境（OS / Rust 版本 / fixture 名称）」
- 无法可靠测量的指标，写「未测量（原因）」，**严禁估算或编造**
- `docs/benchmarks.md` 顶部写明「样本为仓库自带 fixtures，非生产项目，结论仅作数量级参考」
- **验收**：README 中出现的每个数字都能用文档里的一条命令复现

### Step 6 · 落地清单与回归检查
- 产出：改动文件清单（新增 / 修改 / 删除 / 改名）+ 关键 diff 摘要 + 未决问题
- 执行回归：
  - `cargo test`（必须全绿）
  - `cargo clippy --all-targets`（若仓库已有该配置；无则跳过并说明）
  - `apps/vscode`：`pnpm install && pnpm run check && pnpm run compile`
  - `apps/idea`：仅在 Gradle 可用时执行 `gradlew.bat buildPlugin`，否则记录跳过原因
  - 断链检查、定位一致性检查表（§9）
- 本地提交：按 Step 分 6 个 commit，message 用中文 Conventional Commits（`docs:` / `chore:` / `feat(docs):`）
- **验收**：给出 `git log --oneline -8`、`git status` 干净、并附上「push 与 tag 命令」（不执行）

---

## 8. 冲突裁决表（执行时遇到分歧以此为准）

| 冲突 | 裁决 |
|---|---|
| 「是否支持自动写文档」 | **不支持**。代码为准：`AutomationPolicy` 为空结构体；`set_runtime_strategy` 仅 observe/review/smart 且描述声明不会自动写入文档；写入受 `allow_docs_apply`（默认 false）约束 |
| 「Auto 策略是否存在」 | **不存在**，从 SKILL.md 与所有文档中删除 |
| 定位以哪份为准 | 新 `docs/positioning.md` 为唯一口径；旧 positioning / implementation-plan / tech-architecture 提取后删除 |
| 架构以哪份为准 | `docs/architecture.md`（更新后）；`tech-architecture` 只留 ADR |
| 变更记录以哪份为准 | 根 `CHANGELOG.md`；`docs/changelog.md` 删除 |
| 上手说明以哪份为准 | `docs/guide/quickstart.md` + `docs/guide/agent-setup.md`；`操作文档.md` 删除 |
| 主仓库 | GitHub；Gitee 为镜像 |
| 版本号 | 0.2.0（0.1.6 之后有 13 个未发布提交，含新 MCP 工具与存储格式演进） |
| 面试稿是否保留 | 保留，移到 `docs/portfolio/`，并修掉绝对路径链接 |

---

## 9. 定位一致性检查表（Step 6 必须逐项打勾）

| # | 检查项 | 位置 | 通过标准 |
|---|---|---|---|
| 1 | 一句话定位一致 | `README.md` 首屏 / `docs/positioning.md` §1 / `apps/vscode/package.json` description / `apps/idea` plugin.xml description / `CHANGELOG.md` 0.2.0 摘要 | 五处语义一致，无「观察器」「守门人」「维护层」等旧表述 |
| 2 | 策略枚举一致 | `skills/*/SKILL.md` / `docs/design/agent-runtime.md` / `docs/positioning.md` | 只出现 observe / review / smart |
| 3 | 无自动写入表述 | 全仓 `*.md` 检索 `自动写入`、`auto_apply`、`allow_auto_apply_docs`、`Auto` 策略 | 仅在「明确不存在」语境出现 |
| 4 | 仓库链接一致 | `Cargo.toml` / `package.json` / `plugin.xml` / `README.md` / `docs/**` | 全部指向 GitHub；Gitee 仅在「镜像」语境出现 |
| 5 | 版本号一致 | `Cargo.toml` / `apps/vscode/package.json` / `apps/idea/build.gradle.kts` / `CHANGELOG.md` | 均为 0.2.0 |
| 6 | 无失效链接 | 全仓相对链接 | 目标文件均存在 |
| 7 | 无幽灵模块 | 全仓 `*.md` 检索 `packages/`、`apps/desktop`、`Tauri` | 仅在 ADR 的「未采用/后置」语境出现 |
| 8 | 命名一致 | 全仓 | 产品名 cyClaw；代码标识 cyclaw；无第四种写法 |
| 9 | 指标可复现 | `README.md` / `docs/benchmarks.md` | 每个数字附复现命令 |
| 10 | 无绝对本地路径 | 全仓 `*.md` | 不出现 `D:/`、`/D:/Git`、`C:\Users` 等 |

---

## 10. 交付物清单（执行完成后必须存在）

1. `docs/positioning-audit-2026-12.md`
2. `docs/positioning.md`
3. `docs/roadmap.md`
4. `docs/README.md`
5. `docs/architecture.md`（更新）
6. `docs/guide/{quickstart,agent-setup,agent-integrations,environment-setup,release}.md`
7. `docs/reference/{knowledge-operations,dependencies,cli,mcp-tools,engineering}.md`
8. `docs/design/{adr-001-rust-core,agent-runtime,observability,reliability}.md`
9. `docs/portfolio/interview-drill.md`
10. `docs/benchmarks.md`
11. `README.md`（重排）+ `README.en.md`
12. `CHANGELOG.md`（0.2.0 条目）
13. 元数据 6 处 + README clone 地址已指向 GitHub
14. `skills/cyclaw-project-knowledge/SKILL.md` 已删 Auto
15. `apps/vscode/README.md` 已核实/修正自动文档段
16. 6 个本地 commit；未 push、未 tag

---

## 11. 汇报格式（执行窗口必须按此输出）

```text
## 完成情况
- Step 1..6：完成 / 部分完成（原因）

## 改动清单
- 新增：<路径列表>
- 修改：<路径列表>
- 删除：<路径列表>
- 改名：<旧 → 新>

## 验证结果
- cargo test：通过 / 失败（摘要）
- pnpm check & compile：通过 / 失败
- gradle buildPlugin：通过 / 跳过（原因）
- 断链检查：通过 / 剩余问题
- 定位一致性检查表：10/10 或列出未通过项

## 未决问题（需要负责人决策）
- ...

## 待负责人手动执行（我没有执行）
git push github main
git tag v0.2.0 && git push github v0.2.0
```

---

## 附录 A · `docs/positioning.md` 骨架

```markdown
# cyClaw 产品定位 v1.0

> 本文档是 cyClaw 定位的唯一口径来源。README、插件描述、Release Notes 必须与本文一致。

## 1. 一句话定位
## 2. 30 秒电梯陈述
## 3. 目标用户（ICP）
## 4. 明确不服务的用户（非 ICP）
## 5. 解决的核心问题（含三条痛点）
## 6. 三个差异化（附证据锚点）
## 7. 反定位：我们不做什么
## 8. 与替代方案的对比（见附录 B）
## 9. 五种知识治理操作
## 10. 四类项目记忆
## 11. 上下文编译原则
## 12. 运行时策略（observe / review / smart）
## 13. 安全与权限边界
## 14. 指标与验证方式
## 15. 术语表
## 16. 变更记录
```

## 附录 B · 竞品对比矩阵骨架（必须基于公开文档，未实测需标注）

| 维度 | cyClaw | CLAUDE.md / AGENTS.md | Cursor Rules | 云端记忆服务（如 Mem0 类） | repo-map 类上下文工具 |
|---|---|---|---|---|---|
| 数据位置 | 项目本地 `.cyclaw/` | 仓库内 Markdown | 仓库/编辑器内 | 云端 | 本地 |
| 是否自动写文档 | 否（Patch 显式应用） | 需人工/Agent 手动维护 | 手动 | 视产品而定 | 不适用 |
| 知识治理（合并/取代/删除） | 五操作一等能力 | 无 | 无 | 部分有 | 无 |
| 证据与可审计 | Fact 证据 + 事件 + 可撤销 | 无 | 无 | 视产品而定 | 无 |
| 跨 Agent 复用 | MCP + Skills，跨工具 | 需各工具分别配置 | 绑定编辑器 | 视产品而定 | 视工具而定 |
| 联网依赖 | 默认不联网 | 不需要 | 不需要 | 需要 | 不需要 |

> 填写要求：每一格要么给出官方文档依据，要么标注「未实测 / 以官方文档为准」。禁止臆测竞品能力。

## 附录 C · `README.md` 新结构骨架

```markdown
[中文](README.md) | [English](README.en.md)

# cyClaw
> 一句话定位（与 docs/positioning.md §1 完全一致）

## 解决什么问题
## 与替代方案的对比
## 5 分钟快速开始
## 能力清单
## 安全与边界
## 路线图
## 文档导航
## 贡献与许可
```

## 附录 D · 基准指标定义（Step 5 用）

| 指标 | 定义 | 采集方式 |
|---|---|---|
| 上下文 token 压缩比 | 编译后上下文 token ÷ 相关文档全量 token | `cyclaw task context --budget-tokens N` 与全量拼接对比 |
| 重复探索次数 | 同一问题在不同会话被重复检索/提问的次数 | 固定脚本在 fixtures 上跑多轮任务 |
| 冲突/失效/重复发现数 | 对账报告中的 duplicate / conflict / stale 条数 | `cyclaw task reconcile` 输出 |
| Patch 接受率 | applied ÷ generated | `.cyclaw/doc-patches/` 状态统计 |
| 新会话恢复耗时 | 从会话开始到拿到可用上下文的时间 | 脚本计时（含/不含模型调用分别记录） |
