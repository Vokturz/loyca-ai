# Rust Backend Architecture

## Overview

The Rust backend handles all core functionality: screen capture, LLM integration, database operations, ML training, and system interactions.

## Module Structure

```
src-tauri/src/
├── main.rs                    # Entry point (minimal, delegates to lib.rs)
├── lib.rs                     # Tauri command handlers & app setup
├── constants.rs               # Application constants
├── helpers.rs                 # Utility functions
├── logging.rs                 # Logging configuration
├── background_tasks.rs        # Screenshot & intention analysis loops
├── window_manager.rs          # OS window detection & screen capture
├── ocr.rs                     # OCR functionality
├── contextual_bandit/         # Reinforcement learning system
│   ├── mod.rs
│   ├── context.rs             # Feature extraction & rewards
│   ├── neural_ucb_diag.rs     # Neural UCB algorithm
│   ├── manager.rs             # Training coordinator
│   ├── notifications.rs       # Avatar notifications
│   └── tests.rs              # Unit tests
├── embedding/                 # Text embeddings
│   ├── mod.rs
│   └── service.rs            # Embedding model wrapper
├── llm/                       # LLM integrations
│   ├── mod.rs
│   ├── client.rs              # Generic OpenAI-compatible client
│   ├── model.rs               # Request/response types
│   ├── chat.rs                # Chat interface
│   ├── image_analysis.rs      # Screenshot analysis with VLM
│   ├── user_intention.rs      # User state detection
│   ├── suggestions.rs         # Assistance suggestions
│   ├── system_prompts.rs      # Prompt templates
│   ├── mcp_client.rs          # MCP client (external tools)
│   ├── mcp_server.rs          # MCP server (expose context)
│   └── local_tools.rs         # Built-in tools
└── sql/                       # Database layer
    ├── mod.rs
    ├── main.rs                # Connection management
    ├── model.rs               # Rust structs for DB models
    ├── error.rs               # Database errors
    └── queries/               # Query modules
        ├── screenshots.rs
        ├── apps.rs
        ├── user_intentions.rs
        ├── conversations.rs
        ├── config.rs
        └── bandit.rs
```

## Key Design Patterns

### 1. Tauri Commands

All frontend-callable functions are Tauri commands in `lib.rs`:

```rust
#[tauri::command]
async fn my_command(
    state: State<'_, AppState>,
    param: String,
) -> Result<ResponseType, String> {
    // Implementation
    Ok(response)
}

// Register in setup
fn build_app() -> tauri::App {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            my_command,
            // ... other commands
        ])
        .setup(|app| {
            // Initialize AppState
            Ok(())
        })
        .run(tauri::generate_context!())
}
```

**Error Handling**: Return `Result<T, String>` where `String` is the error message sent to frontend.

### 2. Shared State

`AppState` holds shared resources:

```rust
pub struct AppState {
    db: Arc<Mutex<Connection>>,
    llm_client: Arc<LlmClient>,
    embedding_model: Arc<EmbeddingModel>,
    bandit_manager: Arc<Mutex<BanditManager>>,
    mcp_client_manager: Arc<McpClientManager>,
}
```

**Access in Commands**:
```rust
#[tauri::command]
async fn my_command(state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    // Use db...
    Ok(())
}
```

### 3. Background Tasks

Long-running tasks use `tokio::spawn`:

```rust
#[tauri::command]
async fn start_analysis(app_handle: AppHandle) -> Result<(), String> {
    tokio::spawn(async move {
        loop {
            // Analysis logic
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    });
    
    Ok(())
}
```

**Cancellation**: Store task handles in state for graceful shutdown.

### 4. Database Transactions

Always use transactions for multi-step operations:

```rust
pub fn complex_operation(db: &Connection) -> Result<()> {
    let tx = db.transaction()?;
    
    tx.execute("INSERT INTO ...", params![...])?;
    tx.execute("UPDATE ...", params![...])?;
    
    tx.commit()?;
    Ok(())
}
```

### 5. Error Handling

**Custom Errors** (using `thiserror`):
```rust
#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("API request failed: {0}")]
    RequestFailed(String),
    
    #[error("Invalid response format")]
    InvalidResponse,
    
    #[error("Model not configured")]
    NotConfigured,
}

// Convert to String for Tauri commands
impl From<LlmError> for String {
    fn from(err: LlmError) -> Self {
        err.to_string()
    }
}
```

