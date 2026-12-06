# cyClaw 产品优化执行方案（PLAN v2）

- 制定日期：2026-12-06
- 适用对象：cyClaw 仓库 `D:/Git/Job Search Preparation/cyClaw`，当前 HEAD `a9c7983`，工作区干净
- 当前版本：`0.2.0`（已写入 Cargo.toml / 两个插件 / CHANGELOG，但**本地 0 个 tag、GitHub 无 Release**）
- 方案性质：**产品与工程优化**。上一轮（`docs/positioning-audit-2026-12.md`）解决的是「定位与文档口径」，本轮解决的是「产品可安装性、对外一致性、工程护栏、可信证据」
- 与上一轮关系：上一轮 PLAN.md 已执行完毕并归档于 git 历史（提交 `a9c7983`），本文件**取代**它；执行时以本文件为唯一依据
- 决策状态：**已确认并执行完毕（2026-12-06）**。负责人确认：①先不发布 v0.2.0；②六步全做。下方执行提示词作为历史记录保留。
- 执行结果：5 个本地 commit（`28c830d` → `cddcf92`），Step 1–6 全部完成；未 push、未 tag、未建 Release。详见文末「执行结果」。

---

## 1. 建议决策基线（待确认）

| 决策项 | 建议结论 | 理由 |
|---|---|---|
| 本轮目标 | 让产品「可被外部用户真正装上并跑通」，并补齐工程护栏 | 上一轮已完成定位统一；当前最大风险是**装不上**与**安全表述不实** |
| 是否发布 v0.2.0 | **建议先不发**。先修完 §4 的 P0，再一次性发 `v0.2.0` | 当前发布物只有 Windows x64 VSIX；发布一个「装不上」的版本会消耗首次印象 |
| 主仓库 | GitHub 为主，Gitee 为镜像（沿用上一轮结论） | 已落地，本轮只需清理残留指向 Gitee 的支持/安全渠道 |
| 改动范围 | 允许改 `crates/**`（本轮与上一轮不同），但仅限**明确列出的修复项** | §4 中 P0-2、P0-3、P1-1 必须改代码才能修 |
| 执行方式 | 由另一个窗口按本方案执行；每步单独 commit；**不 push、不打 tag** | tag 会触发 `release.yml` |

---

## 2. 硬性边界（违反即视为执行失败）

1. **不改变产品语义**：不得修改知识治理五操作、Fact Ledger 语义、上下文编译算法、`.cyclaw/` 存储格式与已有文件命名。
2. **不新增功能**：本轮是修复与护栏，不做新特性。新能力一律进 `docs/roadmap.md` 的 P2/P3。
3. **不引入新运行时依赖**。允许新增仅开发期/CI 使用的工具（须在方案执行记录中说明）。
4. **不改许可证**（保持 MIT）。
5. **不 push、不打 tag、不创建 Release、不在网页端改仓库设置**。所有需手动操作的项，最后统一列出交给负责人。
6. **不编造数据**：任何指标必须实测并附复现命令；无法验证的一律标注「未实测」。
7. **删除一律用 `git rm`**；删除前必须先把有效内容提取并单独提交。
8. 每步完成后 `cargo test --workspace` 必须全绿；涉及前端时 `pnpm run check && pnpm run compile` 必须通过。
9. 中文为默认语言；不改 `README.en.md` 的结构，只同步其事实。

---

## 3. 已核实的事实清单（执行前不必重新调研，可直接采信）

### 3.1 代码与规模
- 13 个 crate，Rust 源码合计约 **1.9 万行**；最大文件：`cyclaw-memory/src/lib.rs` 4142 行、`cyclaw-cli/src/main.rs` 2966 行、`cyclaw-core/src/lib.rs` 2517 行、`cyclaw-mcp/src/lib.rs` 2028 行。
- 测试标记 **109 个**；分布极不均：`cyclaw-memory` 32、`cyclaw-core` 12、`cyclaw-mcp` 10，其余 crate 2–8 个。
- 集成测试只有 2 处：`crates/cyclaw-cli/tests/fact_cli.rs`（175 行）、`crates/cyclaw-change-radar/tests/api_route_detection.rs`（**8 行**）。
- 生产代码（`#[cfg(test)]` 之前）`unwrap` **10 处**、`expect` **14 处**——整体可控，不是本轮重点。
- `apps/vscode`：TypeScript，`strict: true`，**无 ESLint、无任何测试**；`apps/idea`：5 个 Kotlin 文件，**无任何测试**。

### 3.2 工具链与版本（存在不一致）
- `Cargo.toml:21` `edition = "2024"`，`Cargo.toml:24` `rust-version = "1.85"`。
- CI 与 Release 均固定 `dtolnay/rust-toolchain@1.96.0`（`ci.yml:22`、`release.yml:38,61`）。
- **仓库没有 `rust-toolchain.toml`**，也没有 `.cargo/config.toml`、`clippy.toml`、`deny.toml`。
- 后果：本地开发者与 CI 的 Rust 版本不受约束；`rust-version = 1.85` 这一 MSRV 声明**从未被验证**（edition 2024 需 1.85+，但依赖实际 MSRV 可能更高）。

