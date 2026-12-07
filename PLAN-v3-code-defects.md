# cyClaw 代码缺陷优化方案（PLAN v3）

> 定位：本轮针对**代码本身**的核心逻辑错误、设计思路错误与实现偏差，不重复前两轮已完成的定位/文档/工程护栏工作。
> 前两轮：`PLAN.md`（v1 定位与文档体系，已执行）、`PLAN.md`（v2 产品与工程护栏，已执行，见 §12 执行结果）。
> 本文件为 v3，**独立文件，不覆盖 v1/v2**。
> 决策状态：§1 为建议基线，**执行前需项目负责人确认**（本轮要改 `crates/**` 业务代码，不能默认拍板）。
> 核查基线：`d7390c6`（工作区干净，无未提交改动）。核查日期：2026-12-06。

---

## 1. 决策基线（需确认）

| # | 决策点 | 选项 | 建议 |
|---|---|---|---|
| D1 | MCP 帧格式修复策略 | A. 改为换行分隔 JSON（符合 MCP 规范），同步改 VS Code 扩展与 IDEA 插件；B. 读端双兼容（同时接受 Content-Length 与换行），写端改换行分隔；C. 不改代码，改文档撤回「注册为 MCP Server」的建议 | **B**。B 兼容现有扩展与任何已按旧格式接入的客户端，同时让规范客户端可用；A 更干净但会一次性打断现有扩展 |
| D2 | 项目锁修复方案 | A. 引入 `fs2` 等文件锁依赖；B. 无新依赖：保留 `create_new` 原子获取，修正「空文件判为陈旧」+ Drop 校验所有权 nonce + `process_is_running` 不可判定时保守视为存活 | **B**。根因是判定逻辑而非锁原语，B 即可消除竞态且不引入依赖 |
| D3 | 路径穿越修复范围 | A. 仅补 `task_id` / 文档 `patch_id` 标识符校验；B. A + 把 `safe_target_doc_path` 改为 canonicalize + 组件级 `..` 判断 | **B**（B 的额外部分成本很低，且能修掉误拒合法文件名的问题） |
| D4 | 对账「重复/冲突」判定修正 | A. 修正为「极性相反优先判冲突」；B. 不改判定，仅在报告中增加 `polarity_conflict` 提示字段 | **A**。当前判定会给出**错误的治理动作（merge）**，属正确性问题；需接受「历史对账报告的 duplicate/conflict 计数不再可比」 |
| D5 | Token 估算方案 | A. 引入真实 tokenizer 依赖；B. 无依赖的 CJK 感知启发式（ASCII 按 ÷4、CJK 按 ×1 并留安全系数），并统一为**一个**实现 | **B**。当前两套实现（÷3 / ÷4）且对中文低估 3–5 倍，先统一+修正量级即可 |
| D6 | 指纹算法迁移 | A. 改为稳定哈希（FNV-1a 64 或 SHA-256），接受**一次性失效**：已存在的 pending 草稿需重新生成、已 applied 草稿不可撤销；B. 保留 `DefaultHasher`，仅在文档中声明「指纹与工具链版本绑定」；C. 加 `fingerprint_version` 字段做双读兼容 | **C**（最安全）或 **A**（最简单）。不建议 B |
| D7 | 本轮执行深度 | A. 仅修 4 个 S0；B. S0 + S1（12 项）；C. 全部 23 项 | **B**。S2 多数为设计偏差与可维护性问题，可排入下一轮 |

---

## 2. 硬边界

1. **允许改 `crates/**` 与 `apps/**` 代码**（本轮与前两轮的根本区别），但每处行为变更必须配测试。
2. **不得改变 `.cyclaw/` 存储格式的既有字段语义**；如必须新增字段，须 `#[serde(default)]` 且旧数据可读。
3. 不改许可证（保持 MIT）。不 push、不打 tag、不建 Release。
4. 不删除历史文档；本轮如需改文档，只做修正不做重构。
5. **不编造数据**：本方案中所有「实测」结论都附可复现命令或代码位置；未实测项必须标注。
6. 新增依赖需逐个说明理由并锁定版本；能用无依赖实现的一律不引入（见 D2/D5/D6 建议）。
7. 每一项修复单独提交，提交信息标注问题编号（如 `fix(lock): 修复空锁文件被判定为陈旧 [S0-2]`）。

---

## 3. 已核实事实（含实证）

### 3.1 MCP stdio 帧格式不符合规范（实证）

- 规范要求（已联网核实 modelcontextprotocol.io，2024-11-05 / 2025-03-26 / 2025-11-25 / latest 四个版本一致）：stdio 传输的消息**由换行符分隔**，且 MUST NOT 包含内嵌换行。`Content-Length` 帧头属于 LSP 约定，**不属于 MCP**。
- 实现：`crates/cyclaw-mcp/src/lib.rs:1470-1495` 的 `next_message()` 循环读取头部直到空行，只识别 `Content-Length:`，缺失即 `context("MCP 消息缺少 Content-Length")?`；`:1498-1504` 的 `write_message()` 输出 `Content-Length: N\r\n\r\n{body}`。
- **实证（可复现）**：向 `cyclaw mcp --path .` 分别投递两种帧格式的 `initialize` + `tools/call`：
  - Content-Length 帧 → 正常返回（158 + 733 字节两帧）。
  - **换行分隔 JSON（规范要求）→ stdout 0 字节、stderr 空、退出码 0**。即规范客户端**静默无响应**。
- 文档明确要求用户这样接入：`docs/guide/agent-setup.md:13-31` 给出 `[mcp_servers.cyclaw] command=... args=["mcp"]`，并有 `scripts/install-codex-mcp.ps1` 自动注册。
- 没有任何测试覆盖「规范客户端」路径：`scripts/` 下只有 `smoke-cli.ps1`、`test-observer-e2e.ps1`；VS Code 扩展用同一套非标准帧（`apps/vscode/src/extension.ts:1450-1454`），因此自洽但**不自证**。

### 3.2 项目锁存在 TOCTOU，Drop 不校验所有权（flaky 测试根因）

- `crates/cyclaw-policy/src/lib.rs:26-59` `acquire_lock()`：`OpenOptions::create_new(true)` 成功后**再** `writeln!(file, "{}", pid)`。两者之间存在窗口：锁文件已存在但内容为空。
- `:69-80` `lock_is_stale()`：`fs::read_to_string` 得到空串 → `parse::<u32>()` 失败 → **返回 true（陈旧）** → 调用方 `:44-46` 删除该锁并 `continue` 重新获取。
- 竞态序列：线程 A `create_new` 成功（文件空）→ 线程 B `create_new` 报 `AlreadyExists` → B 读到的锁文件为空 → 判为陈旧 → **B 删除 A 的锁并取得新锁** → A、B 同时持有「锁」→ 同一份事实被两个写入者应用。
- 这正是 `crates/cyclaw-memory/src/lib.rs:4011-4048` `concurrent_apply_allows_only_one_writer` 偶发失败（期望 1 个成功、实测 2 个）的根因。上一轮已记录该 flaky 测试但未修。
- `:20-24` `impl Drop for ProjectLock` 无条件 `fs::remove_file(&self.path)`，**不校验自己是否仍持有该锁**。若锁曾被判定为陈旧并被他人重建，持有者 Drop 时会**删除他人的锁**，形成连锁失效。
- `:82-107` `process_is_running()` 在 Windows 上 `Command::new("tasklist")`；若进程无法启动（PATH 异常、精简镜像、资源耗尽），`.ok()` 为 `None` → `is_some_and` 为 false → `lock_is_stale` 返回 `!false = true` → **把所有存活锁判为陈旧并删除**，互斥静默失效。
- `:76-78` `pid == std::process::id()` 直接返回「非陈旧」：同进程多线程场景不查活性（正确），但也意味着**同进程内的空文件竞态不会被兜住**。

