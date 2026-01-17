# Screen Analysis System

## Overview

The screen analysis system captures and analyzes the user's screen to understand their current activity and context. This powers the contextual awareness that makes Loyca.ai intelligent.

## Architecture

```
Background Task Loop
    ↓
Capture Screenshot
    ↓
Compare with Previous (image_similarity)
    ↓
[If sufficiently different]
    ↓
Analyze with VLM (XML Output)
    ↓
Extract: Description, Category, Keywords
    ↓
Store in Database + Generate Embedding
    ↓
```

## Components

### 1. Screenshot Capture

**File**: `src-tauri/src/window_manager.rs` (platform-specific)

**Cross-Platform Implementation**:
```rust
use screenshots::Screen;

pub fn capture_active_window() -> Result<DynamicImage, String> {
    // Platform-specific implementation to capture the active window
    // Returns a DynamicImage
}
```

**Platform Notes**:
- **Windows**: Uses Win32 APIs
- **macOS**: Uses Core Graphics
- **Linux**: Uses X11/Wayland protocols

**Storage**:
Screenshots are converted to Data URLs strings for processing and storage logic.

### 2. Image Comparison

**File**: `src-tauri/src/llm/image_analysis.rs`

Before analyzing every screenshot, we check if it's sufficiently different from the previous one using `helpers::image_similarity`.

**Method**: RMS (Root Mean Square) difference over RGB channels.

```rust
// src-tauri/src/llm/image_analysis.rs

let similarity = helpers::image_similarity(
    &window_info.screenshot_url,
    &latest_window_info.screenshot_url,
).unwrap_or(0.0);

// Logic
if similarity > AFK_IMAGE_SIMILARITY_THRESHOLD {
    // Too similar (likely AFK) - Skip
}

if similarity > IMAGE_SIMILARITY_THRESHOLD {
    // Similar, check time difference
    if time_difference < TIME_DIFFERENCE_THRESHOLD {
        // Skip reprocessing
    }
}
```

**Thresholds** (from `src-tauri/src/constants.rs`):
- `AFK_IMAGE_SIMILARITY_THRESHOLD`: High similarity (e.g. 0.99)
- `IMAGE_SIMILARITY_THRESHOLD`: Moderate similarity
- `TIME_DIFFERENCE_THRESHOLD`: Minimum time interval for similar images

### 3. Vision Language Model Analysis

**File**: `src-tauri/src/llm/image_analysis.rs`

**System Prompt**:
The system prompt instructs the model to describe the screenshot and output in **XML format**:

```xml
<description>
A concise description of what the user is doing...
</description>
<keywords>keyword1, keyword2, ...</keywords>
<category>category_name</category>
```

**Categories**:
- `code editor`
- `terminal`
- `document editor`
- `spreadsheets`
- `database tools`
- `email app`
- `chat/messaging`
- `video conferencing`
- `file manager`
- `music streaming`
- `video streaming`
- `social media`
- `online shopping`
- `research/browsing`
- `game`
- `other`

**Few-Shot Examples**:
The system uses few-shot learning with example screenshot analyses formatted as User/Assistant messages.

**LLM Request & Parsing**:
```rust
// src-tauri/src/llm/image_analysis.rs

let (llm_response, _) = llm_client
    .complete_and_handle(&app_handle, messages)
    .await?;

// Parse XML content
let description = helpers::extract_xml_tag_content(&llm_response, "description");
let keywords = helpers::extract_xml_tag_content(&llm_response, "keywords");
let category = helpers::extract_xml_tag_content(&llm_response, "category");
```

### 4. Embedding Generation

**File**: `src-tauri/src/embedding/mod.rs`

After analysis, we generate a vector embedding of the description for semantic search.

**Model**: `sentence-transformers/all-MiniLM-L6-v2` (384 dimensions)

**Storage in sqlite-vec**:
Embeddings are stored in the `screenshot_embeddings` virtual table using `sqlite-vec`.

### 5. Background Task Loop

**File**: `src-tauri/src/background_tasks.rs`

The background task `start_automatic_screenshots` runs at a configured interval.

```rust
// src-tauri/src/background_tasks.rs

async fn start_automatic_screenshots(...) {
    loop {
        interval.tick().await;

        match image_analysis::take_screenshot(...) {
            Ok(window_info) => {
                 // Info logged, analysis handled inside take_screenshot
            }
            // ...
        }
    }
}
```

The `take_screenshot` function in `image_analysis.rs` handles:
1. Capture
2. App info update (`sql::queries::add_app`)
3. Similarity check (`analyze_image`)
4. VLM Analysis (`analyze_image`)
5. Embedding generation
6. Database storage

## Configuration

**User-Configurable Settings**:
- `screenshot_delay`: How often to capture (default: 30 seconds)
- `similarity_thresholds`: Controlled via constants but related logic handles re-processing frequency.
- `vision_model`: VLM to use for analysis.

## Privacy Considerations

1. **Local Storage**: Screenshots are processed locally (unless using a remote OpenAI-compatible API).
2. **Analysis**: Performed by the configured LLM.
3. **Storage**: Data stored in local SQLite database.

## Performance Optimization

### CPU-Intensive Operations

OCR and embedding generation run in blocking threads:
```rust
let embedding = tokio::task::spawn_blocking(move || {
    embedding_model.embed(&description)
}).await??;
```

### Model Loading

Models loaded once at startup and cached:
```rust
pub struct AppState {
    embedding_model: Arc<EmbeddingModel>,
    // ... other fields
}
```

### Image Encoding

Screenshots compressed before sending to VLM:
```rust
fn encode_image_to_bytes(image: &DynamicImage) -> Result<Vec<u8>> {
    let mut buffer = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut buffer);
    encoder.encode_image(image)?;
    Ok(buffer)
}
```

## Related Code

- `src-tauri/src/background_tasks.rs` - Main loop
- `src-tauri/src/llm/image_analysis.rs` - VLM analysis & Logic
- `src-tauri/src/embedding/service.rs` - Embedding generation
- `src-tauri/src/window_manager.rs` - Platform-specific capture (via `screenshots` crate)
- `src-tauri/src/sql/queries/screenshots.rs` - Database operations

## Debugging

**Enable Debug Logging**:
```bash
RUST_LOG=loyca_ai=debug pnpm tauri dev
```

**Check Screenshot Analysis**:
```sql
SELECT * FROM screenshots ORDER BY timestamp DESC LIMIT 10;
```


---

**Last Updated**: 2026-01-17
