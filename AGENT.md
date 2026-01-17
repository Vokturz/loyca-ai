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
│   │   ├── types/                # TypeScript type definitions
│   │   └── utils/                # Utility functions
│   ├── app.css                   # Global styles (Tailwind CSS)
│   └── app.html                  # HTML template
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── contextual_bandit/   # ML-based decision system
│   │   ├── embedding/           # Text similarity & embeddings
│   │   ├── llm/                 # LLM integration & MCP
│   │   ├── sql/                 # Database operations
│   │   ├── background_tasks.rs  # Screen analysis loops
│   │   ├── lib.rs               # Tauri command handlers
│   │   ├── ocr.rs               # OCR functionality
│   │   └── window_manager.rs    # OS window detection
│   ├── Cargo.toml               # Rust dependencies
│   └── tauri.conf.json          # Tauri configuration
├── static/                       # Static assets & icons
└── docs/                         # Additional documentation
```

## Architecture

### Core Systems

1. **Screen Analysis Pipeline** (`src-tauri/src/background_tasks.rs`)
   - Captures screenshots at intervals
   - Analyzes images using Vision Language Models (VLMs)
   - Detects context changes via RMS image comparison
   - See: `docs/SCREEN_ANALYSIS.md`

2. **User Intention Detection** (`src-tauri/src/llm/user_intention.rs`)
   - Determines user state (flowing, struggling, idle, focused, etc.)
   - Uses few-shot prompting with LLMs
   - Triggers contextual bandit for assistance decisions
   - See: `docs/USER_INTENTION.md`

3. **Contextual Bandit System** (`src-tauri/src/contextual_bandit/`)
   - Neural UCB-Diagonal algorithm (Zhou et al. 2019)
   - Learns when to offer assistance based on user feedback
   - Adapts behavior through reward signals
   - See: `docs/CONTEXTUAL_BANDIT.md`

4. **MCP Integration** (`src-tauri/src/llm/mcp_client.rs`, `mcp_server.rs`)
   - Client: Connects to external MCP servers for tool use
   - Server: Exposes user context, screenshot search, OCR
   - See: `docs/MCP_INTEGRATION.md`

5. **Chat Interface** (`src-tauri/src/llm/chat.rs`, `client.rs`)
   - OpenAI-compatible API client
   - Streaming responses
   - Tool calling support
   - See: `docs/CHAT_SYSTEM.md`

### Data Flow

```
User Activity → Screenshot Capture → Image Analysis (VLM) →
User Intention Detection → Contextual Bandit → Assistance Decision →
[Display Alert | Stay Silent] → User Feedback → Model Training
```

## Development Guidelines

### Backend (Rust)

#### Code Organization

- **Module Structure**: Each major feature has its own module
- **Error Handling**: Use `thiserror` for custom errors, `anyhow` for ad-hoc errors
- **Async**: All I/O operations use `tokio` async runtime
- **Database**: Use prepared statements via `rusqlite`
- **Logging**: Use `tracing` macros (`info!`, `debug!`, `warn!`, `error!`)

#### Key Conventions

1. **Tauri Commands** (`src-tauri/src/lib.rs`)
   - Prefix with `#[tauri::command]`
   - Use `State<T>` for shared state
   - Return `Result<T, String>` or custom error types
   - Example:
     ```rust
     #[tauri::command]
     async fn my_command(
         state: State<'_, AppState>,
         param: String,
     ) -> Result<ResponseType, String> {
         // Implementation
     }
     ```

