# User Intention Detection

## Overview

User intention detection analyzes the user's recent activity to determine:
1. **What they are trying to do** (intention)
2. **How they are doing** (state)
3. **Relevant keywords** for context

This information feeds into the contextual bandit to decide when to offer assistance.

## User States

The system classifies users into one of seven states:

| State | Description | Examples |
|-------|-------------|----------|
| **flowing** | Deep, productive flow state. High focus on cohesive work/skill development. Clear progress. | Writing code smoothly, writing long document without interruption |
| **struggling** | Signs of difficulty, confusion, or distraction. Frequent searching for errors. | Googling error messages, re-reading same section, stuck on problem |
| **idle** | Minimal meaningful activity. Passive consumption with low engagement. | Staring at desktop, no app switches, minimal interactions |
| **focused** | Concentrated on single task or related tasks. Not necessarily productive output. | Reading documentation, watching tutorial, analyzing data |
| **learning** | Actively consuming educational content or tutorials to acquire new knowledge/skills. | Reading docs, watching coding tutorial, following course |
| **communicating** | Primarily engaged in communication activities. | Email, Slack, video calls, messaging |
| **entertaining** | Leisure/recreational activities. Passive consumption or active engagement unrelated to work. | YouTube, gaming, social media browsing |

## Implementation

**File**: `src-tauri/src/llm/user_intention.rs`

### 1. Context Gathering

Before asking the LLM, we gather context from recent activity:

```rust
pub struct UserActivityContext {
    pub recent_screenshots: Vec<ScreenshotInfo>,
    pub active_apps: Vec<AppInfo>,
    pub time_of_day: String,
    pub previous_intention: Option<String>,
    pub previous_keywords: Vec<String>,
}

async fn gather_context(db: &Connection) -> Result<UserActivityContext> {
    // Get last 5 minutes of screenshots
    let recent_screenshots = sql::queries::screenshots::get_since(
        db,
        current_timestamp() - 300,
    )?;
    
    // Get apps sorted by focus time
    let active_apps = sql::queries::apps::get_recent(db, 10)?;
    
    // Get time of day
    let time_of_day = chrono::Local::now().format("%A %H:%M").to_string();
    
    // Get previous intention
    let previous = sql::queries::user_intentions::get_latest(db).ok();
    
    Ok(UserActivityContext {
        recent_screenshots,
        active_apps,
        time_of_day,
        previous_intention: previous.as_ref().map(|p| p.intention.clone()),
        previous_keywords: previous.as_ref()
            .map(|p| p.keywords.split(',').map(String::from).collect())
            .unwrap_or_default(),
    })
}
```

### 2. Similarity Check

To avoid redundant LLM calls, we check if context has changed significantly:

```rust
fn should_analyze_intention(
    current_keywords: &[String],
    previous_keywords: &[String],
    threshold: f64,
) -> bool {
    // Compute Jaccard similarity
    let current_set: HashSet<_> = current_keywords.iter().collect();
    let previous_set: HashSet<_> = previous_keywords.iter().collect();
    
    let intersection = current_set.intersection(&previous_set).count();
    let union = current_set.union(&previous_set).count();
    
    let jaccard = if union == 0 {
        0.0
    } else {
        intersection as f64 / union as f64
    };
    
    jaccard < threshold // Analyze if similarity is low (context changed)
}
```

**Threshold**: Default `0.7` (configurable)

### 3. LLM Analysis

**System Prompt**:
```rust
const USER_INTENTION_SYSTEM_PROMPT: &str = r#"
You are an intelligent assistant analyzing user behavior from their screen activity.

Based on the user's recent screenshots and app usage, determine:
1. Their current intention (what they are trying to accomplish)
2. Their current state
3. Relevant keywords

States:
- flowing
- struggling
- idle
- focused
- learning
- communicating
- entertaining

Return XML format:
<intention>Description of intention</intention>
<state>state_name</state>
<keywords>keyword1, keyword2</keywords>
"#;
```

**Few-Shot Examples**:
The examples in `get_few_shot_messages()` use pairs of `<analysis_request>` and corresponding XML assistant responses.

```xml
<analysis_request>
<applications>
...
</applications>
</analysis_request>
```

**Assistant Response**:
```xml
<intention>User is developing...</intention>
<state>flowing</state>
<keywords>Rust, coding</keywords>
```

**LLM Request & Parsing**:
```rust
// src-tauri/src/llm/user_intention.rs

let (llm_response, _) = llm_client
    .complete_and_handle(&app_handle, messages)
    .await?;

// Parse XML
let (intention, state, keywords) = parse_intention_response(&llm_response)?;

fn parse_intention_response(response: &str) -> Result<(String, String, String), String> {
    let intention = helpers::extract_xml_tag_content(response, "intention")?;
    let state = helpers::extract_xml_tag_content(response, "state")?;
    let keywords = helpers::extract_xml_tag_content(response, "keywords").unwrap_or_default();
    // ...
}
```

