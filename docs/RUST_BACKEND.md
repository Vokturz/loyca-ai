# Rust Backend Architecture

## Module Map

### Root `src-tauri/src/`
| File | Role | Key Components |
|------|------|----------------|
| `lib.rs` | Entry Point | `#[tauri::command]` registration, `AppState` init, `run()` |
| `main.rs` | Binary Entry | Minimal wrapper calling `lib::run()` |
| `background_tasks.rs` | Async Loops | `start_automatic_screenshots`, `start_automatic_intention_analysis` |
| `window_manager.rs` | OS Interop | `capture_active_window`, `get_active_window_info` |

### Database `src/sql/`
| File | Role | Key Components |
|------|------|----------------|
| `main.rs` | Connection | `init()`, `initialize_database()`, Schema Migrations |
| `model.rs` | Types | Structs mirroring SQL tables (e.g. `Screenshot`, `App`) |
| `queries/*.rs` | Logic | `insert`, `get_recent`, `update` (Transactional, Prepared Statements) |

### LLM Integration `src/llm/`
| File | Role | Key Components |
|------|------|----------------|
| `client.rs` | HTTP Client | `LlmClient` struct, streaming support, `reqwest` wrapper |
| `image_analysis.rs` | VLM Logic | `analyze_image`, `extract_xml_tag_content` |
| `user_intention.rs` | Logic | `analyze_current_user_intention`, XML parsing |
| `chat.rs` | Chat | `call_model` command, history management |
| `mcp_client.rs` | MCP Client | `McpClientManager`, tool execution |
| `mcp_server.rs` | MCP Server | `LoycaServer`, exposed tools implementation |

### ML Systems `src/contextual_bandit/` & `src/embedding/`
| File | Role | Key Components |
|------|------|----------------|
| `neural_ucb_diag.rs` | Algorithm | `NeuralUCBDiag` struct, matrix operations |
| `context.rs` | Features | `BanditContext`, `compute_reward`, `to_tensor` |
| `service.rs` | Embeddings | `EmbeddingManager`, `candle` BERT implementation |

## Design Patterns

### 1. Tauri Commands
**Pattern**: In `lib.rs`. Must be async and return `Result`.
```rust
#[tauri::command]
async fn command_name(state: State<'_, AppState>, arg: String) -> Result<Response, String> {
    // Logic...
    Ok(response)
}
```
**Registration**: `tauri::Builder::default().invoke_handler(tauri::generate_handler![...])`

### 2. State Management
**Pattern**: `AppState` struct managed by Tauri. Thread-safe access via `Arc<Mutex<>>`.
```rust
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    pub llm_client: Arc<LlmClient>,
    // ...
}
// Usage
let db = state.db.lock().unwrap();
```

### 3. Database Access
**Pattern**: `rusqlite` with prepared statements. No ORM.
**Location**: `src/sql/queries/`
```rust
pub fn insert(db: &Connection, item: &Model) -> Result<()> {
    db.execute("INSERT INTO table (...) VALUES (?)", params![item.field])?;
    Ok(())
}
```

### 4. Background Tasks
**Pattern**: `tokio::spawn` with infinite loops.
**Location**: `background_tasks.rs`
```rust
pub async fn start_loop(app_handle: AppHandle) {
    tokio::spawn(async move {
        loop {
            // Logic
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    });
}
```

### 5. LLM Interaction
**Pattern**: Request -> XML Parse -> Struct.
**Reference**: `src/llm/image_analysis.rs`, `src/llm/user_intention.rs`
```rust
let response = client.chat_completion(messages, ...).await?;
let description = helpers::extract_xml_tag_content(&response.content, "description")?;
```

## Performance Constraints

1. **Database**: SQLite is single-writer. Short transactions are critical.
2. **Blocking**: CPU-heavy ML ops (embeddings, OCR) must use `tokio::task::spawn_blocking`.
3. **Images**: Compress images (JPEG) before sending to VLM/Database to reduce I/O and token usage.

---

**Last Updated**: 2026-01-17