### 3.3 MCP 工具：文档遗漏 1 个工具（已精确定位）
- `crates/cyclaw-mcp/src/lib.rs` 的 `tools()` 实际注册 **51 个工具**（46 个字面量 + 5 个由 `fact_operation_tool()` 在 `lib.rs:266-270` 生成：`create_fact` / `update_fact` / `merge_facts` / `supersede_fact` / `delete_fact`）。
- `docs/reference/mcp-tools.md` 覆盖 **50 个**，**唯一遗漏 `list_tasks`**（`lib.rs:285`，「读取最近项目任务记录」，limit 1–100）。
- 文档第 8 节「Resources」与 `list_resources()`（`lib.rs:1379-1428`）**一致**，无需修改：2 个固定资源（`.cyclaw/project.md`、`.cyclaw/knowledge-inbox.jsonl`）+ 5 个目录扫描（`doc-patches` / `docs` / `memory` / `tasks` / `reconciliation`）。
- 文档第 7 节「不存在 `auto` 策略」的表述**正确**，保留。
- 结论：这是一个**单点遗漏**，不是系统性不一致。修复成本极低，但必须用脚本核对以防再次漂移。

### 3.4 安全表述与代码不一致（硬缺陷，最高优先级）
- `SECURITY.md:23` 写「cyClaw 不提供自动写文档或 **Shell 自动化能力**」；`SECURITY.md:24` 写「MCP 不提供任意 Shell 或任意文件写入接口」；`README.md:93` 写「不提供任意 Shell 能力」；`docs/positioning.md:150` 写「不运行任意 Shell」。
- 事实：`crates/cyclaw-cli/src/main.rs:84-105` 定义 `Exec` 子命令，`main.rs:1008` 直接 `Command::new(executable).args(&command[1..]).spawn()`，**可执行任意可执行文件**，仅记录退出码与 trace，**没有任何白名单、权限开关或 `policy` 校验**。
- 精确结论：
  - 「**MCP 不提供任意 Shell**」——**成立**。`tools()` 中无任何执行外部命令的工具，`record_execution_event` 只接收已发生的结果摘要。
  - 「**cyClaw 不提供 Shell 自动化能力 / 不提供任意 Shell 能力**」——**不成立**。CLI 的 `exec` 就是任意命令执行入口，且不受 `policy` 约束（`cyclaw-policy` 仅管控 `allow_model_call` / `allow_network` / `allow_docs_apply` 三项，见 `cyclaw-policy/src/lib.rs:248`）。
- `docs/reference/cli.md:14` 已如实记录 `cyclaw exec`，因此这是**跨文档口径冲突**，不是文档遗漏。

### 3.5 发布与 CI 缺口（硬缺陷）
- **本地 0 个 tag，GitHub 无 Release**；但 `README.md:9` 与 `docs/guide/quickstart.md:4` 已宣称版本 `0.2.0` 且「或使用已发布的 `cyclaw` 二进制」——**当前无任何已发布二进制可下载**。
- `release.yml` 的 CLI 矩阵产出 4 个平台产物（windows-x64 / linux-x64 / macos-x64 / macos-arm64），但 **VSIX 只打包 Windows x64**（`release.yml:56-77`，job 名即 `VS Code VSIX (Windows x64)`），与 `docs/roadmap.md:22` 的已知限制一致。
- `release.yml` 的 `workflow_dispatch` 提供了 `tag` 输入（`release.yml:6-12`），但**三个 job 的 `actions/checkout@v4` 都没有 `ref:`**——手动触发时构建的是**默认分支 HEAD**，不是指定 tag；`publish` job 却用 `inputs.tag` 创建 Release（`release.yml:112`）。这是**会产出错误发布物的真实缺陷**。
- `release.yml` 的 `vscode` job 中，`actions/setup-node@v4`（带 `cache: pnpm`）排在 `pnpm/action-setup@v4` **之前**（`release.yml:62-69`）；而 `ci.yml:39-41` 明确注释「pnpm 必须先于 setup-node 安装」。**同一仓库两处顺序相反，release 的 vscode job 存在缓存步骤失败风险**。
- **CI 不在 tag 上运行**（`ci.yml:4-7` 只监听 `push`/`pull_request` 到 main/master），且 `release.yml` 不依赖 CI、不跑测试——**发布流程可以绕过全部测试**。
- 仓库有 9 个验证脚本（`scripts/smoke-cli.ps1`、`test-observer-e2e.ps1`、`verify-plugins.ps1`、`verify-codex-mcp.ps1` 等），**没有任何一个接入 CI**。
- `.github/dependabot.yml` 覆盖 cargo/npm/gradle/actions，**但 CI 无 `cargo audit` / `cargo deny`**（无 `deny.toml`），依赖漏洞仅靠 Dependabot 提示。
- `apps/vscode/` 下**残留 7 个历史 VSIX**（`cyclaw-vscode-0.1.0.vsix` … `0.1.6.vsix`），未被 `.gitignore` 的 `*.vsix` 覆盖？——已核实：`*.vsix` **在** `.gitignore` 中，故未被跟踪，但**仍留在工作目录**，会干扰打包与目录扫描。

