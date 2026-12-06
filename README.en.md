[中文](README.md) | [English](README.en.md)

# cyClaw

> **cyClaw is a local project-memory and knowledge-governance layer for coding agents: it compiles sourced, budgeted context before a task, then turns project changes into auditable, reversible knowledge patches after the task — so documentation stops decaying as AI writes code.**

- Primary repository: [GitHub](https://github.com/qinchuandawang/cyClaw)
- Mirror: [Gitee](https://gitee.com/zhu-chengyuu/cy-claw)
- Current version: `0.2.0` (pre-1.0; MCP tools, CLI flags and the `.cyclaw/` format may still change)
- Status: **no GitHub Release yet** — build from source (see Quick Start below); `0.2.0` is not tagged.
- License: [MIT](LICENSE)

## The problem

1. **Memory is lost between sessions.** Every new agent session re-discovers the same constraints, decisions and pitfalls.
2. **Documentation entropy grows.** Knowledge is only appended — never merged, superseded or deleted.
3. **Context is wasted.** Dumping the whole repository into a prompt lowers signal density and raises cost.

cyClaw watches file, Git and test events in the background and turns them into evidenced project facts. Before a task it compiles only the relevant context; after a task it governs knowledge through diffable, reversible patches instead of appending another document.

```text
task start -> context compilation -> agent execution
          -> fact capture -> conflict and duplication checks -> knowledge governance
          -> reused by the next task
```

## How it compares

| Dimension | cyClaw | CLAUDE.md / AGENTS.md | Cursor Rules | Cloud memory services | repo-map tools |
|---|---|---|---|---|---|
| Data location | Local `.cyclaw/` | Markdown in repo | Repo / editor | Cloud | Local |
| Auto-writes docs | **No**, explicit patch apply | No, manual | No, manual | Varies (not tested) | N/A |
| Governance (merge / supersede / delete) | Five operations as first-class | None | None | Partial (not tested) | None |
| Evidence and auditability | Fact evidence + events + revert | None | None | Varies (not tested) | None |
| Cross-agent reuse | Shared facts via MCP + Skills | Per-tool setup | Editor-bound | Varies (not tested) | Tool-dependent |
| Network dependency | Offline by default | None | None | Required | None |

If you only need a static project description, `CLAUDE.md` / `AGENTS.md` is simpler. If you need real-time shared team memory, this local-first design is not a fit. Full comparison: [Positioning v1.0 §8](docs/positioning.md#8-与替代方案的对比).

## 5-minute quick start

```bash
git clone https://github.com/qinchuandawang/cyClaw.git
cd cyClaw
cargo build -p cyclaw-cli --release
```

In your target Git project:

```powershell
cyclaw init --path <project-path>
cyclaw scan --path <project-path>
cyclaw status --path <project-path>
cyclaw observer run --path <project-path> --once
cyclaw index --path <project-path>
cyclaw search "your question" --path <project-path>
```

Task-memory loop:

```powershell
cyclaw task begin "API refactor" --objective "keep compatibility" --path <project-path>
cyclaw task decision "refunds require idempotency_key" --rationale "avoid duplicate refunds" --evidence src/refund.rs --path <project-path>
cyclaw task failure "client-side retries only" --reason "cannot cover server timeouts" --path <project-path>
cyclaw task context --query "refund compatibility" --budget-tokens 2000 --path <project-path>
cyclaw task reconcile --path <project-path>
cyclaw task close "API refactor complete" --path <project-path>
```

Connect Codex / Claude Code:

```powershell
.\scripts\install-codex-mcp.ps1
.\scripts\install-agent-skills.ps1 -Target Both -ProjectPath "<project-path>"
```

See [Quick start](docs/guide/quickstart.md) and [Agent setup](docs/guide/agent-setup.md).

## Capabilities

- **Rust core + CLI**: scanning, change radar, knowledge inbox, document patches, Fact Ledger, local retrieval.
- **Background Observer**: file events plus Git snapshot confirmation, evidence verification and periodic reconciliation; works whether or not an agent starts MCP.
- **Context compilation**: minimal, sourced context packs bounded by token budget.
- **Five governance operations**: `create` / `update` / `merge` / `supersede` / `delete`, all previewable, appliable and revertible.
- **Agent integration**: stdio MCP, three Skills, Git `pre-commit`, session hooks, VS Code / Cursor and IntelliJ IDEA plugins.
- **Observability and recovery**: traces, model-call details, retry queue, provider fallback and optional dual-role review.

See [CLI reference](docs/reference/cli.md) and [MCP tools](docs/reference/mcp-tools.md).

## Security and boundaries

- Local by default: state, facts, tasks, patches, index and events live in project `.cyclaw/`, which should not be committed.
- Offline by default: model calls and network access require explicit provider configuration; API keys are stored only as environment-variable names or editor secrets.
- Knowledge writes are limited to `docs/` and `.cyclaw/`; no source-code edits. **The MCP server exposes no arbitrary Shell or file-write interface.** The CLI's `cyclaw exec -- <command>` is an explicitly invoked wrapper that only records execution results; it is not guarded by `policy` and is not a sandbox.
- **There is no automatic document-write path**: no `auto` strategy and no `allow_auto_apply_docs`; every write goes through an explicit patch apply guarded by `allow_docs_apply` (off by default).
- All writes keep patches, events and revert paths, traceable through Git diff and `.cyclaw/events.jsonl`.

See [SECURITY.md](SECURITY.md), [PRIVACY.md](PRIVACY.md) and [Positioning v1.0 §13](docs/positioning.md#13-安全与权限边界).

## Documentation

- [Positioning v1.0](docs/positioning.md) — the single source of truth.
- [Docs index](docs/README.md) — categories and reading order.
- [Architecture](docs/architecture.md) / [Roadmap](docs/roadmap.md) / [Benchmarks](docs/benchmarks.md).
- [Positioning audit](docs/positioning-audit-2026-12.md) — findings and evidence behind this refactor.

## Status and roadmap

Currently `v0.x` pre-stable. The core loop, MCP, both editor plugins, observability and reliability are implemented; non-Windows binaries, a desktop client and team collaboration remain out of scope or deferred. See [Roadmap](docs/roadmap.md).

## Contributing and license

Issues, discussions and PRs are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md) first. Report vulnerabilities privately per [SECURITY.md](SECURITY.md).

Released under the [MIT License](LICENSE).