### 4. Database Storage

After analysis, results are stored for future reference:

```rust
pub fn store_user_intention(
    db: &Connection,
    analysis: &UserIntentionAnalysis,
) -> Result<String> {
    let id = Uuid::new_v4().to_string();
    let keywords_str = analysis.keywords.join(",");
    let timestamp = current_timestamp();
    
    db.execute(
        "INSERT INTO user_intentions (id, intention, state, keywords, timestamp)
         VALUES (?, ?, ?, ?, ?)",
        params![
            id,
            analysis.intention,
            analysis.state,
            keywords_str,
            timestamp,
        ],
    )?;
    
    Ok(id)
}
```

## Integration with Contextual Bandit

After detecting user intention, the contextual bandit decides whether to offer assistance:

```rust
// In src-tauri/src/background_tasks.rs
async fn user_intention_loop(...) {
    loop {
        interval.tick().await;
        
        // 1. Gather context
        let context = gather_context(&db).await?;
        
        // 2. Analyze intention
        let analysis = match analyze_user_intention(&llm_client, &context).await {
            Ok(a) => a,
            Err(_) => continue, // Skip if context unchanged
        };
        
        // 3. Store in database
        store_user_intention(&db, &analysis)?;
        
        // 4. Build bandit context
        let bandit_context = BanditContext {
            user_state: analysis.state.clone(),
            keywords: analysis.keywords.clone(),
            user_intention: analysis.intention.clone(),
            top_apps: context.active_apps.iter()
                .map(|a| a.name.clone())
                .collect(),
            category: context.recent_screenshots.last()
                .map(|s| s.category.clone())
                .unwrap_or_default(),
            time_features: TimeFeatures::from_timestamp(current_timestamp()),
        };
        
        // 5. Ask bandit for decision
        let arm = bandit_manager.decide_action(bandit_context.clone()).await;
        
        // 6. Take action based on arm
        if arm == 1 {
            // Display assistance offer
            show_avatar_notification(&app_handle).await?;
            
            // Wait for user feedback (20 seconds)
            let feedback = wait_for_user_feedback(20).await;
            
            // Train bandit
            bandit_manager.record_feedback(
                bandit_context,
                arm,
                feedback,
            ).await?;
        } else {
            // Arm 0: Stay silent
            // Still record for training
            bandit_manager.record_feedback(
                bandit_context,
                arm,
                UserAction::None,
            ).await?;
        }
    }
}
```

## Configuration

**User Settings**:
- `intention_analysis_interval`: How often to analyze (default: 60 seconds)
- `keyword_similarity_threshold`: Jaccard threshold (default: 0.7)
- `chat_model`: Model for intention analysis (default: gpt-4)

## State Transition Examples

### Example 1: flowing → struggling

**Context Change**:
- Screenshots: Code editor → Code editor + StackOverflow + Error messages
- Apps: VSCode (continuous) → VSCode + Chrome (frequent switching)
- Keywords: ["rust", "coding"] → ["rust", "error", "debugging", "stackoverflow"]

**Bandit Response**: More likely to offer assistance

---

### Example 2: struggling → learning

**Context Change**:
- Screenshots: Error messages → Documentation + Tutorial video
- Apps: Chrome (error searches) → Chrome (docs) + YouTube
- Keywords: ["error", "debugging"] → ["tutorial", "learning", "documentation"]

**Bandit Response**: Less likely to interrupt (user is already seeking help)

---

### Example 3: focused → idle

**Context Change**:
- Screenshots: Document editor → Desktop/screensaver
- Apps: Word (continuous focus) → None (no focus)
- Keywords: ["writing", "document"] → []

**Bandit Response**: Stay silent (user is away)

## Debugging

**View Recent Intentions**:
```sql
SELECT 
    intention,
    state,
    keywords,
    datetime(timestamp, 'unixepoch', 'localtime') as time
FROM user_intentions
ORDER BY timestamp DESC
LIMIT 20;
```

**State Distribution**:
```sql
SELECT 
    state,
    COUNT(*) as count,
    ROUND(COUNT(*) * 100.0 / (SELECT COUNT(*) FROM user_intentions), 2) as percentage
FROM user_intentions
GROUP BY state
ORDER BY count DESC;
```

**Enable Logging**:
```bash
RUST_LOG=loyca_ai::llm::user_intention=debug pnpm tauri dev
```

## Related Code

- `src-tauri/src/llm/user_intention.rs` - Main implementation
- `src-tauri/src/background_tasks.rs` - Integration loop
- `src-tauri/src/contextual_bandit/context.rs` - Bandit context building
- `src-tauri/src/sql/queries/user_intentions.rs` - Database queries

---

**Last Updated**: 2026-01-17