### 3.6 对外渠道残留指向 Gitee（上一轮遗漏）
- `SECURITY.md:9`：安全漏洞「请先通过 **Gitee 私信**联系仓库维护者」。
- `SUPPORT.md:3-4`：使用问题走 **Gitee Issues**，代码贡献走 **Gitee Pull Request**。
- 与「GitHub 为主仓库」直接冲突。`docs/guide/release.md:26` 已提到应启用 GitHub Private Vulnerability Reporting，但 `SECURITY.md` 未同步。
- 影响：安全报告渠道指向镜像站，可能导致报告漏看；这是**对外可信度问题**，不只是链接问题。

### 3.7 基准证据仍不可用作主张
- `docs/benchmarks.md` 实测：跨会话决策/失败方案召回 `true`；上下文 **52 token**（预算 1000 与 16000 结果相同）；压缩比 **1.0**；恢复 144 ms（单次）。
- 报告已诚实标注「不能据此得出压缩收益结论」，**这一点做得好，不要改口径**。
- `docs/positioning.md:154-164` 定义了 5 项指标，其中「重复探索次数」「Patch 接受率」明确未测量。
- 结论：本轮**不需要**扩充基准（上一轮已建），但需要把「未测量」状态在 README 层面显式化，避免被误读为已验证。

### 3.8 其他已确认事实
- `fixtures/` 4 个夹具（java-spring 1 文件、node-api 3、python-fastapi 2、rust-cli 2）**都是极小骨架**，不足以支撑扫描/变更雷达的回归。
- `apps/idea` 的 CI 只跑 `compileKotlin`（`ci.yml:66`），不跑 `buildPlugin`；`release.yml:90` 才跑 `buildPlugin`。
- `docs/roadmap.md:34` 引用了「`PLAN.md` §9」作为口径一致性验收标准——该引用在上一轮 PLAN 被取代后**已失效**。
- 仓库根目录 `gitee-two-factor.png` 已被 `.gitignore` 忽略但仍存在于工作目录。

---

## 4. 问题清单与处置（按优先级）

> 严重度：**S0** = 对外承诺不实或会产出错误产物；**S1** = 明显损害可用性/可信度；**S2** = 工程护栏缺失；**S3** = 整洁度。

| # | 问题 | 证据 | 严重度 | 处置 |
|---|---|---|---|---|
| P0-1 | 安全表述不实：「不提供任意 Shell 能力」与 CLI `exec` 冲突 | `SECURITY.md:23-24`、`README.md:93`、`docs/positioning.md:150` vs `crates/cyclaw-cli/src/main.rs:84-105,1008` | **S0** | 统一口径为「**MCP 不提供任意 Shell 或任意文件写入；CLI 的 `exec` 是用户显式调用的命令包装器，仅记录执行结果，不受 policy 约束**」。改 4 处文档，**不改代码**（保持 `exec` 现有行为） |
| P0-2 | `release.yml` 手动触发时 checkout 未指定 `ref`，会构建错误 commit 并发布到指定 tag | `release.yml:6-12,37,60,83,112` | **S0** | 三个 job 的 `checkout` 加 `ref: ${{ inputs.tag \|\| github.ref }}`；`publish` job 同样加 `ref` |
| P0-3 | `release.yml` 的 vscode job 中 `setup-node` 早于 `pnpm/action-setup`，与 `ci.yml:39-41` 的注释相悖 | `release.yml:62-69` | **S0** | 调换顺序，与 `ci.yml` 一致；或在 `setup-node` 去掉 `cache: pnpm` |
| P0-4 | 对外宣称 `0.2.0` 且「可使用已发布二进制」，但 0 tag / 0 Release | `README.md:9`、`docs/guide/quickstart.md:4`、`git tag` 为空 | **S0** | 二选一：①本轮不发布 → 把「已发布的二进制」改为「需从源码构建」，并在 README 明确「暂无 Release」；②发布 → 先完成 P0-2/P0-3 再由负责人手动 tag。**建议①** |
| P0-5 | 安全与支持渠道仍指向 Gitee | `SECURITY.md:9`、`SUPPORT.md:3-4` | **S0** | 改为 GitHub：安全走 Private Vulnerability Reporting（需负责人先在网页端启用，方案中标注为待手动项），Issue/PR 走 GitHub；Gitee 保留为镜像说明 |
| P1-1 | MCP 工具文档遗漏 `list_tasks`（51 个工具中覆盖 50 个） | `docs/reference/mcp-tools.md` vs `crates/cyclaw-mcp/src/lib.rs:285` | **S2** | 在「任务记忆与上下文」一节补 `list_tasks`；并用脚本核对（见 §5 Step 3）确保集合完全一致。Resources 与 `auto` 策略表述已核实正确，**不要改** |
| P1-2 | 发布流程可绕过测试：CI 不跑 tag、release 不依赖 CI | `ci.yml:4-7`、`release.yml:97-99` | **S1** | `ci.yml` 增加 `push: tags: ['v*']` 触发；`release.yml` 的 `publish` 增加 `needs` 依赖一个新增的 `verify` job（跑 `cargo test --workspace` + `pnpm run check`），或至少在 release 各 job 前置跑测试 |
| P1-3 | 无 `cargo audit` / `deny.toml`，依赖漏洞无门禁 | `.github/workflows/ci.yml` 全文、无 `deny.toml` | **S1** | CI 增加 `cargo audit`（`rustsec/audit-check` 或 `cargo install cargo-audit`）；可选加 `deny.toml` 锁定许可与重复依赖 |
| P1-4 | MSRV `1.85` 从未验证，且无 `rust-toolchain.toml` 固定版本 | `Cargo.toml:24` vs `ci.yml:22` | **S1** | 加 `rust-toolchain.toml`（channel `1.96.0`，与 CI 一致）；CI 增加一个 `msrv` job 用 `1.85` 跑 `cargo check --workspace`，**若失败则把 `rust-version` 提到实际最低版本**，不要谎报 |
| P1-5 | `docs/roadmap.md:34` 引用已失效的「`PLAN.md` §9」 | `docs/roadmap.md:34` | **S1** | 改为指向 `docs/positioning.md` 与本方案的检查表（§7），或直接删除该句 |
| P2-1 | 9 个验证脚本未接入 CI，回归全靠人工 | `scripts/*.ps1` vs `.github/workflows/ci.yml` | **S2** | 至少把 `smoke-cli.ps1` 与 `test-observer-e2e.ps1` 接入 CI（Windows runner）；其余脚本在 `docs/reference/engineering.md` 登记为「手动验证」并说明触发时机 |
| P2-2 | 前端两个插件零测试、无 ESLint | `apps/vscode`（无 test/spec、无 eslint 配置）、`apps/idea`（无 test） | **S2** | 优先给 VS Code 插件加 ESLint（`strict` 已有）+ 至少 1 个纯函数单测；IDEA 插件本轮只加 `buildPlugin` 到 CI，不补测试（避免范围膨胀） |
| P2-3 | `fixtures/` 过于单薄，无法支撑回归 | `fixtures/*`（1–3 文件） | **S2** | 本轮**不扩充**（范围控制）；在 `docs/roadmap.md` 明确「fixtures 仅作冒烟，回归依赖真实项目」，避免被误认为覆盖度 |
| P2-4 | `apps/idea` 的 CI 只 `compileKotlin`，不 `buildPlugin` | `ci.yml:66` vs `release.yml:90` | **S2** | CI 改为 `buildPlugin`，提前暴露打包问题 |
| P3-1 | 工作目录残留 7 个历史 VSIX 与 `gitee-two-factor.png` | `apps/vscode/*.vsix`、根目录 png | **S3** | 已被 gitignore，**不入库**；执行时只做记录，不删除用户本地文件（列出清单交负责人自行清理） |
| P3-2 | 仓库无 `deny.toml` / `clippy.toml` / `.cargo/config.toml` | 目录核查 | **S3** | 与 P1-3 合并处理；`clippy.toml` 非必需，不强加 |