2. **Database Operations** (`src-tauri/src/sql/`)
   - **queries/**: SQL query modules (screenshots, apps, conversations, etc.)
   - **main.rs**: Connection management, migrations
   - **model.rs**: Rust structs matching DB schema
   - Always use transactions for multi-step operations
   - See: `docs/DATABASE_SCHEMA.md`

3. **LLM Interactions** (`src-tauri/src/llm/`)
   - **client.rs**: Generic OpenAI-compatible client
   - **model.rs**: Request/response types
   - **system_prompts.rs**: System prompt templates
   - Keep prompts in constants or dedicated files
   - Use streaming for better UX
   - See: `docs/LLM_CLIENT.md`

4. **Contextual Bandit** (`src-tauri/src/contextual_bandit/`)
   - **neural_ucb_diag.rs**: Core ML algorithm
   - **context.rs**: Context feature extraction & reward computation
   - **manager.rs**: Training and inference coordination
   - Model weights stored in SQLite as blobs
   - See: `docs/CONTEXTUAL_BANDIT.md`

#### Testing

- Unit tests: `#[cfg(test)]` modules in each file
- Integration tests: `src-tauri/tests/` (if created)
- Run tests: `cargo test --manifest-path=src-tauri/Cargo.toml`

#### Performance Considerations

- OCR and ML models run in background threads
- Use `spawn_blocking` for CPU-intensive work
- Optimize `rten` and `rten-tensor` in dev profile (see Cargo.toml)

### Frontend (Svelte 5)

#### Code Organization

- **Components**: `src/lib/components/` - Use `.svelte` extension
- **Runes**: Svelte 5 uses runes (`$state`, `$derived`, `$effect`)
- **Styling**: Tailwind CSS 4.x via `@tailwindcss/vite`
- **Types**: TypeScript with `.ts` extension

#### Key Conventions

1. **Svelte 5 Runes** (NOT Options API)
   ```svelte
   <script lang="ts">
     let count = $state(0);
     let doubled = $derived(count * 2);
     
     $effect(() => {
       console.log('Count changed:', count);
     });
   </script>
   ```

2. **Tauri Invokes**
   ```typescript
   import { invoke } from '@tauri-apps/api/core';
   
   const result = await invoke<ResponseType>('command_name', {
     paramName: value,
   });
   ```

3. **Component Structure**
   - Use `bits-ui` for accessible primitives
   - Use `lucide-svelte` for icons
   - Follow component naming: `ComponentName.svelte`
   - Props via `$props()` rune
   - See: `docs/SVELTE_COMPONENTS.md`

4. **Styling**
   - Tailwind utilities preferred
   - Custom CSS in `src/app.css` for reusable classes
   - Component-scoped styles in `<style>` block when needed
   - Dark mode support via Tailwind dark: prefix

#### State Management

- **Stores**: Use Svelte stores from `svelte/store` for global state
- **Location**: `src/lib/stores/`
- **Example**: Configuration, user preferences

### Cross-Cutting Concerns

#### Configuration
- User config stored in SQLite `config` table
- API keys, model settings, thresholds
- See schema: `docs/DATABASE_SCHEMA.md`

#### Logging
- **Rust**: Use `tracing` with `RUST_LOG` env var
- **Frontend**: `console.log/error/warn` (minimal logging)

#### Security
- Never expose API keys in frontend
- All sensitive operations in Rust backend
- Use Tauri's IPC for communication

## Common Tasks

### Adding a New Tauri Command

1. Define Rust function in `src-tauri/src/lib.rs` or appropriate module
2. Add `#[tauri::command]` attribute
3. Register in `.invoke_handler()` in `src-tauri/src/lib.rs`
4. Call from frontend via `invoke('command_name', { args })`

### Adding a New Database Table

1. Update schema in `src-tauri/src/sql/main.rs` `initialize_database()`
2. Add Rust model in `src-tauri/src/sql/model.rs`
3. Create query module in `src-tauri/src/sql/queries/`
4. Export module in `src-tauri/src/sql/mod.rs`

### Adding a New Frontend Route

1. Create directory in `src/routes/[route-name]/`
2. Add `+page.svelte` for the page component
3. Optional: `+layout.svelte` for shared layout
4. Optional: `+layout.ts` for data loading

### Extending MCP Server Tools

1. Add tool definition in `src-tauri/src/llm/mcp_server.rs`
2. Implement tool logic in same file
3. Document in README.md and `docs/MCP_INTEGRATION.md`

## Build & Deployment

### Development Build
```bash
pnpm tauri dev
# Opens window with hot reload
```

### Production Build
```bash
pnpm tauri build
# Outputs to src-tauri/target/release/bundle/
```

### Platform-Specific Notes

- **Linux (GNOME)**: Requires Windows-Call extension for focused window detection
- **Linux (Wayland)**: Avatar positioning may vary
- **macOS**: Uses private APIs for window detection
- **Windows**: Standard Win32 APIs

## Key Dependencies

### Rust
- `tauri` v2: Desktop app framework
- `reqwest`: HTTP client for LLM APIs
- `rusqlite`: SQLite database
- `sqlite-vec`: Vector similarity search
- `candle-*`: Neural network framework
- `rmcp`: Model Context Protocol client/server
- `ocrs`: OCR engine
- `screenshots`: Cross-platform screen capture
- `image-compare`: Image similarity

### Frontend
- `svelte` v5: UI framework (runes-based)
- `@sveltejs/kit`: Full-stack framework
- `@tauri-apps/api`: Tauri frontend bindings
- `tailwindcss` v4: Utility-first CSS
- `bits-ui`: Accessible component primitives
- `lucide-svelte`: Icon library
- `marked`: Markdown rendering

## Related Documentation

See `docs/` directory for detailed guides:

- `docs/SCREEN_ANALYSIS.md` - Screenshot capture and analysis
- `docs/USER_INTENTION.md` - User state detection system
- `docs/CONTEXTUAL_BANDIT.md` - Reinforcement learning details
- `docs/MCP_INTEGRATION.md` - MCP client/server usage
- `docs/CHAT_SYSTEM.md` - Chat interface and streaming
- `docs/DATABASE_SCHEMA.md` - SQLite schema and queries
- `docs/LLM_CLIENT.md` - LLM API integration patterns
- `docs/SVELTE_COMPONENTS.md` - Component architecture
- `docs/TOOLS_REFERENCE.md` - Available tools and their usage

## Getting Help

When stuck:
1. Check the relevant doc in `docs/`
2. Search existing code for similar patterns
3. Review Tauri docs: https://tauri.app/
4. Review Svelte 5 docs: https://svelte.dev/docs/svelte/overview

## Contributing Checklist

- [ ] Code follows existing style and conventions
- [ ] Rust code compiles without warnings
- [ ] TypeScript types are correct
- [ ] New features have appropriate logging
- [ ] Database changes are documented
- [ ] Complex logic has explanatory comments
- [ ] User-facing features are accessible
- [ ] Cross-platform compatibility considered

---

**Last Updated**: 2026-01-17  
**For**: LLM coding assistants working on Loyca.ai