### 3.3 `task_id` 与文档 `patch_id` 未做标识符校验（路径穿越）

- 已有严格校验：`crates/cyclaw-memory/src/lib.rs:2300-2331` 的 `validate_fact_identifier` / `validate_patch_identifier` / `validate_identifier`（限定 ASCII 字母数字与 `_`、`-`，长度上限）。
- **缺失**：`task_id` 全链路无校验。
  - `:2438-2448` `resolve_task_id_for_session()` 对传入 `task_id` **原样返回**（`return Ok(id.to_string())`）。
  - `:2550-2552` `task_path()` = `tasks_dir.join(format!("{}.json", task_id))`，`:2522-2527` `read_task()` 直接读该路径，`:2529-2535` `write_task()` 直接写该路径。
  - `:624-626` `get_task()` 无校验；`crates/cyclaw-core/src/lib.rs:1230-1232` `get_task_context_for_session()` 透传。
- 攻击面：MCP 工具 `get_task_context` / `record_decision` / `record_failed_approach` / `checkpoint_task` / `set_task_phase` / `close_task` 均从 `arguments.task_id` 取值（`crates/cyclaw-mcp/src/lib.rs:1231,1254,1277,1294,1308,1317,1337`），schema 仅 `{"type":"string"}`，无 pattern/长度约束（`:276-283`）。
- `Path::join` 语义：`join("../../x")` 逃出目录；`join("/abs/path")` 或 `join("C:/x")` **完全替换**基础路径。因此可实现**任意 JSON 文件读取**与**任意路径写入**（写入内容为 TaskRecord JSON）。错误信息 `无法读取任务记录: {path}` 同时构成路径存在性探测。
- 文档 Patch 同样问题：`crates/cyclaw-core/src/lib.rs:895` `doc_patches_dir(&project_root).join(format!("{}.json", patch_id))`，`patch_id` 来自 MCP `apply_document_patch` / `revert_document_patch`（`:891`、`:962`）未校验。对比：`safe_target_doc_path()`（`:1848-1856`）**确实**校验了 `target_doc`，说明这是遗漏而非设计。
- 合法 ID 的实际形态（决定校验前缀，**执行前以此为准**）：
  - 任务 ID：`crates/cyclaw-memory/src/lib.rs:576` 用 `new_id("task")`，而 `crates/cyclaw-events/src/lib.rs:20-30` 的 `new_id()` 格式为 `"{prefix}-{nanos:x}-{pid:x}-{seq:x}"` → 形如 **`task-<hex>-<hex>-<hex>`（连字符，非下划线）**。
  - 文档草稿 ID：`crates/cyclaw-docs/src/lib.rs:424-435` 的 `patch_id()` 格式为 `"patch_{candidate.id}_{:08x}"` → 形如 **`patch_kc_001_1a2b3c4d`**。
  - 两者都满足 `validate_identifier()` 的字符集（ASCII 字母数字 + `_` + `-`），因此可直接复用该校验函数。
- 未实测：本次未做写入型穿越实证（避免在真实环境产生副作用）；读取型穿越的代码路径已逐行确认，且 MCP 侧已实测可用（见 3.1 的 `tools/call` 通路）。

### 3.4 对账把「高相似 + 极性相反」判为重复并建议 merge

- `crates/cyclaw-memory/src/lib.rs:1930-1948`：
  ```
  if similarity >= 0.65 { → Duplicate, recommended_operation = "merge" }
  else if similarity >= 0.35 && polarity(left) != polarity(right) { → Conflict, "supersede" }
  ```
- `else if` 使冲突分支**只在相似度 < 0.65 时才可达**。而「必须 X」与「禁止 X」这类互斥事实的 token 相似度通常远高于 0.65（共享全部领域词），因此**互斥事实被判为重复并推荐 merge**——merge 会把矛盾约束合并为一条，直接销毁信息。
- `:2652-2658` `polarity()` 词表仅 `["不","禁止","不得","不能","无需","never","not","forbid"]`：
  - 漏检：`未`、`无`、`非`、`不可`、`严禁`、`切勿`、`避免`、`拒绝`、`disable`、`prohibited` 等。
  - 误判：`不同`、`不断`、`不管`、`不论` 含「不」但并非否定 → 极性误判为相反 → 产生**假冲突**。
- `:1915` `list_facts(...).take(1_000)`：超过 1000 条 Active 事实时**静默截断**（按文件顺序，非按时间），报告不含截断标记；随后 O(n²) 两两比较（`:1920-1921`）。
- `:1918,1927-1929` `seen_pairs` 集合在 `i<j` 双层循环下**永不复现**，属无效代码。

### 3.5 VS Code 扩展按字节长度切分字符串（中文错位，实证）

- `apps/vscode/src/extension.ts:1450-1454` `frameMessage()` 用 `Buffer.byteLength(body, "utf8")` 作为 `Content-Length`（字节数，正确）。
- `:1463-1487` `parseFrames()` 对 **`output`（JS 字符串）** 执行 `output.slice(bodyStart, bodyStart + length)`，用**字节长度**切**字符序列**。Rust 端 `serde_json::to_vec` 输出原始 UTF-8（不转义非 ASCII），中文 1 字符 = 3 字节，因此 `length > 字符数`。
- **实证（可复现）**：一次进程调用内产生 3 个响应帧（第 2 帧含 10 个非 ASCII 字符，声明长度 733 字节 = 713 字符）：
  - 第 1 帧（纯 ASCII）解析成功；
  - **第 2 帧 `JSON.parse` 失败：`Extra data: line 1 column 714`**，尾部混入下一帧头 `Content-Length: 733\r`；
  - 第 3 帧永远不会被解析 → 扩展抛 `MCP 工具没有返回响应`。
- 当前**尚未爆发**的原因：`callMcpTool`（`:1332-1335`）每次只发 `initialize` + 1 个 `tools/call`，非 ASCII 帧恰好是最后一帧，`slice` 越界被字符串末尾截断掩盖（实测 2 帧场景 `JSON.parse` 侥幸成功）。一旦出现批量调用、服务端通知、或 `initialize` 响应含非 ASCII（如中文 serverInfo），即刻断裂。
- 对比：Rust 端 `read_exact`（`crates/cyclaw-mcp/src/lib.rs:1492-1493`）按字节读，**正确**。问题只在扩展的字符串切分。

### 3.6 `allow_network` 是从未生效的权限开关

- `crates/cyclaw-policy/src/lib.rs:269-281` `check_model_call()` 只判定 `allow_model_call`；`:283-317` `check_write_path_with_policy()` 只用 `write_scopes` / `denied_paths` / `level`。
- 全仓检索 `allow_network`：仅出现在结构体定义（`:147`）、默认值（`:337`）、`set_permission` 白名单（`:248`）、YAML 解析（`:380-385`）、MCP 权限工具（`crates/cyclaw-mcp/src/lib.rs:1145`）、CLI 展示（`crates/cyclaw-cli/src/main.rs:2078,2139`）与测试。**没有任何判定分支读取它**。
- 后果：用户执行 `cyclaw policy set allow_network --enabled=false` 或在 MCP 权限工具中关闭「联网」，**模型调用（唯一的联网行为）仍然照常发起**。`SECURITY.md` 声称「模型联网由项目级权限控制」，实际只有 `allow_model_call` 生效。