---

## 5. 执行步骤

### Step 1 · 修正对外承诺与安全口径（P0-1、P0-4、P0-5、P1-5）
1. 改 `SECURITY.md`：安全报告渠道改为 GitHub Private Vulnerability Reporting，并保留「若未启用则用 GitHub Issue 私密联系维护者」的降级说明；把「不提供 Shell 自动化能力」改为精确表述（MCP 无 Shell；CLI `exec` 为用户显式调用、不受 policy 约束）。
2. 改 `SUPPORT.md`：Issue/PR 指向 GitHub，Gitee 标注为镜像。
3. 改 `README.md:93` 与 `docs/positioning.md:150`：统一为精确表述。
4. 改 `README.md:9` 与 `docs/guide/quickstart.md:4`：若本轮不发布，删除「已发布的二进制」暗示，改为「当前无 Release，需从源码构建」，并给出版本号说明。
5. 改 `docs/roadmap.md:34`：删除或改写失效的 `PLAN.md §9` 引用。
6. 同步 `README.en.md` 中对应事实（只改事实，不改结构）。
- **验收**：全仓 `git grep -n "任意 Shell\|Shell 自动化"` 全部为精确表述；`git grep -n "gitee" -- '*.md'` 仅出现在「镜像」语境；无「已发布二进制」类不实暗示。
- **提交**：`fix(docs): 修正安全口径、支持渠道与发布状态表述`

### Step 2 · 修复发布流水线（P0-2、P0-3、P1-2）
1. `release.yml` 三个 job（cli / vscode / idea）与 `publish` job 的 `actions/checkout@v4` 增加 `ref: ${{ inputs.tag || github.ref }}`。
2. 调换 `vscode` job 中 `pnpm/action-setup` 与 `setup-node` 的顺序，与 `ci.yml` 一致。
3. `ci.yml` 增加 tag 触发：
   ```yaml
   on:
     push:
       branches: [main, master]
       tags: ['v*']
     pull_request:
       branches: [main, master]
   ```
4. `release.yml` 增加 `verify` job（ubuntu + windows 矩阵）跑 `cargo test --workspace` 与 `pnpm run check && pnpm run compile`，并让 `cli` / `vscode` / `idea` / `publish` 全部 `needs: verify`。
5. `ci.yml` 的 idea job 由 `compileKotlin` 改为 `buildPlugin`（P2-4）。
- **验收**：`actionlint`（若可用）或人工逐行核对；`release.yml` 中所有 `checkout` 均含 `ref`；`pnpm/action-setup` 在 `setup-node` 之前；`publish` 的 `needs` 含 `verify`。
- **提交**：`ci: 修复发布流水线 ref 与 pnpm 顺序并加入发布前测试门禁`
- **不做**：不实际触发 workflow、不打 tag。

