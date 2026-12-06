# 基准结果

> 状态：现行。最后核对：2026-12-06。
> **样本为仓库自带的最小夹具，不是生产项目；结论仅作功能正确性与数量级参考，不构成压缩收益或性能承诺。**

## 1. 复现方式

```powershell
# 仓库根目录
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\evaluate-task-memory.ps1 -OutputPath .\target\benchmark-result.json
```

脚本会：

1. 构建 `cyclaw` CLI；
2. 在 `target/evaluations/task-memory-<guid>` 创建临时 Git 项目，含 `refund.md` 与一份 300 行的 `docs/refund-policy.md`；
3. 开始第一个任务，记录一条决策、一条失败方案并关闭；
4. 开始第二个任务，编译上下文，记录重复决策并对账；
5. 输出 JSON（同时写入 `-OutputPath`）。

## 2. 运行环境

| 项 | 值 |
|---|---|
| 日期 | 2026-12-06 |
| cyClaw 版本 | 0.2.0 |
| 提交 | `187eebd` |
| Rust | `rustc 1.96.0 (ac68faa20 2026-05-25)` |
| 系统 | Windows（MINGW64_NT-10.0-26200） |
| 夹具 | `target/evaluations/task-memory-0903a2da212e4995a383ed9684dbe8f3`（临时目录，不入库） |

## 3. 实测结果

| 指标 | 结果 | 说明 |
|---|---|---|
| 跨会话决策召回 | `true` | 第二个任务召回了「退款完成后不得重新进入处理中」 |
| 跨会话失败方案召回 | `true` | 召回了「完成状态直接回退到处理中」的失败记录 |
| 上下文事实数 | 2 | `task context` 返回的 `facts.facts` 条数 |
| 上下文文档数 | 1 | `task context` 返回的 `documents` 条数 |
| 估算 token（预算 1000） | 52 | CLI `estimated_tokens` 字段，非分词器实测 |
| 估算 token（预算 16000） | 52 | 同一查询、同一夹具 |
| 上下文压缩比 | 1.0 | 52 / 52；**本夹具下无压缩收益可观测** |
| 新会话恢复耗时 | 144 ms | 从 `task begin` 到 `task context` 返回，含两次进程启动；单次运行，无统计意义 |
| 发现的重复知识 | 1 | 对账报告 `duplicate_count` |
| 发现的冲突知识 | 0 | 对账报告 `conflict_count` |
| 发现的失效知识 | 0 | 对账报告 `stale_count` |

### 原始 JSON

```json
{
  "recalled_decision": true,
  "recalled_failed_approach": true,
  "context_fact_count": 2,
  "context_document_count": 1,
  "estimated_tokens": 52,
  "budget_tokens": 1000,
  "context_budget_16000_tokens": 52,
  "context_compression_ratio": 1.0,
  "session_restore_elapsed_ms": 144,
  "duplicate_count": 1,
  "conflict_count": 0,
  "stale_count": 0
}
```

## 4. 未测量项

| 指标 | 状态 | 原因 |
|---|---|---|
| 重复探索次数 | 未测量 | 需要多会话人工任务样本；当前夹具只验证一次重复事实召回与对账 |
| Patch 接受率 | 未测量 | 夹具尚未生成文档草稿样本；接受率依赖真实人工审阅场景 |

## 5. 结果解读与限制

- **已验证**：跨会话事实与失败方案能被召回；重复事实能被对账发现。
- **未验证**：Token 压缩收益。两个预算下的估算 token 相同（52），说明当前夹具规模太小，或文档片段本身被固定截断；**不能据此得出「上下文编译节省 Token」的量化结论**。
- `estimated_tokens` 是 CLI 的估算字段，不是对具体模型分词器的精确计数。
- 144 ms 为单次墙钟时间，未做多轮统计；含进程启动开销，不代表内部编译耗时。
- 要形成可对外引用的性能主张，需要：真实项目样本、多轮重复实验、有 / 无 cyClaw 上下文的对照任务，以及明确的分词器。

## 6. 与定位指标的关系

[定位 v1.0 §14](positioning.md#14-指标与验证方式) 定义的五项指标中，本基准覆盖三项（上下文 token 压缩比、冲突/失效/重复发现数、新会话恢复耗时）的测量口径，但其中压缩比未观察到差异；另两项明确标注未测量。README 与对外材料不得把本结果表述为性能收益证明。
