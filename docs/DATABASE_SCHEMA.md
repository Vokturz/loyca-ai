# Database Schema

## Overview

Loyca.ai uses SQLite as its primary database with `sqlite-vec` extension for vector similarity search. All data is stored locally in a single database file.

## Schema Definition

The database schema is initialized in `src-tauri/src/sql/main.rs` via the `initialize_database()` function.

## Tables

### 1. `screenshots`

Stores metadata about captured screenshots and their analysis.

```sql
CREATE TABLE IF NOT EXISTS screenshots (
    id TEXT PRIMARY KEY,
    image_path TEXT NOT NULL,
    description TEXT NOT NULL,
    category TEXT NOT NULL,
    keywords TEXT NOT NULL,
    timestamp INTEGER NOT NULL
);
```

**Fields**:
- `id`: Unique identifier (UUID)
- `image_path`: File system path to the screenshot image
- `description`: VLM-generated description of the screenshot content
- `category`: Classification category (e.g., "code editor", "browser", "terminal")
- `keywords`: Comma-separated keywords extracted from the analysis
- `timestamp`: Unix timestamp of when the screenshot was captured

**Indexes**:
```sql
CREATE INDEX IF NOT EXISTS idx_screenshots_timestamp ON screenshots(timestamp);
CREATE INDEX IF NOT EXISTS idx_screenshots_category ON screenshots(category);
```

**Related Code**:
- Insertion: `src-tauri/src/sql/queries/screenshots.rs`
- Analysis: `src-tauri/src/llm/image_analysis.rs`

---

### 2. `screenshot_embeddings`

Vector embeddings for screenshot descriptions using sqlite-vec.

```sql
CREATE VIRTUAL TABLE IF NOT EXISTS screenshot_embeddings USING vec0(
    screenshot_id TEXT PRIMARY KEY,
    embedding FLOAT[384]
);
```

**Fields**:
- `screenshot_id`: Foreign key to `screenshots.id`
- `embedding`: 384-dimensional vector embedding of the screenshot description

**Usage**:
- Semantic search over screenshot descriptions
- Finding visually/contextually similar screens

**Related Code**:
- `src-tauri/src/embedding/mod.rs`
- MCP server tool: `semantic-search-screenshots`

---

### 3. `apps`

Tracks focused application windows and usage time.

```sql
CREATE TABLE IF NOT EXISTS apps (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    window_title TEXT,
    process_name TEXT,
    first_seen INTEGER NOT NULL,
    last_seen INTEGER NOT NULL,
    total_focus_time INTEGER DEFAULT 0
);
```

**Fields**:
- `id`: Auto-incrementing primary key
- `name`: Application name (derived from window title or process)
- `window_title`: Complete window title
- `process_name`: OS process name
- `first_seen`: Unix timestamp of first observation
- `last_seen`: Unix timestamp of most recent observation
- `total_focus_time`: Cumulative time in milliseconds the app was focused

**Indexes**:
```sql
CREATE INDEX IF NOT EXISTS idx_apps_last_seen ON apps(last_seen);
CREATE INDEX IF NOT EXISTS idx_apps_focus_time ON apps(total_focus_time);
```

**Related Code**:
- `src-tauri/src/sql/queries/apps.rs`
- `src-tauri/src/window_manager.rs`

---

### 4. `user_intentions`

Stores detected user intentions and states over time.

```sql
CREATE TABLE IF NOT EXISTS user_intentions (
    id TEXT PRIMARY KEY,
    intention TEXT NOT NULL,
    state TEXT NOT NULL,
    keywords TEXT NOT NULL,
    timestamp INTEGER NOT NULL
);
```

**Fields**:
- `id`: Unique identifier (UUID)
- `intention`: Detected user intention from LLM analysis
- `state`: User state (flowing, struggling, idle, focused, learning, communicating, entertaining)
- `keywords`: Extracted keywords from context
- `timestamp`: Unix timestamp of detection

**Indexes**:
```sql
CREATE INDEX IF NOT EXISTS idx_user_intentions_timestamp ON user_intentions(timestamp);
```

**Related Code**:
- `src-tauri/src/llm/user_intention.rs`
- `src-tauri/src/sql/queries/user_intentions.rs`

---

### 5. `bandit_weights`

Stores neural network weights for the contextual bandit system.

```sql
CREATE TABLE IF NOT EXISTS bandit_weights (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    weights BLOB NOT NULL,
    updated_at INTEGER NOT NULL
);
```

**Fields**:
- `id`: Always 1 (single row table)
- `weights`: Serialized neural network weights (binary format)
- `updated_at`: Unix timestamp of last update

**Usage**:
- Single row stores the current model state
- Updated after each training step
- Loaded on application startup

**Related Code**:
- `src-tauri/src/contextual_bandit/neural_ucb_diag.rs`
- `src-tauri/src/contextual_bandit/manager.rs`

---

### 6. `conversations`

Chat conversation history.

```sql
CREATE TABLE IF NOT EXISTS conversations (
    id TEXT PRIMARY KEY,
    title TEXT,
    model TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
```

**Fields**:
- `id`: Unique identifier (UUID)
- `title`: Conversation title (auto-generated from first message)
- `model`: LLM model used for this conversation
- `created_at`: Unix timestamp of creation
- `updated_at`: Unix timestamp of last message

**Indexes**:
```sql
CREATE INDEX IF NOT EXISTS idx_conversations_updated_at ON conversations(updated_at);
```

---

### 7. `messages`

Individual messages within conversations.

```sql
CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    timestamp INTEGER NOT NULL,
    tool_calls TEXT,
    tool_call_id TEXT,
    FOREIGN KEY (conversation_id) REFERENCES conversations(id) ON DELETE CASCADE
);
```