### Step 3 · 补齐并核对 MCP 工具清单（P1-1）
1. 在 `docs/reference/mcp-tools.md` 第 5 节「任务记忆与上下文」补入 `list_tasks`（用途：读取最近项目任务记录，limit 1–100）。
2. 写一个一次性核对脚本（可放 `scripts/check-mcp-tools-doc.ps1` 并在文档中说明），从 `crates/cyclaw-mcp/src/lib.rs` 的 `tools()` 提取全部工具名（含 `fact_operation_tool()` 生成的 5 个），与文档中出现的工具名做集合对比。
3. 确认差异为 0；若发现文档中出现非工具名（如 `allow_docs_apply`、`auto`），确认其为权限名/策略名而非工具，**保留不改**。
- **验收**：脚本输出的「代码有而文档无」与「文档有而代码无（排除权限/策略名）」均为空。
- **提交**：`docs: 补齐 MCP 工具清单中的 list_tasks 并加入核对脚本`
- **不做**：不重写整份文档（现有分类与表述经核实正确）。

### Step 4 · 工程护栏（P1-3、P1-4、P2-1、P2-2）
1. 新增 `rust-toolchain.toml`：`[toolchain] channel = "1.96.0"` + `components = ["rustfmt","clippy"]`。
2. `ci.yml` 增加 `msrv` job：`dtolnay/rust-toolchain@1.85` 跑 `cargo check --workspace`；**若失败，将 `Cargo.toml` 的 `rust-version` 提升到实际可通过的最低版本并在 CHANGELOG 说明**，不得保留未验证的 MSRV。
3. `ci.yml` 增加 `audit` job：`rustsec/audit-check@v2`（或等价 action），依赖 `Cargo.lock`。
4. 可选新增 `deny.toml`（许可白名单 MIT/Apache-2.0/BSD 等 + 禁止未知许可）；若依赖树复杂导致失败，**记录为未决问题而非强行放宽**。
5. `ci.yml` 增加 `smoke` job（windows-latest）跑 `scripts/smoke-cli.ps1` 与 `scripts/test-observer-e2e.ps1`；若脚本在 CI 环境缺少前置条件而失败，**先如实记录失败原因**，再决定是修脚本还是标注为「仅本地手动」。
6. VS Code 插件加 ESLint（`@typescript-eslint`）与 `lint` script，CI 执行 `pnpm run lint`；补 1 个纯函数单测（选无 VS Code API 依赖的模块）。
7. `docs/reference/engineering.md` 登记所有验证脚本的用途、触发时机与「是否已接入 CI」。
- **验收**：CI 包含 rust(fmt/clippy/test) × 3 OS、msrv、audit、vscode(check/lint/compile)、idea(buildPlugin)、smoke、security；`cargo test --workspace` 全绿；`pnpm run check && pnpm run lint && pnpm run compile` 通过。
- **提交**：`ci: 增加 MSRV、依赖审计、冒烟测试与前端 lint 护栏`

### Step 5 · 文档与路线图收口（P2-3、P3-1）
1. `docs/roadmap.md`：把「fixtures 仅作冒烟」写入当前状态表；把 P0 项按本轮实际完成情况更新（安装矩阵、Release 状态）。
2. `docs/positioning.md:154-164` 指标表：保持 5 项定义不变，在表下补一句「当前仅 3 项有实测口径，其中压缩比未观察到收益；详见 benchmarks.md」，确保不被误读。
3. 记录工作目录残留文件清单（7 个 VSIX + `gitee-two-factor.png`），**不删除**，交负责人。
4. 更新 `CHANGELOG.md`：新增 `## [Unreleased]` 段落，列出本轮修复（安全口径、发布流水线、MCP 文档、CI 护栏）；**不写 `0.2.1`/`0.3.0` 版本号**，由负责人发布时决定。
- **验收**：全仓无失效相对链接；无绝对本地路径；`docs/roadmap.md` 无失效引用；`CHANGELOG` 有 Unreleased 段落。
- **提交**：`docs: 收口路线图、指标说明与变更日志`

### Step 6 · 回归验证与汇报
1. `cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo fmt --all -- --check`。
2. `apps/vscode`：`pnpm install --frozen-lockfile && pnpm run check && pnpm run lint && pnpm run compile`。
3. `apps/idea`：`./gradlew buildPlugin`（Gradle 可用时）。
4. 全仓链接检查、绝对路径检查、`gitee` 语境检查、工具名一致性检查（`comm` 差异为 0）。
5. 逐项打勾 §7 检查表。
6. 输出改动清单与待手动执行命令。
- **提交**：`chore: 完成本轮回归校验`（若 Step 5 已含校验，可合并）

---

## 6. 冲突裁决表（遇到分歧以此为准）

