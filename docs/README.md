# Documentation Index

## Source of Truth
- **[`../AGENT.md`](../AGENT.md)**: Primary directive. Defines project context, architecture, and coding conventions. **Read this first.**

## Documentation Index

### Core Architecture
| File | Purpose | Key Concepts |
|------|---------|--------------|
| [`RUST_BACKEND.md`](RUST_BACKEND.md) | Backend Architecture | `src-tauri/src/`, `tokio`, `rusqlite`, Threading models |
| [`SVELTE_FRONTEND.md`](SVELTE_FRONTEND.md) | Frontend Architecture | Svelte 5 Runes, Tailwind, Tauri IPC, Stores |
| [`DATABASE_SCHEMA.md`](DATABASE_SCHEMA.md) | Data Layer | SQLite Schema, `sqlite-vec`, Queries, Migrations |

### AI Systems
| File | Purpose | Key Concepts |
|------|---------|--------------|
| [`SCREEN_ANALYSIS.md`](SCREEN_ANALYSIS.md) | Vision Pipeline | `background_tasks.rs`, VLM, XML Parsing, RMS Check |
| [`USER_INTENTION.md`](USER_INTENTION.md) | Intepretation | `user_intention.rs`, Few-Shot, XML Parsing, State Logic |
| [`CONTEXTUAL_BANDIT.md`](CONTEXTUAL_BANDIT.md) | Decision Engine | Neural UCB-Diag, Reward Functions, Context Vectors |

### Integration
| File | Purpose | Key Concepts |
|------|---------|--------------|
| [`MCP_INTEGRATION.md`](MCP_INTEGRATION.md) | Tooling Protocol | MCP Client/Server, `rmcp`, Tool Definitions |

### Reference
| File | Purpose | Key Concepts |
|------|---------|--------------|
| [`QUICK_REFERENCE.md`](QUICK_REFERENCE.md) | Lookup Table | Commands, Common Snippets, SQL Queries |

## Maintenance Rules

1. **Precision**: No hallucinations. Document only what exists.
2. **Sync**: Update docs immediately upon code changes.
3. **Format**: Markdown with high-density information (tables, code blocks).
4. **Introspection**: When reading, prioritize `AGENT.md` for high-level logic and specific `docs/*.md` for implementation details.

---
**Last Updated**: 2026-01-17