**Fields**:
- `id`: Unique identifier (UUID)
- `conversation_id`: Foreign key to `conversations.id`
- `role`: Message role (system, user, assistant, tool)
- `content`: Message text content
- `timestamp`: Unix timestamp
- `tool_calls`: JSON-serialized tool calls (for assistant messages)
- `tool_call_id`: ID linking tool response to tool call

**Indexes**:
```sql
CREATE INDEX IF NOT EXISTS idx_messages_conversation_id ON messages(conversation_id);
CREATE INDEX IF NOT EXISTS idx_messages_timestamp ON messages(timestamp);
```

**Related Code**:
- `src-tauri/src/llm/chat.rs`
- `src-tauri/src/sql/queries/conversations.rs`

---

### 8. `config`

Application configuration key-value store.

```sql
CREATE TABLE IF NOT EXISTS config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
```

**Fields**:
- `key`: Configuration key (e.g., "chat_model", "vision_model", "api_key")
- `value`: Configuration value (JSON string for complex values)

**Common Keys**:
- `chat_model`: Chat model identifier
- `vision_model`: Vision model identifier
- `base_url`: API base URL
- `api_key`: API key (encrypted/obfuscated)
- `screenshot_interval`: Screenshot capture interval in seconds
- `rms_threshold`: Image similarity threshold for analysis
- `similarity_threshold`: Keyword Jaccard similarity threshold

**Related Code**:
- `src-tauri/src/sql/queries/config.rs`

---

### 9. `bandit_history`

Training history for the contextual bandit (for debugging/analysis).

```sql
CREATE TABLE IF NOT EXISTS bandit_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp INTEGER NOT NULL,
    context TEXT NOT NULL,
    arm INTEGER NOT NULL,
    reward REAL NOT NULL,
    loss REAL
);
```

**Fields**:
- `id`: Auto-incrementing primary key
- `timestamp`: Unix timestamp of action
- `context`: JSON-serialized context features
- `arm`: Selected arm (0 = no assist, 1 = offer assist)
- `reward`: Reward received for the action
- `loss`: Training loss (if applicable)

**Related Code**:
- `src-tauri/src/contextual_bandit/manager.rs`

---

## Query Patterns

### Recent Screenshots
```rust
// See: src-tauri/src/sql/queries/screenshots.rs
SELECT * FROM screenshots
ORDER BY timestamp DESC
LIMIT 10;
```

### Semantic Screenshot Search
```rust
// See: src-tauri/src/llm/mcp_server.rs
SELECT 
    screenshot_id,
    distance
FROM screenshot_embeddings
WHERE embedding MATCH ?
ORDER BY distance
LIMIT 5;
```

### Active Apps by Focus Time
```rust
// See: src-tauri/src/sql/queries/apps.rs
SELECT * FROM apps
ORDER BY total_focus_time DESC
LIMIT 10;
```

### Recent User States
```rust
// See: src-tauri/src/sql/queries/user_intentions.rs
SELECT * FROM user_intentions
WHERE timestamp > ?
ORDER BY timestamp DESC;
```

### Conversation Messages
```rust
// See: src-tauri/src/sql/queries/conversations.rs
SELECT * FROM messages
WHERE conversation_id = ?
ORDER BY timestamp ASC;
```

---

## Migration Strategy

Currently, the application does NOT use formal migrations. Schema changes are handled by:
1. Adding new tables/columns in `initialize_database()`
2. Using `CREATE TABLE IF NOT EXISTS` to avoid conflicts
3. Manual data migration scripts if needed (in `src-tauri/src/sql/migrations/` if created)

**Important**: When adding new columns to existing tables, ensure backward compatibility or provide upgrade path.

---

## Database Location

- **Development**: `~/.loyca-ai/loyca.db` or similar app data directory
- **Production**: OS-specific application data folder
- Determined by Tauri's `app_data_dir()`

---

## Vector Search Details

### sqlite-vec Usage

```rust
use sqlite_vec::sqlite3_vec_init;

// Initialize extension
unsafe {
    sqlite3_vec_init(conn.handle(), None, None)?;
}

// Create virtual table
conn.execute(
    "CREATE VIRTUAL TABLE IF NOT EXISTS screenshot_embeddings USING vec0(
        screenshot_id TEXT PRIMARY KEY,
        embedding FLOAT[384]
    )",
    [],
)?;

// Insert embedding
conn.execute(
    "INSERT INTO screenshot_embeddings (screenshot_id, embedding) VALUES (?, ?)",
    params![id, embedding_blob],
)?;

// Search
let mut stmt = conn.prepare(
    "SELECT screenshot_id, distance 
     FROM screenshot_embeddings 
     WHERE embedding MATCH ? 
     ORDER BY distance 
     LIMIT ?"
)?;
```

**Embedding Model**: 
- Model: `sentence-transformers/all-MiniLM-L6-v2`
- Dimensions: 384
- See: `src-tauri/src/embedding/mod.rs`

---

## Performance Considerations

1. **Indexes**: All timestamp and foreign key columns are indexed
2. **Vacuum**: Periodically run `VACUUM` to reclaim space
3. **Transactions**: Use transactions for multi-row operations
4. **Prepared Statements**: Always use prepared statements for repeated queries
5. **Vector Search**: Consider limiting to recent screenshots for large datasets

---

## Related Files

- `src-tauri/src/sql/main.rs` - Connection management, initialization
- `src-tauri/src/sql/model.rs` - Rust structs for database models
- `src-tauri/src/sql/queries/` - Query modules for each table
- `src-tauri/src/sql/error.rs` - Database-specific error types

---

**Last Updated**: 2026-01-17
