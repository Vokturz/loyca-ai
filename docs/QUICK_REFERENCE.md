# Quick Reference Guide

> **Quick lookup for common tasks and patterns in Loyca.ai**

## Common Commands

### Development
```bash
# Install dependencies
pnpm install

# Start development server
pnpm tauri dev

# Type check
pnpm check

# Build for production
pnpm tauri build

# Run Rust tests
cd src-tauri && cargo test

# Check Rust formatting
cd src-tauri && cargo fmt --check

# Run Rust linter
cd src-tauri && cargo clippy
```

### Debugging
```bash
# Enable debug logging
RUST_LOG=debug pnpm tauri dev

# Specific module logging
RUST_LOG=loyca_ai::llm=debug,loyca_ai::contextual_bandit=info pnpm tauri dev

# View database
sqlite3 ~/.loyca-ai/loyca.db
```

## File Locations

### Backend (Rust)
- **Main entry**: `src-tauri/src/lib.rs`
- **Database**: `src-tauri/src/sql/`
- **LLM logic**: `src-tauri/src/llm/`
- **ML logic**: `src-tauri/src/contextual_bandit/`
- **Background tasks**: `src-tauri/src/background_tasks.rs`
- **Dependencies**: `src-tauri/Cargo.toml`

### Frontend (Svelte)
- **Main page**: `src/routes/+page.svelte`
- **Avatar**: `src/routes/avatar/+page.svelte`
- **Components**: `src/lib/components/`
- **Stores**: `src/lib/stores/`
- **Types**: `src/lib/types/types.ts`
- **Styles**: `src/app.css`
- **Dependencies**: `package.json`

### Documentation
- **Main guide**: `AGENT.md`
- **Architecture docs**: `docs/`
- **User README**: `README.md`

## Code Patterns

### Rust: Add Tauri Command

```rust
// 1. Define in src-tauri/src/lib.rs
#[tauri::command]
async fn my_command(
    state: State<'_, AppState>,
    param: String,
) -> Result<MyResponse, String> {
    // Implementation
    Ok(MyResponse { data: "result" })
}

// 2. Register command
.invoke_handler(tauri::generate_handler![
    my_command,
    // ... other commands
])
```

### Svelte: Call Tauri Command

```typescript
import { invoke } from '@tauri-apps/api/core';

const result = await invoke<MyResponse>('my_command', {
  param: 'value',
});
```

### Rust: Database Query

```rust
// In src-tauri/src/sql/queries/my_table.rs
pub fn get_by_id(db: &Connection, id: &str) -> Result<MyModel> {
    let mut stmt = db.prepare("SELECT * FROM my_table WHERE id = ?")?;
    let model = stmt.query_row([id], |row| {
        Ok(MyModel {
            id: row.get(0)?,
            data: row.get(1)?,
        })
    })?;
    Ok(model)
}

// Usage
let db = state.db.lock().unwrap();
let item = sql::queries::my_table::get_by_id(&db, "123")?;
```

### Svelte: Reactive State

```svelte
<script lang="ts">
  // Reactive variable
  let count = $state(0);
  
  // Derived value
  let doubled = $derived(count * 2);
  
  // Side effect
  $effect(() => {
    console.log('Count:', count);
  });
</script>

<button onclick={() => count++}>
  {count} (doubled: {doubled})
</button>
```

### Rust: LLM Request

```rust
use crate::llm::client::LlmClient;

let llm_client = state.llm_client;
let response = llm_client.chat_completion(
    vec![
        Message::system("You are a helpful assistant."),
        Message::user("Hello!"),
    ],
    None, // model (uses default)
    None, // tools
    Some(0.7), // temperature
).await?;

println!("Response: {}", response.content);
```

### Svelte: Listen to Backend Events

```svelte
<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount } from 'svelte';
  
  let data = $state<string[]>([]);
  
  onMount(() => {
    const unlisten = listen<string>('my-event', (event) => {
      data.push(event.payload);
    });
    
    return () => {
      unlisten.then(fn => fn());
    };
  });
</script>
```

## Database Queries

### Common Queries

```sql
-- Recent screenshots
SELECT * FROM screenshots 
ORDER BY timestamp DESC 
LIMIT 10;

-- User intentions by state
SELECT state, COUNT(*) as count
FROM user_intentions
GROUP BY state
ORDER BY count DESC;

-- Apps by focus time
SELECT name, total_focus_time
FROM apps
ORDER BY total_focus_time DESC
LIMIT 10;

-- Chat conversations
SELECT c.id, c.title, COUNT(m.id) as message_count
FROM conversations c
LEFT JOIN messages m ON c.id = m.conversation_id
GROUP BY c.id
ORDER BY c.updated_at DESC;

-- Bandit performance
SELECT 
    arm,
    COUNT(*) as actions,
    AVG(reward) as avg_reward
FROM bandit_history
GROUP BY arm;
```