| 议题 | 裁决 | 依据 |
|---|---|---|
| 「不提供任意 Shell」是否成立 | **部分成立**：MCP 侧成立，CLI 侧不成立（`exec` 可执行任意命令且不受 policy 约束） | `crates/cyclaw-mcp/src/lib.rs:155-286` 无执行类工具；`crates/cyclaw-cli/src/main.rs:1008` 直接 spawn |
| 是否要给 `exec` 加白名单/权限 | **本轮不加**。属新增功能，超出范围；记入 roadmap P2 | §2 边界 2 |
| `create_fact` 等 5 个工具是否存在 | **存在**，由 `fact_operation_tool()` 生成 | `crates/cyclaw-mcp/src/lib.rs:266-270,299-303` |
| MCP 工具数量 | **51**（46 字面量 + 5 生成）；文档已覆盖 50 个，仅缺 `list_tasks` | 同上 + `lib.rs:285` |
| MCP Resources 文档是否需改 | **不需改**。文档所列 7 类与 `list_resources()` 实现一致 | `crates/cyclaw-mcp/src/lib.rs:1379-1428` |
| `auto` 策略表述是否需改 | **不需改**。文档「不存在 `auto` 策略」正确 | `docs/reference/mcp-tools.md:78` |
| 是否发布 v0.2.0 | **本轮不发布**，先修 P0-2/P0-3；发布由负责人手动决定 | §1 |
| MSRV 写多少 | 以 `cargo check` 在 1.85 实测结果为准；失败就上调，**不得保留未验证声明** | P1-4 |
| 基准是否要扩充 | **本轮不扩充**，只补「未测量」显式说明 | §3.7 |
| `fixtures` 是否扩充 | **本轮不扩充**，只写清其定位 | P2-3 |
| 文档与代码冲突时以谁为准 | **以代码为准**（延续上一轮裁决） | 上一轮冲突裁决 |

---

## 7. 验收检查表（Step 6 逐项打勾）

| # | 检查项 | 判定方式 |
|---|---|---|
| 1 | 全仓无「cyClaw 不提供任意 Shell 能力」类不实表述 | `git grep -n "任意 Shell\|Shell 自动化"` 逐条核对 |
| 2 | `SECURITY.md` / `SUPPORT.md` 的渠道指向 GitHub，Gitee 仅作镜像 | `git grep -n "gitee\|Gitee" -- '*.md'` |
| 3 | README 与 quickstart 无「已发布二进制」不实暗示（或已完成发布） | 人工核对 `README.md:9`、`docs/guide/quickstart.md:4` |
| 4 | `release.yml` 所有 `checkout` 含 `ref` | `grep -n -A3 "actions/checkout" .github/workflows/release.yml` |
| 5 | `release.yml` 中 `pnpm/action-setup` 早于 `setup-node` | 人工核对 |
| 6 | `ci.yml` 监听 `v*` tag，且 `release.yml` 的 `publish` 依赖测试 job | `grep -n "tags\|needs" .github/workflows/*.yml` |
| 7 | MCP 工具文档与 `tools()` 完全一致（差异 0） | 脚本提取后 `comm` 对比 |
| 8 | CI 含 MSRV、audit、smoke、vscode lint、idea buildPlugin | 读 `ci.yml` |
| 9 | `rust-toolchain.toml` 存在且与 CI 版本一致 | `cat rust-toolchain.toml` |
| 10 | `cargo test --workspace` 全绿；`cargo clippy -D warnings` 无警告；`cargo fmt --check` 通过 | 命令输出 |
| 11 | `pnpm run check && pnpm run lint && pnpm run compile` 通过 | 命令输出 |
| 12 | `CHANGELOG.md` 有 `[Unreleased]` 段落且未擅自定版本号 | 读文件 |
| 13 | `docs/roadmap.md` 无失效引用（含旧 `PLAN.md §9`） | `git grep -n "PLAN.md"` |
| 14 | 全仓无失效相对链接、无绝对本地路径（`D:/`、`C:\Users`） | 链接检查脚本 |
| 15 | 未 push、未 tag、未建 Release | `git status`、`git tag`、`git log --oneline` |

---

## 8. 交付物清单

**新增**
- `rust-toolchain.toml`
- `deny.toml`（可选，视 P1-3 结果）
- `scripts/gen-mcp-tools-doc.ps1`（可选，若采用脚本生成）
- `apps/vscode` 的 ESLint 配置与 1 个单测文件

**修改**
- `SECURITY.md`、`SUPPORT.md`、`README.md`、`README.en.md`
- `docs/positioning.md`、`docs/roadmap.md`、`docs/guide/quickstart.md`、`docs/reference/mcp-tools.md`、`docs/reference/engineering.md`
- `CHANGELOG.md`、`Cargo.toml`（仅 `rust-version`，视实测）
- `.github/workflows/ci.yml`、`.github/workflows/release.yml`
- `apps/vscode/package.json`（新增 `lint` script 与 devDeps）

**删除**：本轮**不删除任何文件**。

---

## 9. 汇报格式（执行窗口必须按此输出）

