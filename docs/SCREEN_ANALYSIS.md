# Screen Analysis System

## Overview

The screen analysis system captures and analyzes the user's screen to understand their current activity and context. This powers the contextual awareness that makes Loyca.ai intelligent.

## Architecture

```
Background Task Loop
    ↓
Capture Screenshot
    ↓
Compare with Previous (RMS)
    ↓
[If sufficiently different]
    ↓
Analyze with VLM
    ↓
Extract: Description, Category, Keywords
    ↓
Store in Database + Generate Embedding
    ↓
Update App Focus Time
```

## Components

### 1. Screenshot Capture

**File**: `src-tauri/src/window_manager.rs` (platform-specific)

**Cross-Platform Implementation**:
```rust
use screenshots::Screen;

pub fn capture_focused_window() -> Result<RgbaImage> {
    // Get all screens
    let screens = Screen::all()?;
    
    #[cfg(target_os = "windows")]
    {
        // Windows implementation using Win32 APIs
        capture_focused_window_windows()
    }
    
    #[cfg(target_os = "macos")]
    {
        // macOS implementation using Core Graphics
        capture_focused_window_macos()
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux implementation (X11/Wayland)
        capture_focused_window_linux()
    }
}
```

**Platform Notes**:
- **Windows**: Uses `GetForegroundWindow()` and captures window bounds
- **macOS**: Uses `CGWindowListCreateImage()` with focused window
- **Linux X11**: Uses `XGetWindowProperty()` for `_NET_ACTIVE_WINDOW`
- **Linux Wayland**: Limited access, may capture full screen

**Storage**:
Screenshots are saved to disk with unique UUIDs:
```rust
let screenshot_dir = app_data_dir.join("screenshots");
fs::create_dir_all(&screenshot_dir)?;

let filename = format!("{}.png", Uuid::new_v4());
let path = screenshot_dir.join(&filename);

image.save(&path)?;
```

### 2. Image Comparison

**File**: `src-tauri/src/background_tasks.rs`

Before analyzing every screenshot, we check if it's sufficiently different from the previous one.

**Method**: Root Mean Square (RMS) difference

```rust
use image_compare::{Algorithm, Metric};

fn should_analyze_screenshot(
    current: &DynamicImage,
    previous: &DynamicImage,
    threshold: f64,
) -> bool {
    let result = image_compare::rgb_hybrid_compare(current, previous)
        .expect("Image comparison failed");
    
    // RMS score: 0.0 = identical, 1.0 = completely different
    let rms_score = result.score;
    
    if rms_score < 0.01 {
        // Nearly identical - user likely AFK
        false
    } else if rms_score < threshold {
        // Similar but not identical
        // Only analyze if enough time has passed
        let time_since_last = get_time_since_last_analysis();
        time_since_last > MIN_ANALYSIS_INTERVAL
    } else {
        // Significantly different - analyze immediately
        true
    }
}
```

**Thresholds**:
- `RMS_THRESHOLD`: Default `0.15` (configurable in settings)
- `MIN_ANALYSIS_INTERVAL`: Default `30 seconds`

### 3. Vision Language Model Analysis

**File**: `src-tauri/src/llm/image_analysis.rs`

**System Prompt**:
```rust
const ANALYSIS_SYSTEM_PROMPT: &str = r#"
You are a screen analysis assistant. Analyze the provided screenshot and return:
1. A concise description of what the user is doing
2. A category from the predefined list
3. Relevant keywords (comma-separated)

Categories:
- code editor: Writing code, IDE usage
- terminal: Command line, shell operations
- document editor: Word processing, writing documents
- spreadsheets: Excel, Google Sheets, data tables
- database tools: SQL editors, database management
- email app: Email clients, composing/reading emails
- chat/messaging: Slack, Discord, instant messaging
- video conferencing: Zoom, Teams, video calls
- file manager: File explorers, directory browsing
- music streaming: Spotify, Apple Music, audio streaming
- video streaming: YouTube, Netflix, video content
- social media: Twitter, Facebook, Instagram, LinkedIn, Reddit
- online shopping: E-commerce, shopping websites
- research/browsing: Web browsing, reading articles, StackOverflow
- game: Gaming applications
- other: Anything else

Return JSON format:
{
  "description": "Brief description",
  "category": "category from above",
  "keywords": ["keyword1", "keyword2", ...]
}
"#;
```

**Few-Shot Examples**:
The system uses few-shot learning with example screenshot analyses:

```rust
fn build_analysis_messages(screenshot: &[u8]) -> Vec<Message> {
    vec![
        Message {
            role: "system",
            content: ANALYSIS_SYSTEM_PROMPT.to_string(),
        },
        // Example 1
        Message {
            role: "user",
            content: vec![
                Content::Image(example_1_image),
            ],
        },
        Message {
            role: "assistant",
            content: r#"{"description": "User coding in Rust IDE with file explorer open", "category": "code editor", "keywords": ["rust", "IDE", "programming"]}"#.to_string(),
        },
        // Example 2...
        
        // Actual screenshot to analyze
        Message {
            role: "user",
            content: vec![
                Content::Image(screenshot.to_vec()),
            ],
        },
    ]
}
```

**LLM Request**:
```rust
pub async fn analyze_screenshot(
    llm_client: &LlmClient,
    screenshot_bytes: &[u8],
) -> Result<ScreenshotAnalysis> {
    let messages = build_analysis_messages(screenshot_bytes);
    
    let response = llm_client.chat_completion(
        messages,
        Some("gpt-4-vision-preview"), // or configured vision model
        None, // No tools
        Some(0.3), // Low temperature for consistent output
    ).await?;
    
    let analysis: ScreenshotAnalysis = serde_json::from_str(&response.content)?;
    
    Ok(analysis)
}

#[derive(Deserialize)]
pub struct ScreenshotAnalysis {
    pub description: String,
    pub category: String,
    pub keywords: Vec<String>,
}
```