**Ad-hoc Errors** (using `anyhow`):
```rust
use anyhow::{Context, Result};

fn may_fail() -> Result<String> {
    let file = std::fs::read_to_string("path")
        .context("Failed to read file")?;
    Ok(file)
}
```

### 6. Logging

Use `tracing` macros:

```rust
use tracing::{debug, info, warn, error};

info!("Starting screenshot analysis");
debug!("RMS score: {}", score);
warn!("Screenshot capture failed, retrying...");
error!("Database error: {}", err);
```

**Configure via `RUST_LOG`**:
```bash
RUST_LOG=loyca_ai=debug,reqwest=info pnpm tauri dev
```

### 7. Async Runtime

Tokio is the async runtime. Use `tokio::spawn` for background tasks:

```rust
// Spawn task
let handle = tokio::spawn(async {
    // Async work
});

// Wait for completion
let result = handle.await?;
```

**Blocking Work**: Use `spawn_blocking` for CPU-intensive tasks:
```rust
let result = tokio::task::spawn_blocking(|| {
    // Heavy computation
    compute_embedding(data)
}).await?;
```

## Module Details

### `contextual_bandit/`

**Purpose**: Reinforcement learning system for assistance decisions.

**Key Files**:
- `neural_ucb_diag.rs`: Core ML algorithm (neural network + UCB)
- `context.rs`: Feature extraction and reward computation
- `manager.rs`: Training loop and weight persistence

**See**: `docs/CONTEXTUAL_BANDIT.md`

---

### `embedding/`

**Purpose**: Generate text embeddings for semantic search.

**Model**: `sentence-transformers/all-MiniLM-L6-v2` (384-dim)

**Usage**:
```rust
let embedding_model = EmbeddingModel::new()?;
let embedding = embedding_model.embed("search query")?;
```

---

### `llm/`

**Purpose**: All LLM-related functionality.

**Key Modules**:
- **client.rs**: Generic HTTP client for OpenAI-compatible APIs
  - Supports streaming
  - Tool calling
  - Vision models
- **chat.rs**: Chat conversation management
- **image_analysis.rs**: VLM-based screenshot analysis
- **user_intention.rs**: User state detection
- **mcp_client.rs**: Connect to external MCP servers
- **mcp_server.rs**: Expose context to external clients

**See**: `docs/SCREEN_ANALYSIS.md`, `docs/USER_INTENTION.md`, `docs/MCP_INTEGRATION.md`

---

### `sql/`

**Purpose**: Database layer with rusqlite + sqlite-vec.

**Organization**:
- `main.rs`: Connection pool, initialization, migrations
- `model.rs`: Rust structs matching DB schema
- `queries/`: One module per table/domain
  - Each module has CRUD functions
  - Use prepared statements

**Example**:
```rust
// queries/screenshots.rs
pub fn insert(
    db: &Connection,
    screenshot: &Screenshot,
) -> Result<()> {
    db.execute(
        "INSERT INTO screenshots (id, image_path, description, category, keywords, timestamp)
         VALUES (?, ?, ?, ?, ?, ?)",
        params![
            screenshot.id,
            screenshot.image_path,
            screenshot.description,
            screenshot.category,
            screenshot.keywords,
            screenshot.timestamp,
        ],
    )?;
    Ok(())
}

pub fn get_recent(
    db: &Connection,
    limit: usize,
) -> Result<Vec<Screenshot>> {
    let mut stmt = db.prepare(
        "SELECT * FROM screenshots ORDER BY timestamp DESC LIMIT ?"
    )?;
    
    let screenshots = stmt.query_map([limit], |row| {
        Ok(Screenshot {
            id: row.get(0)?,
            image_path: row.get(1)?,
            description: row.get(2)?,
            category: row.get(3)?,
            keywords: row.get(4)?,
            timestamp: row.get(5)?,
        })
    })?.collect::<Result<Vec<_>, _>>()?;
    
    Ok(screenshots)
}
```

**See**: `docs/DATABASE_SCHEMA.md`

---

### `window_manager.rs`

**Purpose**: Cross-platform window detection and screen capture.

**Platform-Specific Code**:
```rust
#[cfg(target_os = "windows")]
use winapi::um::winuser::GetForegroundWindow;

#[cfg(target_os = "macos")]
use core_graphics::window::CGWindowListCreateImage;

#[cfg(target_os = "linux")]
use x11::xlib::XGetWindowProperty;
```