1. **完成情况**：Step 1–6 逐项「已完成 / 部分完成 / 未完成」，未完成必须写原因。
2. **改动清单**：新增 / 修改 / 删除 / 改名，分组列出完整路径。
3. **验证结果**：`cargo test`、`clippy`、`fmt`、`pnpm check/lint/compile`、`gradle buildPlugin`、链接检查、工具名一致性检查——每项给命令与结论。
4. **未决问题**：实测失败项、范围外发现、需负责人决策项。
5. **待手动执行**：push / tag / Release / 网页端启用 Private Vulnerability Reporting / 仓库 description 与 topics / 清理本地残留 VSIX 与 png——**只列命令，不执行**。

---

## 10. 给执行窗口的提示词（可直接复制）

```text
你要执行一份已定稿的方案，不要重新设计方案。

【第一步】完整阅读 D:/Git/Job Search Preparation/cyClaw/PLAN.md（本文件，PLAN v2）
所有调研已完成，§3 的事实可直接采信，不要重复调研。上一轮定位/文档方案已执行完毕，
本轮是产品与工程优化，以本文件为唯一依据。

【项目背景】
cyClaw 是面向 Coding Agent 的本地项目记忆与知识治理层（Rust workspace 13 crate + MCP + VS Code/IDEA 插件 + Skills）。
上一轮已统一定位与文档口径（HEAD a9c7983）。本轮要解决：
1) 安全表述不实——文档称「不提供任意 Shell 能力」，但 CLI 的 exec 子命令可执行任意命令且不受 policy 约束；
2) 发布流水线有真实缺陷——workflow_dispatch 的 tag 输入未用于 checkout（会构建错误 commit），
   vscode job 的 setup-node 早于 pnpm/action-setup（与 ci.yml 注释相悖），且发布流程可绕过全部测试；
3) 对外宣称 0.2.0 与「已发布二进制」，但仓库 0 个 tag、无 Release；
4) SECURITY.md / SUPPORT.md 的报告与支持渠道仍指向 Gitee，与「GitHub 为主仓库」冲突；
5) docs/reference/mcp-tools.md 覆盖 50/51 个工具，唯一遗漏 list_tasks（Resources 与 auto 策略表述经核实正确，不要改）；
6) 工程护栏缺失——无 rust-toolchain.toml、MSRV 1.85 从未验证、无 cargo audit、9 个验证脚本未接入 CI、
   两个前端插件零测试且 VS Code 插件无 ESLint。

【你的任务】
严格按 PLAN.md 的 Step 1 → Step 6 顺序执行。
Step 1 修正安全口径/支持渠道/发布状态表述（不改代码）
Step 2 修复 release.yml 的 ref 与 pnpm 顺序，ci.yml 加 tag 触发与发布前测试门禁
Step 3 补齐 MCP 工具清单中的 list_tasks，并用脚本核对工具名集合差异为 0（不要重写整份文档）
Step 4 增加 rust-toolchain.toml、MSRV job、cargo audit、smoke job、VS Code ESLint 与 1 个单测、idea buildPlugin
Step 5 收口 roadmap / positioning 指标说明 / CHANGELOG Unreleased
Step 6 回归验证 + 逐项打勾 §7 检查表 + 汇报

【必须遵守的硬边界（违反即失败）】
- 不改变产品语义：不改知识治理五操作、Fact Ledger 语义、上下文编译算法、.cyclaw/ 存储格式
- 不新增功能：本轮只做修复与护栏；不给 exec 加白名单（属新功能，进 roadmap）
- 不引入新运行时依赖（CI/开发期工具需说明）
- 不改许可证（保持 MIT）
- 不 push、不打 tag、不创建 Release、不改网页端设置
- 不编造数据：指标必须实测并附复现命令；MSRV 必须以 cargo check 实测为准，失败就上调 rust-version
- 本轮不删除任何文件
- 每步单独 commit；每步完成后 cargo test --workspace 必须全绿

【冲突裁决（遇到分歧以此为准）】
- 「不提供任意 Shell」只在 MCP 侧成立；CLI 的 exec 是用户显式调用的命令包装器，不受 policy 约束。
  统一表述为「MCP 不提供任意 Shell 或任意文件写入；CLI 的 exec 为用户显式调用，仅记录执行结果」。
- create_fact / update_fact / merge_facts / supersede_fact / delete_fact 确实存在（lib.rs:266-270 由
  fact_operation_tool 生成）；MCP 工具总数为 51，文档已覆盖 50 个，仅缺 list_tasks。
- docs/reference/mcp-tools.md 的 Resources 章节与 auto 策略表述经核实正确，不要修改。
- 本轮不发布 v0.2.0：把「已发布的二进制」改为「当前无 Release，需从源码构建」。
- 文档与代码冲突时以代码为准。
- 基准不扩充；fixtures 不扩充；只补「未测量」的显式说明。

【验证要求】
cargo test --workspace 全绿；cargo clippy --workspace --all-targets -- -D warnings 无警告；
cargo fmt --all -- --check 通过；apps/vscode 跑 pnpm install --frozen-lockfile && pnpm run check &&
pnpm run lint && pnpm run compile；Gradle 可用时跑 apps/idea 的 buildPlugin；
全仓无失效相对链接、无绝对本地路径（D:/ 等）；MCP 工具名文档与代码 comm 差异为 0。
最后用 PLAN.md §7 的 15 项检查表逐项打勾。

【汇报格式】
严格按 PLAN.md §9 输出：完成情况 / 改动清单（新增·修改·删除·改名）/ 验证结果 /
未决问题 / 待我手动执行的命令（你不要执行）。
```