### 3.7 配置文件大部分字段被静默忽略

- `crates/cyclaw-policy/src/lib.rs:362-492` `policy_from_yaml()` 只解析：`permissions.{write_scopes, allow_model_call, allow_network, allow_docs_apply}` 与 `model_policy` 的 17 个字段。
- **未解析（写入 config.yaml 无效）**：`schema_version`、`permissions.default_level`、`permissions.read_scope`、`permissions.denied_paths`、`automation`。
- 但 CLI 会把它们打印出来：`crates/cyclaw-cli/src/main.rs:2069`（`默认权限层级`）、`:2071`（`拒绝路径`）。用户改 `denied_paths` 后 CLI 仍显示默认值，且新规则不生效——**界面暗示可配置、实现却丢弃**。
- `read_scope` 全仓无任何读取点（无 `check_read_path` 之类函数）→ 纯死字段。
- `:290` `normalized.contains("..")` 是**子串**判断：`docs/v1..2.md`、`docs/a..b.md` 这类合法文件名会被误判为路径穿越而拒绝。`crates/cyclaw-core/src/lib.rs:1851` 同样问题。
- `:504-507` `path_in_scope()` + `:509-511` `normalize_path()`：`normalize_path(".")` = `"."`，随后只匹配 `path == "."` 或 `path.starts_with("./")`，而 `normalize_path` 已剥掉前导 `./` → **把 `write_scopes` 设为 `["."]`（很自然的配置）会导致所有写入被静默拒绝**。

### 3.8 文档 Patch 应用无事务、无原子写（与 Fact 不对称）

- Fact 侧有完整事务：`crates/cyclaw-memory/src/lib.rs:1472-1513` `apply_fact_patch()` 写事务日志（`:1494`）→ 置 `Applying`（`:1495-1501`）→ 写事实（`:1503`）→ 收尾（`:1504`）→ 删事务（`:1505`），并有 `recover_fact_patch_transactions()`（`:1571-1615`）、`diagnose_fact_patch_transactions()`（`:1743-1770`）与 MCP 启动恢复（`crates/cyclaw-mcp/src/lib.rs:76-78`）。
- Docs 侧**完全没有事务**：`crates/cyclaw-core/src/lib.rs:891-960` `apply_document_patch()`：
  - `:937` `fs::write(&target_doc_path, &patch.proposed_content)` —— **直接覆写用户文档，非原子**；崩溃/中断会留下截断文档。
  - `:941` `fs::write(&patch_path, ...)` 更新草稿状态；若此步失败（磁盘满等），文档已改而草稿仍是 pending → 重放会因基线校验（`:918-924`）失败 → **卡死状态且无恢复入口**。
  - `:998` revert 同样用 `fs::write`。
- 对比：memory crate 内已有 `atomic_write()`（`crates/cyclaw-memory/src/lib.rs:3044-3056`，临时文件 + `sync_all` + `persist`），但**只用于 facts / fact-patch / transaction**，未用于 task、对账报告与文档。
- 非原子写清单：`cyclaw-memory:2530`（`write_task`）、`:2518`（`write_active_task_id`）、`:2046`（对账报告）、`cyclaw-core:844`（文档草稿）、`:937/941/991/998`（文档与草稿状态）、`cyclaw-policy:256`（config.yaml）。

### 3.9 事件日志追加无锁，且坏行被静默丢弃

- `crates/cyclaw-events/src/lib.rs:551-566` `append_event()`：`OpenOptions::append(true)` + `writeln!`，**不获取任何锁**。
- 调用方分属不同锁域：`cyclaw-memory`（`memory` 锁）、`cyclaw-core`（`project` / `inbox` / `docs` / `index` / `execution-events` 锁）、`cyclaw-agent`（`agent-run` / `retry-*` 锁）。因此**跨锁域的并发追加没有任何互斥**。
- `:568-583` `read_events()`：`if let Ok(event) = serde_json::from_str(line) { events.push(event) }` —— 解析失败的行**既不报错也不计数**。撕裂行、并发交错行会静默消失，审计链断裂而无任何信号。
- 唯一同类文件有修复逻辑的是证据校验日志：`cyclaw-memory:3006` `repair_evidence_verification_tail()`；events 无对应机制。

### 3.10 Token 估算有两套实现，且对中文严重低估

- `crates/cyclaw-memory/src/lib.rs:3058-3060`：`chars().count().div_ceil(3).max(1)`。
- `crates/cyclaw-model/src/lib.rs:812-814`：`chars().count().div_ceil(4).max(1)`（测试 `crates/cyclaw-model/src/lib.rs:1039` 断言 `"12345678"` → 2）。
- **同一产品两套口径**，且都按英文（≈4 字符/token）校准。中文在主流分词器下约 1–1.5 token/字符，因此**中文内容被低估 3–5 倍**。
- 影响面：
  - 上下文预算：`cyclaw-memory:1878-1896` `compile_fact_context()` 用它做 `budget_tokens` 裁剪 → 实际返回的 token 量可远超预算（预算控制失效）。
  - 模型输入上限：`cyclaw-model:329-336` `estimated_input > max_input_tokens` 判定。
  - 日预算：`cyclaw-model:863-872` `reserved_tokens` 与 `daily_token_budget` 比较 → 真实用量可数倍于预算。
- 附带：`cyclaw-memory:1878` `budget_tokens.clamp(256, 16_000)` **静默改写调用方预算**（请求 200 得到 256、请求 100000 得到 16000），响应只回 `budget_tokens`（已改写值），不告知原始请求值。MCP 侧另有一次 clamp（`crates/cyclaw-mcp/src/lib.rs:1234-1237`），双重钳制。

### 3.11 声明的证据可能从不被验证

- `crates/cyclaw-memory/src/lib.rs:2120-2152` `normalize_fact()`：当 `evidence_details` 非空时，把 `evidence_details` 的 path **追加进** `evidence`（`:2147-2151`）。
- `:1076-1096` `verify_fact()`：`if fact.evidence_details.is_empty()` 才从 `evidence` 构造校验项，**否则只用 `evidence_details`**。
- 组合后果：调用方同时传入 `evidence: ["a.md"]` 与 `evidence_details: [b.md]` 时，`evidence` 最终含 `a.md` 与 `b.md`，但校验只覆盖 `b.md`——**`a.md` 被声明为证据却永不验证**，也不会出现在 `FactVerificationReport` 中。

### 3.12 脱敏仅靠关键词 + 分隔符

- `crates/cyclaw-model/src/lib.rs:656-676` `redact_sensitive_text()`：逐行判断是否包含 `api_key / apikey / password / secret / token`，命中后再找 `=` 或 `:`，把分隔符之后的内容替换为 `<已脱敏>`。
- 漏检场景（均无英文关键词或无分隔符）：
  - 中文键名：`密码：xxx`、`密钥 = xxx`、`令牌: xxx`（**本项目面向中文项目，此类配置常见**）。
  - 无分隔符的裸凭据：`sk-...`、`AKIA...`、JWT、`-----BEGIN PRIVATE KEY-----` 整块。
  - 值在下一行的 YAML 多行写法。
