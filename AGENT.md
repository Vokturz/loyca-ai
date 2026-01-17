# AGENT.md - Loyca.ai Development Guide

> **Purpose**: This document provides comprehensive guidance for AI coding assistants working on the Loyca.ai codebase. It complements the [README.md](./README.md) with detailed technical context and conventions.

## Project Overview

Loyca.ai is a desktop AI assistant with contextual awareness built using:
- **Backend**: Rust with Tauri 2.0
- **Frontend**: Svelte 5 with SvelteKit
- **Database**: SQLite with sqlite-vec for vector storage
- **AI/ML**: Candle for neural networks, local LLM inference via OpenAI-compatible APIs

The application analyzes user screen activity to provide intelligent, contextual assistance while prioritizing privacy through local inference.

## Quick Reference

### Development Commands

```bash
# Install dependencies
pnpm install

# Development mode (hot reload)
pnpm tauri dev

# Type checking
pnpm check

# Production build
pnpm tauri build
```

### Project Structure

```
loyca-ai/
├── src/                          # Svelte 5 frontend
│   ├── routes/                   # SvelteKit routing
│   │   ├── +page.svelte          # Main config interface
│   │   └── avatar/               # Floating avatar UI
│   ├── lib/
│   │   ├── components/           # Reusable Svelte components
│   │   ├── stores/               # Svelte stores
│   │   └── utils/                # Utility functions
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── contextual_bandit/    # ML-based decision system
│   │   ├── embedding/            # Text similarity & embeddings
│   │   ├── llm/                  # LLM integration & MCP
│   │   ├── sql/                  # Database operations
│   │   ├── background_tasks.rs   # Screen analysis loops
│   │   ├── lib.rs                # Tauri command handlers
│   │   ├── ocr.rs                # OCR functionality
│   │   └── window_manager.rs     # OS window detection
│   └── tauri.conf.json           # Tauri configuration
└── docs/                         # Additional documentation
```

## Architecture

### Core Systems

1. **Screen Analysis Pipeline** (`src-tauri/src/background_tasks.rs`)
   - **Entry Point**: `start_automatic_screenshots`
   - **Logic**: Captures screenshots, checks similarity (RMS), analyzes via VLM (returning XML), and generates embeddings.
   - **Details**: See `docs/SCREEN_ANALYSIS.md`

2. **User Intention Detection** (`src-tauri/src/llm/user_intention.rs`)
   - **Entry Point**: `start_automatic_intention_analysis`
   - **Logic**: Analyzes recent activity using LLM (returning XML) to determine state (`flowing`, `struggling`, etc.) and keywords.
   - **Details**: See `docs/USER_INTENTION.md`

3. **Contextual Bandit System** (`src-tauri/src/contextual_bandit/`)
   - **Algorithm**: Neural UCB-Diagonal (Zhou et al. 2019)
   - **Logic**: Takes context features and decides between Arm 0 (Silent) and Arm 1 (Assist). Rewards based on user feedback/state.
   - **Details**: See `docs/CONTEXTUAL_BANDIT.md`

4. **MCP Integration** (`src-tauri/src/llm/mcp_client.rs`, `mcp_server.rs`)
   - **Client**: Connects to external MCP servers.
   - **Server**: Exposes tools (`get_user_context`, `semantic_search_screenshots`, `ocr_screenshot`) via HTTP.
   - **Details**: See `docs/MCP_INTEGRATION.md`

5. **Chat Interface** (`src-tauri/src/llm/chat.rs`)
   - **Logic**: OpenAI-compatible API client with streaming and tool calling support.

### Data Flow

```
User Activity → Screenshot Capture → Image Analysis (VLM/XML) →
User Intention Detection (XML) → Contextual Bandit → Assistance Decision →
[Display Alert | Stay Silent] → User Feedback → Model Training
```

## Development Guidelines

### Backend (Rust)

#### Code Organization

- **Commands**: Registered in `src-tauri/src/lib.rs`.
- **Database**: Access via `src-tauri/src/sql/` modules. Uses `rusqlite` and `sqlite-vec`.
- **Async**: `tokio` runtime used throughout.
- **LLM**: Responses are typically parsed from XML tags (`<intention>`, `<keywords>`, etc.) for robustness.

#### Key Patterns

1. **Tauri Commands**
   ```rust
   // src-tauri/src/lib.rs
   #[tauri::command]
   async fn close_app(app_handle: AppHandle) -> Result<(), String> {
       // ...
   }
   ```

2. **Database Queries**
   - Located in `src-tauri/src/sql/queries/`.
   - Always use parameterized queries.
   - See `docs/DATABASE_SCHEMA.md` for schema.

3. **LLM Parsing**
   - Use `helpers::extract_xml_tag_content` to parse model outputs.
   - System prompts typically request XML format.

### Frontend (Svelte 5)

#### Key Conventions

1. **Runes**: Use `$state`, `$derived`, `$effect`, `$props` (Svelte 5).
2. **Commands**: Use `invoke` from `@tauri-apps/api/core`.
   ```typescript
   import { invoke } from '@tauri-apps/api/core';
   await invoke('command_name', { arg: value });
   ```
3. **Styling**: Tailwind CSS 4.x via `@tailwindcss/vite`.
   - See `docs/SVELTE_FRONTEND.md` for detailed structure.

## Documentation Map

Use the following files for specific deep dives:

| Topic | File | Description |
|-------|------|-------------|
| **Database** | `docs/DATABASE_SCHEMA.md` | Tables, indexes, and query patterns. |
| **Screens** | `docs/SCREEN_ANALYSIS.md` | Capture logic, VLM prompts (XML), similarity checks. |
| **Intention** | `docs/USER_INTENTION.md` | User state detection logic, prompts (XML). |
| **Bandit** | `docs/CONTEXTUAL_BANDIT.md` | RL algorithm, reward functions, feature extraction. |
| **MCP** | `docs/MCP_INTEGRATION.md` | Server/Client config, available tools and args. |
| **Rust** | `docs/RUST_BACKEND.md` | Detailed backend structure and modules. |
| **Frontend** | `docs/SVELTE_FRONTEND.md` | Component hierarchy, state management. |

## Common Tasks

### Updating Documentation

If you encounter discrepancies or add new features, you must update the documentation:

1. **Verify Source**: Read the actual code (`src-tauri/src/...`) to ensure accuracy.
2. **Update Topic File**: Edit the matching file in `docs/` (see Documentation Map).
3. **Update Map**: If adding a new documentation file, add it to the **Documentation Map** table in `AGENT.md`.
4. **No Hallucinations**: Only document what currently exists in the codebase.

## Contributing Checklist

- [ ] Code follows existing style (Rust formatted, Svelte 5 runes).
- [ ] New features have appropriate logging (`tracing`).
- [ ] Database changes are reflected in `docs/DATABASE_SCHEMA.md`.
- [ ] LLM prompts use XML output format for reliability.
- [ ] New commands are registered in `lib.rs` and documented.
- [ ] Documentation in `docs/` is up to date.
- [ ] Run `pnpm check` and `cd src-tauri && cargo check` to ensure code quality.

---

**Last Updated**: 2026-01-17