---

## 11. 附录：本轮不做但应登记的事项

| 事项 | 归属 | 说明 |
|---|---|---|
| 给 `cyclaw exec` 加命令白名单或 policy 开关 | roadmap P2 | 属新增功能；本轮仅修正表述 |
| 非 Windows 平台 VSIX | roadmap P0（已有） | 需跨平台打包链路，本轮不碰 |
| 扩充基准到真实开源项目 | roadmap P1（已有） | 需人工对照实验，本轮不做 |
| 扩充 `fixtures/` | roadmap P2 | 本轮只写清定位 |
| 拆分 `cyclaw-memory/src/lib.rs`（4142 行） | roadmap P2 | 纯重构，无功能收益，本轮不做 |
| IDEA 插件补测试 | roadmap P2 | 本轮只把 `buildPlugin` 接入 CI |
| GitHub 仓库 description / topics | 待手动 | 网页端操作 |
| 启用 GitHub Private Vulnerability Reporting | 待手动 | `SECURITY.md` 改写依赖此开关 |
| 清理本地 7 个历史 VSIX 与 `gitee-two-factor.png` | 待手动 | 已被 gitignore，不入库 |

---

## 12. 执行结果（2026-12-06）

### 完成状态

| Step | 状态 | 提交 |
|---|---|---|
| 1 安全口径与对外承诺 | 已完成 | `28c830d` |
| 2 发布流水线修复 | 已完成 | `b7f2090` |
| 3 MCP 工具清单 | 已完成 | `8854e61` |
| 4 工程护栏 | 已完成 | `90eb604` |
| 5 文档收口 | 已完成 | `cddcf92` |
| 6 回归验证与汇报 | 已完成 | 本文件记录 |

### 与方案的偏差（均已按裁决处理）

1. **MSRV 由 1.85 改为 1.88**：实测 1.85/1.86/1.87 均失败（`icu_* 2.2.0` 要求 1.86；`let_chains` 在 2024 edition 需 1.88），1.88 通过。按 §6「以实测为准，不得保留未验证声明」裁决更新 `Cargo.toml`。
2. **前端护栏按用户抉择执行**：用户确认「ESLint + 轻量单测」。抽 `permissionEnabled` / `permissionLabel` / `secretKey` 到 `apps/vscode/src/logic.ts`（结构类型，无 vscode 依赖），补 6 个 Node 内置 test runner 单测；新增 `eslint.config.mjs`；pnpm 11 需在 `pnpm-workspace.yaml` 配 `allowBuilds.esbuild: true`。
3. **额外修正**：`docs/roadmap.md:52`、`docs/reference/engineering.md`、`docs/positioning-audit-2026-12.md:69` 三处同类失效引用/表述（方案未列，属同一问题，一并修正）。

### 验证结果

- `cargo fmt --all -- --check` 通过；`cargo clippy --workspace --all-targets -- -D warnings` 通过。
- `cargo test --workspace`：**最终两次全量运行全绿**（109 个测试）。首次运行出现 1 次 `cyclaw-memory::tests::concurrent_apply_allows_only_one_writer` 偶发失败（期望 1 个写入者成功，实际 2 个），单独重跑 3 次均通过——判定为 flaky，**未修**（超出本方案边界，见未决问题）。
- `cargo +1.88.0 check --workspace` 通过；`cargo +1.87.0 check --workspace` 失败（确认 1.88 为最低版本）。
- 前端：`pnpm run check` / `lint` / `test`（6/6）/ `compile` 全部通过。
- IDEA：`./gradlew.bat buildPlugin --offline` **BUILD SUCCESSFUL**（14 tasks）。
- MCP 工具核对脚本：代码 51 / 文档 51，差异 0，退出码 0。
- 文档：106 个相对链接 0 失效；绝对路径 0；无失效 `PLAN.md §9` 引用。

### 未决问题

1. **flaky 测试**：`cyclaw-memory::tests::concurrent_apply_allows_only_one_writer` 在全量并行下偶发失败（首次 1/3 概率，后续 2 次全量均通过）。修复需改测试同步逻辑，属产品代码变更，超出本方案边界；建议下一轮排查。
2. **CI 未实跑**：GitHub Actions 需 push 后才能验证（尤其 `rustsec/audit-check@v2` 权限、`smoke` job 的 Windows 环境、`msrv` job 的 `RUSTUP_TOOLCHAIN` 覆盖）。已在本地逐项静态核对结构与依赖引用，无悬空引用。
3. **依赖漂移风险**：`rustsec/audit-check` 会在新漏洞公告时使 CI 失败，属预期行为。

### 待负责人手动执行（我没有执行）

```bash
git push github main
# 确认发布内容后再打 tag（会触发 release.yml，现已含 verify 门禁）
git tag v0.2.0 && git push github v0.2.0
```

网页端待办：启用 GitHub Private Vulnerability Reporting、设置仓库 description / topics、清理本地残留的 7 个历史 VSIX 与 `gitee-two-factor.png`。