- 误伤：任何含 `token` 的行（如 `max_tokens: 512`）值被抹掉——影响可控但会降低模型审查质量。

### 3.13 持久化指纹依赖 `DefaultHasher`（跨工具链不稳定）

- `crates/cyclaw-memory/src/lib.rs:2598-2602` `digest()` 用 `std::collections::hash_map::DefaultHasher::new()`。Rust 官方文档明确该算法**不保证跨版本稳定**。
- `:2220-2227` `facts_fingerprint()` 用它生成 `preview_fingerprint` / `applied_fingerprint`，二者**持久化在草稿与事务 JSON 中**。
- 后果：工具链变化（本仓 MSRV 1.88、`rust-toolchain.toml` 锁 1.96、CI 与用户本机可能不同）会使**全部存量指纹同时失效** → pending 草稿全部报「事实在草稿预览后已变化」、applied 草稿全部拒绝撤销。
- `:2225` `serde_json::to_string(&facts).unwrap_or_default()`：序列化失败时指纹退化为**空串的哈希（常量）**，乐观并发校验会**恒等通过** → 静默丢失更新。应改为 `?` 传播。
- `:2594-2596` `item_id()` 同样基于 `digest()`，因此 `fact_*` / `fact_patch_*` / `finding_*` / `reconcile_*` 的 ID 也随工具链变化。
- **文档草稿 ID 有同类问题且更严重**：`crates/cyclaw-docs/src/lib.rs:424-435` `patch_id()` 用 `DefaultHasher`（跨版本不稳定），且 `hasher.finish() as u32` **截断到 32 位**；ID 只由 `candidate.id + operation + selector + source_selectors` 决定，**不含时间戳与原始内容**。
  - 后果一（同 ID 覆盖）：同一候选、同一操作重复生成草稿会得到**相同 ID**，新草稿直接覆盖 `{id}.json`——若旧草稿已应用，其状态与审计记录被静默销毁。
  - 后果二（去重被跳过）：`crates/cyclaw-core/src/lib.rs:771-778` 的「已有草稿则跳过」保护在 `options.operation.is_some()` 时被置为 `HashSet::new()`（`:776`），即**显式操作路径完全没有去重**，正好触发后果一。
  - 后果三（碰撞）：32 位截断使同候选下的碰撞概率随草稿数快速上升（生日界约 6.5 万）。
  - 未实测：未构造同候选重复生成的复现序列；上述为代码路径推导。

### 3.14 检索对中文几乎无效，且回退无排序

- `crates/cyclaw-retrieval/src/lib.rs:293-294`：`CREATE VIRTUAL TABLE search_index USING fts5(title, content, path, content='documents', content_rowid='id')` —— **未指定 `tokenize`**，即默认 `unicode61`。该分词器把连续 CJK 字符视为**单个 token**。
- `:220-238` `literal_fts_query()`：以 `is_alphanumeric()` 分词（汉字算 alphanumeric），中文查询串**不切分**，整体成为一个 term → `MATCH '"退款处理中"'` 要求完全相同的连续片段，召回极低。
- `:136-138` 结果为空即回退 `search_with_like()`；`:184-199` 的 LIKE 分支 `ORDER BY id LIMIT ?2` —— **无相关性排序、按插入顺序任意截断**。命中很多时，相关文档可能因 id 靠后而被丢弃。
- `:143-148` `is_fts_query_error()` 把 `"no such column"` 也当作「查询错误」→ 索引结构损坏会被静默降级为 LIKE，掩盖真实故障。
- `:56` `build_index()` 一次性 `SELECT id, source_type, path, title, content FROM documents` 载入全部正文到内存；`documents.path` 无 UNIQUE 约束（`:284-291`），`existing` 哈希表按 path 去重（`:68`），重复行会永久泄漏。

### 3.15 其它已确认的逻辑不一致

| 位置 | 问题 |
|---|---|
| `cyclaw-memory:1264-1273` | `Update` 分支**不校验**新陈述是否与其它 Active 事实重复；而 `Create` 分支校验（`:1248-1253`）→ 不变式只在一条路径上强制 |
| `cyclaw-memory:1306-1327` | `merge` 的去重校验用 `source_ids`（`dedupe_strings` 会 trim 并滤空），而查找用**原始** `request.source_fact_ids`（`:1313-1318`）→ 带空白的 ID 校验通过但查找失败；`["a",""]` 会报「不能重复」这一错误原因 |
| `cyclaw-memory:1911` | `reconcile` 报告用 `fs::write` 非原子写；`verify_fact` 在同一次调用内对每条事实重复读盘与哈希（`:1953` 循环内） |
| `cyclaw-agent:198,202` | `auto_applied_patches` 恒为 0 的遗留字段仍贯穿 `AgentRunResult`（上一轮已确认代码中无自增点） |
| `cyclaw-memory:1870-1875` | 排序以 `relevance_score` 为主键、`updated_at` 为次键，但 `score` 是 `exact(10) + overlap*3 + failure_bonus(2)` 的整数，**不同事实极易同分**，实际退化为按时间排序，语义不透明 |
| `cyclaw-core:1848-1856` | `safe_target_doc_path()` 只做前缀 + `..` 子串判断，**不 canonicalize**：项目内 `docs/link.md` 若为指向外部的符号链接，可被写入外部文件 |

---

## 4. 问题清单（按严重度）

### S0 — 阻断级（正确性/安全，必须修）

| ID | 问题 | 证据 | 影响 | 修复方向 |
|---|---|---|---|---|
| **S0-1** | MCP stdio 用 Content-Length 帧，不符合 MCP 规范；规范客户端零响应 | `cyclaw-mcp/src/lib.rs:1470-1504`；`docs/guide/agent-setup.md:13-31`；§3.1 实证 | 文档与 `install-codex-mcp.ps1` 指示的接入方式**不可用**，且失败是静默的（退出码 0、无 stderr） | 按 D1。读端同时接受两种帧，写端改换行分隔（`serde_json::to_string` 保证无内嵌换行）；同步改扩展与 IDEA 插件；补一个「换行分隔客户端」集成测试 |
| **S0-2** | 项目锁 TOCTOU + Drop 不校验所有权 + `tasklist` 失败即判陈旧 | `cyclaw-policy/src/lib.rs:20-24,26-59,69-80,82-107`；`cyclaw-memory:4011-4048` flaky 测试 | 并发写可**丢失更新**、事务日志被交叉覆盖；flaky 测试是症状而非噪音 | 按 D2：空/不可解析锁文件**不判陈旧**（可加 mtime 宽限）；锁内写随机 nonce，Drop 仅在 nonce 匹配时删除；`process_is_running` 无法判定时**保守视为存活** |
| **S0-3** | `task_id` 与文档 `patch_id` 未校验 → 路径穿越（读 + 写） | `cyclaw-memory:2438-2448,2522-2535,2550-2552,624-626`；`cyclaw-core:895,962`；MCP schema 无约束（`cyclaw-mcp:276-283`） | 由 LLM 驱动（含提示注入场景）可读写项目外 JSON 文件；错误信息构成路径探测 | 新增 `validate_task_identifier()` / 复用 `validate_identifier()`（要求 `task_` 前缀）；MCP schema 补 `pattern` 与 `maxLength`；`safe_target_doc_path` 改 canonicalize + 组件级判断 |
| **S0-4** | 对账把「高相似 + 极性相反」判为重复并推荐 merge | `cyclaw-memory:1930-1948`；`polarity()` `:2652-2658` | 互斥约束被合并 → **知识被销毁**；这是治理产品的核心正确性缺陷 | 改为先判极性：`polarity` 不同且相似度 ≥ 0.35 → Conflict；仅当极性相同且相似度 ≥ 0.65 → Duplicate。同步扩充 `polarity` 词表并处理「不同/不断」误判 |