### 4. Embedding Generation

**File**: `src-tauri/src/embedding/mod.rs`

After analysis, we generate a vector embedding of the description for semantic search.

**Model**: `sentence-transformers/all-MiniLM-L6-v2` (384 dimensions)

```rust
use candle_core::{Device, Tensor};
use candle_transformers::models::bert::{BertModel, Config};

pub struct EmbeddingModel {
    model: BertModel,
    tokenizer: Tokenizer,
    device: Device,
}

impl EmbeddingModel {
    pub fn new() -> Result<Self> {
        let device = Device::Cpu;
        
        // Load model from HuggingFace
        let model_id = "sentence-transformers/all-MiniLM-L6-v2";
        let repo = hf_hub::api::sync::Api::new()?.model(model_id.to_string());
        
        let config_path = repo.get("config.json")?;
        let weights_path = repo.get("model.safetensors")?;
        
        let config = Config::from_file(config_path)?;
        let vb = candle_nn::VarBuilder::from_pth(weights_path, DType::F32, &device)?;
        let model = BertModel::load(vb, &config)?;
        
        let tokenizer = Tokenizer::from_file(repo.get("tokenizer.json")?)?;
        
        Ok(Self { model, tokenizer, device })
    }
    
    pub fn embed(&self, text: &str) -> Result<Vec<f32>> {
        // Tokenize
        let encoding = self.tokenizer.encode(text, true)?;
        let tokens = Tensor::new(encoding.get_ids(), &self.device)?;
        
        // Forward pass
        let outputs = self.model.forward(&tokens)?;
        
        // Mean pooling
        let embedding = outputs.mean(1)?;
        
        // Normalize
        let norm = embedding.sqr()?.sum_keepdim(1)?.sqrt()?;
        let embedding = embedding.broadcast_div(&norm)?;
        
        // Convert to Vec<f32>
        let embedding_vec: Vec<f32> = embedding.to_vec1()?;
        
        Ok(embedding_vec)
    }
}
```

**Storage in sqlite-vec**:
```rust
pub fn store_screenshot_embedding(
    db: &Connection,
    screenshot_id: &str,
    embedding: &[f32],
) -> Result<()> {
    // Convert embedding to bytes
    let embedding_bytes = embedding.iter()
        .flat_map(|f| f.to_le_bytes())
        .collect::<Vec<u8>>();
    
    db.execute(
        "INSERT INTO screenshot_embeddings (screenshot_id, embedding) VALUES (?, ?)",
        params![screenshot_id, embedding_bytes],
    )?;
    
    Ok(())
}
```

### 5. Background Task Loop

**File**: `src-tauri/src/background_tasks.rs`

**Main Loop**:
```rust
pub async fn start_screenshot_analysis_loop(
    app_handle: AppHandle,
    interval_seconds: u64,
) -> Result<()> {
    let mut interval = tokio::time::interval(Duration::from_secs(interval_seconds));
    let mut previous_screenshot: Option<DynamicImage> = None;
    
    loop {
        interval.tick().await;
        
        // 1. Capture screenshot
        let screenshot = match capture_focused_window() {
            Ok(img) => img,
            Err(e) => {
                warn!("Screenshot capture failed: {}", e);
                continue;
            }
        };
        
        // 2. Check if should analyze
        let should_analyze = match &previous_screenshot {
            Some(prev) => should_analyze_screenshot(&screenshot, prev, RMS_THRESHOLD),
            None => true, // First screenshot
        };
        
        if !should_analyze {
            debug!("Skipping analysis - screenshot too similar");
            continue;
        }
        
        // 3. Save screenshot to disk
        let screenshot_id = Uuid::new_v4().to_string();
        let screenshot_path = save_screenshot(&screenshot, &screenshot_id)?;
        
        // 4. Analyze with VLM
        let screenshot_bytes = encode_image_to_bytes(&screenshot)?;
        let analysis = analyze_screenshot(&llm_client, &screenshot_bytes).await?;
        
        // 5. Store in database
        store_screenshot(
            &db,
            &screenshot_id,
            &screenshot_path,
            &analysis,
        )?;
        
        // 6. Generate and store embedding
        let embedding = embedding_model.embed(&analysis.description)?;
        store_screenshot_embedding(&db, &screenshot_id, &embedding)?;
        
        // 7. Update app focus time
        update_app_focus_time(&db, &get_focused_app_name()?)?;
        
        // 8. Update previous screenshot
        previous_screenshot = Some(screenshot);
        
        info!("Screenshot analyzed: {} - {}", analysis.category, analysis.description);
    }
}
```

## Configuration

**User-Configurable Settings**:
- `screenshot_interval`: How often to capture (default: 30 seconds)
- `rms_threshold`: Image similarity threshold (default: 0.15)
- `vision_model`: VLM to use for analysis (default: gpt-4-vision-preview)
- `min_analysis_interval`: Minimum time between analyses (default: 30 seconds)

**Stored in**: `config` table

## Privacy Considerations

1. **Local Storage**: Screenshots stored locally, never sent to cloud (except for LLM analysis)
2. **Configurable Retention**: Users can set how long to keep screenshots
3. **Selective Deletion**: Can delete screenshots by category or time range
4. **Analysis Opt-Out**: Can disable analysis entirely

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
- `src-tauri/src/llm/image_analysis.rs` - VLM analysis
- `src-tauri/src/embedding/mod.rs` - Embedding generation
- `src-tauri/src/window_manager.rs` - Platform-specific capture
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