**Main Functions**:
- `get_focused_window_info()`: Get active window title + process
- `capture_focused_window()`: Screenshot of active window
- `update_app_focus_time()`: Track time spent in apps

---

### `background_tasks.rs`

**Purpose**: Long-running loops for screen analysis and user intention detection.

**Tasks**:
1. **Screenshot Analysis Loop**: Capture, compare, analyze, store
2. **User Intention Loop**: Gather context, analyze, trigger bandit

**Example**:
```rust
pub async fn start_background_tasks(app_handle: AppHandle) {
    tokio::spawn(screenshot_analysis_loop(app_handle.clone()));
    tokio::spawn(user_intention_loop(app_handle.clone()));
}
```

---

## Performance Considerations

### 1. Database Connection Pool

Use `Arc<Mutex<Connection>>` for shared access:
```rust
let db = Arc::new(Mutex::new(initialize_database()?));
```

**Warning**: SQLite doesn't support true concurrent writes. Keep critical sections small.

### 2. Model Caching

Load ML models once and share:
```rust
let embedding_model = Arc::new(EmbeddingModel::new()?);
```

### 3. Streaming Responses

For LLM chat:
```rust
let mut stream = llm_client.chat_completion_stream(...).await?;
while let Some(chunk) = stream.next().await {
    app_handle.emit("chat-chunk", chunk)?;
}
```

### 4. Image Compression

Compress screenshots before sending to VLM:
```rust
let compressed = compress_image_to_jpeg(&screenshot, 80)?;
```

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_feature_extraction() {
        let context = BanditContext { ... };
        let features = context.to_feature_vector();
        assert_eq!(features.len(), EXPECTED_DIM);
    }
    
    #[tokio::test]
    async fn test_async_function() {
        let result = my_async_fn().await;
        assert!(result.is_ok());
    }
}
```

**Run Tests**:
```bash
cd src-tauri
cargo test
```

### Integration Tests

(Not currently implemented, but recommended structure):
```
src-tauri/
└── tests/
    ├── integration_test.rs
    └── common/
        └── mod.rs  # Shared test utilities
```

## Build Optimization

### Development Profile

Optimize ML dependencies even in debug mode (see `Cargo.toml`):
```toml
[profile.dev.package.rten-tensor]
opt-level = 3
[profile.dev.package.rten]
opt-level = 3
```

### Release Build

```bash
pnpm tauri build
```

**Output**: `src-tauri/target/release/bundle/`

## Common Patterns

### Adding a New Tauri Command

1. **Define Function**:
```rust
#[tauri::command]
async fn my_new_command(
    state: State<'_, AppState>,
    param: String,
) -> Result<MyResponse, String> {
    // Implementation
    Ok(MyResponse { ... })
}
```

2. **Register**:
```rust
.invoke_handler(tauri::generate_handler![
    my_new_command,
    // ... existing commands
])
```

3. **Call from Frontend**:
```typescript
import { invoke } from '@tauri-apps/api/core';
const result = await invoke<MyResponse>('my_new_command', { param: 'value' });
```

### Adding Database Schema

1. **Update `sql/main.rs::initialize_database()`**:
```rust
conn.execute(
    "CREATE TABLE IF NOT EXISTS my_table (...)",
    [],
)?;
```

2. **Add Model in `sql/model.rs`**:
```rust
#[derive(Debug)]
pub struct MyModel {
    pub id: String,
    pub data: String,
}
```

3. **Create Query Module `sql/queries/my_table.rs`**:
```rust
pub fn insert(db: &Connection, item: &MyModel) -> Result<()> { ... }
pub fn get(db: &Connection, id: &str) -> Result<MyModel> { ... }
```

4. **Export in `sql/mod.rs`**:
```rust
pub mod my_table;
```

## Debugging

### Print Debugging

```rust
println!("Value: {:?}", value);
dbg!(value);
```

### Logging

```bash
RUST_LOG=debug pnpm tauri dev
```

### Database Inspection

```bash
sqlite3 ~/.loyca-ai/loyca.db
.tables
SELECT * FROM screenshots LIMIT 10;
```

## Related Documentation

- `docs/DATABASE_SCHEMA.md` - Database structure
- `docs/CONTEXTUAL_BANDIT.md` - ML system
- `docs/SCREEN_ANALYSIS.md` - Screenshot pipeline
- `docs/USER_INTENTION.md` - User state detection
- `docs/MCP_INTEGRATION.md` - MCP client/server

---

**Last Updated**: 2026-01-17