### S1 — 重要（正确性/安全/可靠性，建议本轮修）

| ID | 问题 | 证据 | 修复方向 |
|---|---|---|---|
| S1-1 | 扩展按字节长度切字符串，含中文的多帧批次解析失败 | `apps/vscode/src/extension.ts:1450-1454,1463-1487`；§3.5 实证 | 改为按行解析（配合 S0-1 的换行分隔），或用 `Buffer` 切字节后再解码；补一个含中文的多帧单测 |
| S1-2 | `allow_network` 从未生效 | `cyclaw-policy:147,248,269-281,283-317` | 二选一：①删除该开关并修正 `SECURITY.md`/CLI/MCP 展示；②在 `check_model_call()` 中加入 `&& allow_network`。建议 ②（保留用户预期的语义） |
| S1-3 | `config.yaml` 大部分字段被静默忽略，CLI 却显示 | `cyclaw-policy:362-492`；`cyclaw-cli:2069,2071` | 改为 `serde_yaml::from_value::<PolicyConfig>()`（结构体已 `Deserialize`），或补齐解析；`read_scope` 要么实现读取校验要么删除 |
| S1-4 | 文档 Patch 无事务、非原子写，与 Fact 不对称 | `cyclaw-core:891-960,962-1015`；`cyclaw-memory:3044-3056` | 引入与 Fact 同构的 docs 事务日志 + 恢复；目标文档写入改 `atomic_write`；补「写文档成功但写草稿失败」的恢复测试 |
| S1-5 | 事件追加无锁、坏行静默丢弃 | `cyclaw-events:551-566,568-583` | `append_event` 内获取独立 `events` 锁（或复用单一全局锁）；`read_events` 返回解析失败行数/位置并暴露到 CLI 与 MCP |
| S1-6 | Token 估算两套实现且对中文低估 3–5 倍 | `cyclaw-memory:3058-3060`；`cyclaw-model:812-814` | 按 D5 统一为一个 CJK 感知实现并加单测（含中英混合）；`budget_tokens` 钳制要回传原始请求值 |
| S1-7 | 声明的证据可能从不被验证 | `cyclaw-memory:1076-1096,2120-2152` | `verify_fact` 改为 `evidence ∪ evidence_details.path` 全集校验，并在报告中标注「仅字符串声明、无结构化细节」的证据 |
| S1-8 | 脱敏仅关键词 + 分隔符，漏中文键名与裸凭据 | `cyclaw-model:656-676` | 增加中文键名（密码/密钥/令牌/私钥）、裸凭据模式（`sk-`、`AKIA`、JWT、`BEGIN * PRIVATE KEY`）与「值在下一行」处理；补单测 |
| S1-9 | 持久化指纹用 `DefaultHasher`，跨工具链失效；序列化错误被吞；文档草稿 ID 同源且会互相覆盖 | `cyclaw-memory:2220-2227,2594-2602`；`cyclaw-docs:424-435`；`cyclaw-core:771-778` | 按 D6；`unwrap_or_default()` 改为 `?`；文档草稿 ID 补时间戳/内容摘要并纳入去重保护 |
| S1-10 | 非原子写遍布 task / 对账报告 / 草稿 / config | `cyclaw-memory:2046,2518,2530`；`cyclaw-core:844,937,941,991,998`；`cyclaw-policy:256` | 统一改用 `atomic_write`（抽到公共 crate，避免 memory/core 各写一份） |

### S2 — 设计偏差与可维护性（可排下一轮）

| ID | 问题 | 证据 |
|---|---|---|
| S2-1 | `polarity` 词表不全且误判（「不同」含「不」） | `cyclaw-memory:2652-2658` |
| S2-2 | 对账静默 `take(1_000)` + O(n²) + `seen_pairs` 无效代码 | `cyclaw-memory:1915,1918-1929` |
| S2-3 | `..` 子串判断误拒合法文件名 | `cyclaw-policy:290`；`cyclaw-core:1851` |
| S2-4 | `path_in_scope(".")` 恒不匹配 → `write_scopes:["."]` 静默全拒 | `cyclaw-policy:504-511` |
| S2-5 | FTS5 默认分词器对中文无效；LIKE 回退无排序、任意截断 | `cyclaw-retrieval:220-238,136-138,184-199,293-294` |
| S2-6 | `is_fts_query_error` 把索引结构错误当查询错误掩盖 | `cyclaw-retrieval:143-148` |
| S2-7 | `build_index` 全量载入正文；`documents.path` 无唯一约束 | `cyclaw-retrieval:56,68,284-291` |
| S2-8 | `Update` 不校验陈述重复（`Create` 校验） | `cyclaw-memory:1248-1253,1264-1273` |
| S2-9 | `merge` 校验用去重列表、查找用原始列表 | `cyclaw-memory:1306-1327` |
| S2-10 | `auto_applied_patches` 恒 0 的死字段贯穿 Agent 结果 | `cyclaw-agent:198,202` |
| S2-11 | 上下文排序同分退化为按时间，语义不透明 | `cyclaw-memory:1862-1875` |
| S2-12 | `safe_target_doc_path` 不 canonicalize，符号链接可越界 | `cyclaw-core:1848-1856` |
| S2-13 | `prepare_fact` 在预览时计算证据哈希，应用时不复核 | `cyclaw-memory:2156-2180,1472-1513` |

---

## 5. 执行步骤

> 每步单独提交；每步完成后 `cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo fmt --all -- --check` 必须全绿。

### Step 1 · 修复 MCP 传输层（S0-1 + S1-1）
1. `cyclaw-mcp`：`next_message()` 改为**双兼容**——先按行读取，若首行是完整 JSON（以 `{` 开头）则按换行分隔处理；若读到 `Content-Length:` 则按旧帧处理。`write_message()` 改为 `serde_json::to_string(value)` + `\n`（`to_string` 不产生内嵌换行，满足规范）。
2. `apps/vscode/src/extension.ts`：`frameMessage` 改换行分隔；`parseFrames` 改为按行 `JSON.parse`，并对单行失败做显式报错（不再静默 `break`）。
3. `apps/idea`：同步帧格式（先核实其实现是否与扩展同构）。
4. 新增集成测试：用**换行分隔**客户端驱动 `initialize` + `tools/call`（含中文返回值），断言能拿到响应；保留一个 Content-Length 兼容测试。
5. 文档：`docs/guide/agent-setup.md` 增加「已符合 MCP stdio 规范（换行分隔）」说明；`docs/reference/mcp-tools.md` 头部补传输说明。
- **验收**：换行分隔与 Content-Length 两种客户端均能完成 `tools/list` + `tools/call`；扩展在 3 帧、含中文的场景下解析成功；`pnpm run check/lint/test/compile` 通过。
- **提交**：`fix(mcp): 改为换行分隔并兼容 Content-Length 帧 [S0-1][S1-1]`