### Vector Search

```sql
-- Semantic search screenshots
SELECT 
    s.id,
    s.description,
    se.distance
FROM screenshot_embeddings se
JOIN screenshots s ON se.screenshot_id = s.id
WHERE se.embedding MATCH ?
ORDER BY se.distance
LIMIT 5;
```

## Configuration

### User Settings (Database)

```rust
// Get config value
let value = sql::queries::config::get(&db, "chat_model")?;

// Set config value
sql::queries::config::set(&db, "chat_model", "gpt-4")?;
```

### Common Config Keys

- `chat_model`: Chat model identifier
- `vision_model`: Vision model identifier
- `base_url`: API base URL
- `api_key`: API key
- `screenshot_interval`: Screenshot interval (seconds)
- `rms_threshold`: Image similarity threshold (0.0-1.0)
- `intention_interval`: User intention analysis interval (seconds)

## Logging Levels

```bash
# Trace (most verbose)
RUST_LOG=trace pnpm tauri dev

# Debug
RUST_LOG=debug pnpm tauri dev

# Info (default)
RUST_LOG=info pnpm tauri dev

# Warn
RUST_LOG=warn pnpm tauri dev

# Error (least verbose)
RUST_LOG=error pnpm tauri dev

# Per-module
RUST_LOG=loyca_ai::llm=debug,loyca_ai::sql=warn pnpm tauri dev
```

## Error Handling

### Rust

```rust
use anyhow::{Context, Result};

fn may_fail() -> Result<String> {
    let data = std::fs::read_to_string("file.txt")
        .context("Failed to read file")?;
    Ok(data)
}

// In Tauri commands
#[tauri::command]
async fn my_command() -> Result<String, String> {
    may_fail().map_err(|e| e.to_string())
}
```

### Svelte

```typescript
try {
  const result = await invoke('risky_command');
  // Success
} catch (error) {
  console.error('Command failed:', error);
  // Show error to user
}
```

## Testing

### Rust Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sync_function() {
        assert_eq!(add(2, 2), 4);
    }
    
    #[tokio::test]
    async fn test_async_function() {
        let result = async_add(2, 2).await;
        assert_eq!(result, 4);
    }
}
```

**Run**:
```bash
cd src-tauri
cargo test
```

## Troubleshooting

### Build Issues

```bash
# Clean and rebuild
cd src-tauri
cargo clean
cd ..
pnpm tauri build

# Update dependencies
pnpm install
cd src-tauri
cargo update
```

### Database Issues

```bash
# Backup database
cp ~/.loyca-ai/loyca.db ~/.loyca-ai/loyca.db.backup

# Reset database (WARNING: deletes all data)
rm ~/.loyca-ai/loyca.db
# App will recreate on next run
```

### Performance Issues

1. **Check RMS threshold**: Lower value = more frequent analysis
2. **Check screenshot interval**: Higher value = less frequent capture
3. **Monitor CPU usage**: Heavy ML models may need optimization
4. **Check database size**: Large databases may need cleanup

## Platform-Specific Notes

### Linux (GNOME)
- Install Windows-Call extension for window detection
- `gnome-shell --replace` to restart GNOME

### Linux (Wayland)
- Avatar positioning may vary
- Consider using X11 for better window management

### macOS
- Grant accessibility permissions in System Preferences
- Grant screen recording permissions

### Windows
- Run as administrator if window detection fails
- Check Windows Defender exclusions

## Useful VS Code Extensions

- **rust-analyzer**: Rust language server
- **Svelte for VS Code**: Svelte support
- **Tailwind CSS IntelliSense**: Tailwind autocomplete
- **Error Lens**: Inline errors

## Resources

### Documentation
- [Tauri Docs](https://tauri.app/)
- [Svelte 5 Docs](https://svelte.dev/docs/svelte/overview)
- [Rust Book](https://doc.rust-lang.org/book/)
- [SQLite Docs](https://www.sqlite.org/docs.html)

### Project Docs
- `AGENT.md` - Main guide for AI assistants
- `README.md` - User-facing documentation
- `docs/` - Detailed technical documentation

## Keyboard Shortcuts (Development)

**Tauri Dev Window**:
- `Ctrl/Cmd + R`: Reload page
- `Ctrl/Cmd + Shift + I`: Open DevTools
- `Ctrl/Cmd + Q`: Quit app

**VS Code**:
- `Ctrl/Cmd + P`: Quick file open
- `Ctrl/Cmd + Shift + P`: Command palette
- `F12`: Go to definition
- `Shift + F12`: Find all references

---

**Last Updated**: 2026-01-17
**Quick Reference for**: Developers and AI assistants working on Loyca.ai