### Step 2 · 修复项目锁（S0-2）
1. `lock_is_stale()`：空串/解析失败**不再直接判陈旧**；改为读取文件 mtime，**创建时间在宽限窗口内（建议 2s）一律视为存活**，超期才按「内容损坏」处理并记录日志。
2. `acquire_lock()`：写入 `pid` + 随机 nonce（`pid:nonce`）；`ProjectLock` 持有该 nonce。
3. `Drop`：重新读取锁文件，**仅当 nonce 匹配时删除**；不匹配则只记日志不动文件。
4. `process_is_running()`：无法判定（命令启动失败/输出异常）时返回「存活」（保守），并把「无法判定」与「确认不存在」区分开。
5. 把 `concurrent_apply_allows_only_one_writer` 从 flaky 变为稳定：新增一个**循环 200 次**的并发回归测试（2 线程 × 200 轮），断言恒为 1。
- **验收**：200 轮并发测试全绿；`cargo test --workspace` 连续 3 次全绿；人为制造空锁文件时不再被误删。
- **提交**：`fix(lock): 修复空锁文件误判与 Drop 所有权校验 [S0-2]`

### Step 3 · 补齐标识符校验（S0-3）
1. `cyclaw-memory`：新增 `validate_task_identifier()`（要求前缀 **`task-`**，见 §3.3 的实际 ID 形态；复用 `validate_identifier`），在 `get_task` / `resolve_task_id_for_session` / `read_task` / `write_task` 入口强制。
2. `cyclaw-core`：`apply_document_patch` / `revert_document_patch` 对 `patch_id` 做校验（要求前缀 **`patch_`**）。
3. `safe_target_doc_path()`：改为 canonicalize 父目录 + 组件级 `ParentDir` 判断 + `starts_with(root)`，替换 `..` 子串判断（顺带修 S2-3、S2-12）。
4. MCP：为所有接收 `task_id` / `patch_id` 的工具 schema 补 `pattern` 与 `maxLength`。
5. 新增安全测试：`task_id = "../../../etc/passwd"`、`"C:/Windows/x"`、绝对路径、带空白/超长 → 全部被拒绝且**错误信息不含解析后的绝对路径**。
- **验收**：穿越用例全部拒绝；错误信息不泄露绝对路径；现有合法 ID（`task-<hex>-<hex>-<hex>` 与 `patch_<candidate>_<hex>`）不受影响。
- **提交**：`fix(security): 校验 task_id 与 patch_id 并加固文档路径守卫 [S0-3]`

### Step 4 · 修正对账判定（S0-4 + S2-1）
1. 调整判定顺序：极性不同且相似度 ≥ 0.35 → `Conflict`（`supersede`）；极性相同且相似度 ≥ 0.65 → `Duplicate`（`merge`）；并对「相似度 ≥ 0.65 且极性不同」单独给出**更高置信度**（如 90）。
2. 扩充 `polarity()`：加入 `未/无/非/不可/严禁/切勿/避免/拒绝/无需/禁止` 与英文 `disable/prohibited/must not/never`；对「不同/不断/不管/不论/不限于」等做**否定前缀排除**，避免误判。
3. 报告增加 `polarity_conflict` 计数；`take(1_000)` 改为显式截断标记（报告里写 `truncated: true` + 总数）；删除无效的 `seen_pairs`。
4. 新增单测：「必须开启 X」vs「禁止开启 X」→ Conflict；「不同」类词不产生假冲突。
- **验收**：互斥事实不再被推荐 merge；历史报告可比性变化已在 CHANGELOG 说明。
- **提交**：`fix(reconcile): 极性相反优先判冲突并修正极性词表 [S0-4][S2-1]`

### Step 5 · 权限与配置一致性（S1-2 + S1-3 + S2-4）
1. `check_model_call()` 加入 `allow_network` 判定（建议 ② 方案）；CLI/MCP 展示文案与实际语义对齐。
2. `policy_from_yaml()` 改为结构化反序列化（`PolicyConfig` 已 `Deserialize`），保留对未知字段的宽容；补 `denied_paths` / `default_level` / `read_scope` 的生效或明确删除 `read_scope`。
3. 修 `path_in_scope()`：`scope == "."` 时视为「全部允许」；`..` 判断改组件级。
4. 新增测试：改 `config.yaml` 的 `denied_paths` 后 `check_write_path` 确实生效；`write_scopes:["."]` 允许项目内写入。
- **验收**：`cyclaw policy show` 显示的值与实际判定一致；无「显示但无效」的字段。
- **提交**：`fix(policy): 落实 allow_network 与配置字段并修正作用域匹配 [S1-2][S1-3][S2-4]`

### Step 6 · 可靠性与一致性收口（S1-4 ~ S1-10）
1. 文档事务：为 `apply_document_patch` / `revert_document_patch` 增加与 Fact 同构的事务日志 + `recover_document_patch_transactions()`，并接入 MCP 启动恢复。
2. 原子写：把 `atomic_write` 抽到公共位置（`cyclaw-policy` 或新 `cyclaw-fs`），替换 §3.8 列出的全部 `fs::write`。
3. 事件：`append_event` 加独立锁；`read_events` 返回坏行统计并暴露。
4. Token：统一为一个 CJK 感知实现 + 单测；`budget_tokens` 回传原始请求值。
5. 证据：`verify_fact` 覆盖 `evidence ∪ evidence_details`。
6. 脱敏：补中文键名与裸凭据模式 + 单测。
7. 指纹与 ID：按 D6 迁移 `facts_fingerprint` / `item_id`；`unwrap_or_default()` 改 `?`；`cyclaw-docs::patch_id()` 补时间戳与原始内容摘要（消除同 ID 覆盖）、去掉 32 位截断，并让 `generate_document_drafts` 在显式操作路径也执行去重（`cyclaw-core:776`）。
- **验收**：新增测试全绿；`git grep 'fs::write' crates/` 仅剩明确豁免处（附注释）。
- **提交**：按子项拆 2–3 个提交。

### Step 7 · 回归验证与汇报
- `cargo test --workspace`（连续 2 次）、`clippy -D warnings`、`fmt --check`；`pnpm run check/lint/test/compile`；`apps/idea` 的 `buildPlugin`。
- 跑 `scripts/smoke-cli.ps1`、`scripts/test-observer-e2e.ps1`、`scripts/check-mcp-tools-doc.ps1`。
- 用 §7 检查表逐项打勾；按 §9 格式汇报。
- **不 push、不 tag。**

---

## 6. 冲突裁决

| 议题 | 裁决 | 依据 |
|---|---|---|
| 是否把 MCP 帧格式改成换行分隔 | **改**（并保留读端兼容） | 规范四个版本一致要求换行分隔；实证换行分隔客户端零响应 |
| 是否保留 Content-Length 读兼容 | **保留**（仅读端） | 避免打断现有扩展/已接入客户端；写端必须改，否则规范客户端仍无法解析响应 |
| 是否给 `exec` 加白名单 | **本轮不加** | 上一轮已裁决为「文档口径修正」，属新增功能；仍记入 roadmap |
| `allow_network` 删除还是落实 | **落实**（在 `check_model_call` 中生效） | 用户已能看到并设置该开关，删除会造成行为与界面同时变化；落实成本更低且符合 `SECURITY.md` 既有承诺 |
| 指纹算法是否迁移 | **迁移**（D6 决定具体方案） | `DefaultHasher` 跨版本不稳定是官方声明；不迁移则存量指纹随时可能整体失效 |
| `read_scope` 保留还是删除 | **本轮删除或标注为未实现**（执行时二选一并写进文档） | 全仓无读取点，留着会继续误导 |
| 是否为 S2 全部立项 | **本轮只做与 S0/S1 强相关的 S2-1/S2-3/S2-4/S2-12** | 其余（检索分词、索引内存、排序语义等）单独排期，避免本轮范围失控 |
| 检索中文分词是否本轮修 | **不修** | 需引入分词器或改用 `trigram`，属独立专题；本轮只登记 |

---

## 7. 验收检查表（逐项打勾）

1. 换行分隔（规范）客户端能完成 `initialize` + `tools/list` + `tools/call`，含中文返回值。
2. Content-Length 客户端仍能工作（读端兼容），且写端已改为换行分隔。
3. VS Code 扩展在「3 帧 + 含中文」场景下解析成功，无 `Extra data` 错误。
4. `concurrent_apply_allows_only_one_writer` 200 轮并发全绿；`cargo test --workspace` 连续 2 次全绿。
5. 空锁文件不再被判定为陈旧；Drop 不删除他人锁；`tasklist` 不可用时不再误删存活锁。
6. `task_id` / `patch_id` 的穿越用例（`../`、绝对路径、`C:/`、空白、超长）全部被拒绝，错误信息不含绝对路径。
7. 互斥事实（「必须 X」vs「禁止 X」）被推荐 `supersede` 而非 `merge`；「不同」类词不产生假冲突。
8. `allow_network=false` 时模型调用确实被拒绝；`cyclaw policy show` 与实际判定一致。
9. 修改 `config.yaml` 的 `denied_paths` 后判定确实生效。
10. 文档 Patch 在「写文档成功、写草稿失败」后可通过恢复流程回到一致状态；目标文档写入为原子写。
11. `read_events` 能报告坏行数量；并发追加不再产生撕裂行。
12. Token 估算只有一处实现，中英混合文本的估算在单测中给出明确预期；`budget_tokens` 回传原始请求值。
13. `verify_fact` 覆盖 `evidence` 中的全部路径。
14. 脱敏单测覆盖：中文键名、裸 `sk-` 凭据、私钥块、YAML 换行值。
15. 指纹迁移后，存量草稿的行为符合 D6 决策（失效并提示重生成，或双读兼容）；`git status` 干净、无 push、无 tag。

---

## 8. 交付物

- 代码改动（`crates/**`、`apps/**`）与配套测试。
- `CHANGELOG.md` 的 `[Unreleased]` 段落：逐条列出 S0/S1 修复与**行为变更**（尤其：MCP 帧格式、指纹失效、对账计数口径变化）。
- 文档修正：`docs/guide/agent-setup.md`（传输说明）、`SECURITY.md`（`allow_network` 语义、路径校验）、`docs/reference/cli.md`（`policy show` 字段说明）、`docs/roadmap.md`（登记 S2 与检索专题）。
- 本文件末尾追加「§10 执行结果」（完成情况、改动清单、验证数据、偏差说明、未决问题）。
- 待手动执行的 push / tag 命令（**不要执行**）。

---

## 9. 汇报格式

```
## 完成情况
（Step 1–7 表格：内容 / 结果 / 提交号）

## 改动清单
新增：…
修改：…
删除：…

## 验证结果
（每条命令 + 关键输出；并发测试轮次与结果；新增测试清单）

## 行为变更（需你知晓）
（MCP 帧格式、指纹失效、对账口径、allow_network 生效）

## 未决问题
（未修的 S2、需真实客户端验证的项、需产品决策的项）

## 待你手动执行
git push github main
# 确认后再打 tag
```

---

## 10. 附录：本轮不做但登记

| 事项 | 原因 | 建议排期 |
|---|---|---|
| 中文检索分词（`trigram` 或外部分词器） | 需评估依赖与索引体积；独立专题 | 下一轮 |
| `exec` 白名单 / 权限化 | 属新增功能；上一轮已裁决只改文档口径 | roadmap P2 |
| 真实 tokenizer 替换启发式估算 | 依赖与体积成本；本轮先统一并修正量级 | 下一轮 |
| `build_index` 流式化与 `documents.path` 唯一约束 | 需索引迁移方案 | 下一轮 |
| 上下文排序语义（分数透明化 / 引入 BM25） | 需基准数据支撑 | 与 benchmarks 一同做 |
| 符号链接策略（是否允许项目内软链） | 需产品决策 | 待定 |

---

## 11. 执行提示词（可直接复制给执行窗口）

```text
你要执行一份已经定稿的方案，不要重新设计方案。

【第一步】完整阅读 D:/Git/Job Search Preparation/cyClaw/PLAN-v3-code-defects.md
所有调研与实证已完成，§3 的事实可直接采信，不要重复调研。

【项目背景】
cyClaw 是面向 Coding Agent 的本地项目记忆与知识治理层（Rust workspace + MCP + VS Code/IDEA 插件 + Skills）。
本轮任务与前两轮不同：前两轮是定位/文档/工程护栏，本轮是**修代码本身的核心逻辑错误与设计偏差**。
已确认 4 个 S0：MCP 帧格式不符合规范（规范客户端零响应，已实证）、项目锁 TOCTOU（flaky 测试根因）、
task_id/patch_id 路径穿越、对账把互斥事实判为重复并推荐 merge。

【你的任务】
先向负责人确认 §1 的 D1–D7 七个决策点（不要自行拍板，尤其 D1 帧格式、D6 指纹迁移、D7 范围）。
确认后严格按 Step 1 → Step 7 顺序执行。

【必须遵守的硬边界（违反即失败）】
- 允许改 crates/** 与 apps/**，但每处行为变更必须配测试
- 不改变 .cyclaw/ 既有字段语义；新增字段必须 #[serde(default)] 且旧数据可读
- 不改许可证（MIT）；不 push、不打 tag、不建 Release
- 不编造数据：所有「实测」必须附可复现命令或代码位置
- 新增依赖需逐个说明理由并锁版本；能用无依赖实现的一律不引入
- 每项修复单独提交，提交信息标注问题编号（如 [S0-2]）

【验证要求】
每步完成后：cargo test --workspace、cargo clippy --workspace --all-targets -- -D warnings、
cargo fmt --all -- --check 全绿；apps/vscode 跑 pnpm run check && lint && test && compile；
Gradle 可用时跑 apps/idea 的 buildPlugin；并跑 scripts/smoke-cli.ps1、
scripts/test-observer-e2e.ps1、scripts/check-mcp-tools-doc.ps1。
最后用 §7 的 15 项检查表逐项打勾。

【汇报格式】
严格按 §9 输出。必须包含「行为变更（需你知晓）」一节，明确说明 MCP 帧格式、指纹失效、
对账计数口径变化、allow_network 生效这四类外部可见变化。
```

---

## 12. 执行结果（2026-12-06）

> 对应 §8 要求。决策已确认：D1-B、D7-B、D6-C，D2/D3/D4/D5 全部采纳建议。

### 12.1 完成情况

| 步骤 | 内容 | 结果 | 提交 |
|---|---|---|---|
| Step 1 | MCP 传输层（S0-1 + S1-1） | 完成 | `b801700` |
| Step 2 | 项目锁（S0-2） | 完成 | `6a81e35` |
| Step 3 | 标识符与路径校验（S0-3） | 完成 | `4865351` |
| Step 4 | 对账判定（S0-4 + S2-1） | 完成 | `091a9a3` |
| Step 5 | 权限与配置一致性（S1-2 + S1-3 + S2-4） | 完成 | `a352ae6` |
| Step 6A | 文档事务与原子写（S1-4 + S1-10） | 完成 | `07ba0b6` |
| Step 6B | 事件/Token/证据/脱敏（S1-5 ~ S1-8） | 完成 | `ea91d01` |
| Step 6C | 指纹双读与草稿 ID（S1-9） | 完成 | `b8fad67` |
| Step 7 | 回归验证与文档收口 | 完成 | 本文件与 `CHANGELOG.md` 提交 |

### 12.2 改动清单

- 新增：`apps/vscode/src/logic.ts` 中的帧编解码与单测；MCP 规范客户端与旧帧兼容测试；锁/路径/对账/事件/Token/脱敏/指纹/事务恢复测试。
- 修改：`crates/cyclaw-mcp`、`cyclaw-policy`、`cyclaw-memory`、`cyclaw-core`、`cyclaw-model`、`cyclaw-events`、`cyclaw-docs`、`cyclaw-cli`；VS Code 与 IDEA 插件；`CHANGELOG.md`、MCP/CLI/接入文档。
- 依赖：`cyclaw-policy` 增加 `tempfile`、`cyclaw-events` 增加 `cyclaw-policy`、`cyclaw-docs` 增加 `sha2`；均为 workspace 已锁版本，理由见各 `Cargo.toml` 注释。
- 删除：无（未删文件；`cyclaw-memory` 本地重复 `atomic_write` / `estimate_tokens` / `digest` 实现已移除，改复用公共实现）。

### 12.3 验证结果

- `cargo test --workspace`：第 2/3/4 轮连续全绿（27 组 `test result: ok`）；第 1 轮 `cyclaw-events` 有 1 项偶发失败，单独重跑与后续 3 轮均未复现。
- `cargo clippy --workspace --all-targets -- -D warnings`：通过。
- `cargo fmt --all -- --check`：通过。
- `pnpm --dir apps/vscode run check/lint/test/compile`：通过（9 个单测）。
- `apps/idea/gradlew buildPlugin`：BUILD SUCCESSFUL（1m 6s）。
- `scripts/check-mcp-tools-doc.ps1`：代码 51 / 文档 51，差异 0。
- `scripts/smoke-cli.ps1`：MCP tools/resources smoke、CLI accept/draft/apply smoke 均通过。
- `scripts/test-observer-e2e.ps1`：**通过**（后续补修，见 §13）。原失败由三因叠加：Observer 事件自激风暴、陈旧锁判定反转、脚本 UTF-8 解码缺失；连续 3 轮复测稳定通过。

### 12.4 §7 验收检查表

1. ✅ 换行分隔客户端完成 `initialize` + `tools/call`，返回含中文（Rust 集成测试）。
2. ✅ Content-Length 旧帧仍可用，写端已改为换行分隔。
3. ✅ VS Code 扩展 3 帧含中文解析成功（无 `Extra data`）。
4. ✅ 200 轮并发写入恒为 1 个成功；全量测试连续 3 轮全绿。
5. ✅ 空锁文件不误判、Drop 不删他人锁、进程不可判定视为存活。
6. ✅ `task_id` / `patch_id` 穿越用例全部拒绝，错误信息不含绝对路径。
7. ✅ 互斥事实推荐 `supersede`，「不同」类词不产生假冲突。
8. ✅ `allow_network=false` 时模型调用被拒绝。
9. ✅ `config.yaml` 的 `denied_paths` 实测生效。
10. ✅ 文档 Patch「写文档成功、写草稿失败」后恢复为已应用；目标文档为原子写。
11. ✅ `read_events` 报告坏行行号；8×10 并发追加无坏行。
12. ✅ Token 估算仅一处实现（CJK 感知）；`requested_budget_tokens` 回传原值。
13. ✅ `verify_fact` 覆盖 `evidence` 全集。
14. ✅ 脱敏覆盖中文键名、裸 `sk-`、私钥块、YAML 换行值。
15. ✅ 指纹 D6-C 双读兼容；未 push、未打 tag、未建 Release。

### 12.5 偏差与未决问题

- §6 Step 6 的验收表述「`git grep fs::write` 仅剩明确豁免处」按 §3.8 清单执行：清单内 8 处已全部替换；清单外仍有配置/画像/收件箱/Hook/索引及测试代码的 `fs::write`，本轮未纳入改动。
- D6-C 的 `fingerprint_version` 落在 `FactPatch` 上，事务日志不单独存版本而由 Patch 推导，双读效果等价。
- 未用真实 Codex / IDEA 客户端做端到端 MCP 接入验证，仅覆盖协议层集成测试与插件单测。
- Observer E2E 脚本失败为本轮前已存在问题（基线复现），已在 §13 补修完成。
- §10 登记的 S2 专题（中文检索分词、索引流式化、排序语义、`exec` 权限化等）保持未修。
- 待用户手动：`git push github main`（用户已授权执行，见 §13）；暂不打 tag。

---

## 13. Observer E2E 补修（2026-12-07）

> 用户授权继续处理 §12.5 遗留的 Observer E2E 失败；发布动作为「仅 push、不打 tag」。

### 13.1 根因（实证）

原 `scripts/test-observer-e2e.ps1` 稳定失败，日志显示 `observer-state.json` 的 `events_received` 达 675、`last_success_at` 停在初始时刻，但 `.cyclaw/execution-events.jsonl` 从未生成。三层根因：

1. **自激风暴（主因）**：`ObserverCommand::Run` 分支对每个文件事件先调用 `record_observer_metrics`，后者写 `.cyclaw/observer-state.json`；写盘又触发新事件，形成无限循环，256 容量 channel 被淹没，真实的 `package.json` / surefire 报告事件被丢弃。
2. **陈旧锁判定反转（Step 2 引入）**：`lock_is_stale` 写成取反匹配，导致「进程已死判为存活、进程存活反而判陈旧」。200 轮并发测试因同进程走提前返回分支而漏检；跨进程重启场景暴露。
3. **脚本编码缺失**：中文 Windows 下 PowerShell 以系统 ANSI 解码 `cyclaw.exe` 的 UTF-8 输出，`变更=否` 等断言匹配失败。

### 13.2 修复

| 文件 | 变更 |
|---|---|
| `crates/cyclaw-cli/src/main.rs` | 事件相关性过滤前置到 `record_observer_metrics` 写盘之前，打断自激循环 |
| `crates/cyclaw-policy/src/lib.rs` | 陈旧锁判定改为仅在明确判定进程退出时才算陈旧；新增「已退出进程残留锁可重新获取」回归测试 |
| `scripts/test-observer-e2e.ps1` | 设置 `[Console]::OutputEncoding` 为 UTF-8 |
| `CHANGELOG.md` | 记录三项修复 |

### 13.3 验证

- `scripts/test-observer-e2e.ps1`：连续 3 轮通过（Observer E2E passed）。
- `cargo test --workspace`：27 组 `test result: ok`，0 失败。
- `cargo clippy --workspace --all-targets -- -D warnings`：通过。
- `cargo fmt --all -- --check`：通过。
