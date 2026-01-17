# Contextual Bandit System

## Overview

Loyca.ai uses a **Neural Contextual Bandit** to learn when to offer assistance to the user. This is a simplified reinforcement learning system that adapts its behavior based on user feedback.

**Paper**: [Neural Contextual Bandits with UCB-based Exploration (Zhou et al. 2019)](https://arxiv.org/pdf/1911.04462)

**Algorithm**: Neural UCB-Diagonal (NeuralUCB-Diag)

## Problem Formulation

### Decision Problem
Given the user's current context (screen activity, apps, intention, state), should the assistant:
- **Arm 0**: Stay silent (don't offer assistance)
- **Arm 1**: Display alert and offer assistance

### Contextual Bandit Flow

```
1. Observe Context (user state, apps, keywords, etc.)
   ↓
2. Select Arm (stay silent OR offer assistance)
   ↓
3. [If Arm 1] Display alert for 20 seconds
   ↓
4. Collect User Feedback (accept, reject, or ignore)
   ↓
5. Compute Reward based on feedback + user state
   ↓
6. Train Neural Network with (context, arm, reward)
   ↓
7. Update model weights in database
```

## Architecture

### File Structure

```
src-tauri/src/contextual_bandit/
├── mod.rs                  # Module exports
├── context.rs              # Context feature extraction & rewards
├── neural_ucb_diag.rs      # Core NeuralUCB-Diag algorithm
├── manager.rs              # Training and inference coordinator
├── notifications.rs        # Avatar notification system
└── tests.rs                # Unit tests for the bandit
```

### Key Components

#### 1. Context Features (`context.rs`)

The `BanditContext` struct extracts features from the user's state:

```rust
pub struct BanditContext {
    pub user_state: String,       // flowing, struggling, idle, etc.
    pub top_apps: Vec<String>,    // Recently focused apps
    pub keywords: Vec<String>,    // Current keywords from analysis
    pub user_intention: String,   // Detected user intention
    pub time_features: TimeFeatures, // Hour of day, day of week
    pub category: String,         // Current activity category
}

impl BanditContext {
    pub fn to_feature_vector(&self) -> Vec<f32> {
        // Converts context to fixed-size float vector
        // One-hot encoding for categorical features
        // Normalized values for numerical features
    }
}
```

**Feature Encoding**:
- User state: One-hot (7 states)
- Top apps: Binary vector (presence/absence of common apps)
- Keywords: TF-IDF or binary encoding
- Time features: Normalized hour, cyclical day encoding
- Category: One-hot (15 categories)

**Total Dimensions**: ~100-200 features (configurable)

#### 2. Reward Computation (`context.rs`)

Rewards depend on **user action** and **user state**.

```rust
impl BanditContext {
    pub fn compute_reward(&self, arm: usize, user_action: UserAction) -> f32 {
        const NO_ASSIST: usize = 0;
        const ASSIST: usize = 1;

        match arm {
            NO_ASSIST => {
                // Arm 0: Staying silent
                match self.user_state.as_str() {
                    "flowing" | "focused" => 1.0, // Good to stay silent when productive
                    "struggling" => -1.0,         // Bad to stay silent when struggling
                    "idle" => -0.3,               // Slightly negative
                    _ => 0.0,
                }
                // (Plus transition penalties...)
            }
            ASSIST => {
                match user_action {
                    UserAction::Accept => {
                        // Arm 1: Offered help and user accepted
                        let base_reward = match self.user_state.as_str() {
                            "struggling" => 1.0,
                            "idle" => 0.7,
                            "learning" => 0.6,
                            "focused" | "flowing" => 0.3,
                            _ => 0.1,
                        };
                        // (Plus bonus for helping when many transitions...)
                        base_reward
                    }
                    UserAction::Reject => {
                        // Arm 1: Offered help but user rejected
                         match self.user_state.as_str() {
                            "flowing" | "focused" => -1.0, // Terrible interruption
                            "struggling" => -0.2,
                            _ => -0.5,
                        }
                    }
                    UserAction::Omit => {
                        // Arm 1: Offered help but user ignored (timed out)
                        match self.user_state.as_str() {
                            "flowing" | "focused" => -0.5,
                            "struggling" => -0.1,
                            _ => -0.3,
                        }
                    }
                    _ => 0.0,
                }
            }
            _ => 0.0,
        }
    }
}
```

**Design Philosophy**:
- **High rewards** when assistance is accepted by a struggling user.
- **Heavy Penalties** for interrupting flow (`flowing` or `focused`).
- **Nuanced logic** for "Omitted" (ignored) notifications vs explicit Rejections.

#### 3. Neural UCB-Diag Algorithm (`neural_ucb_diag.rs`)

**Neural Network Architecture**:
```
Input Layer (context features)
    ↓
Hidden Layer 1 (128 units, ReLU)
    ↓
Hidden Layer 2 (64 units, ReLU)
    ↓
Output Layer (2 units, one per arm)
```

**Upper Confidence Bound (UCB)**:
The algorithm balances:
- **Exploitation**: Choose the arm with highest predicted reward
- **Exploration**: Add uncertainty bonus to encourage trying less-explored arms

```rust
fn select_arm(&self, context: &Tensor) -> usize {
    let predicted_rewards = self.forward(context); // Neural network output
    let uncertainties = self.compute_uncertainty(context); // UCB bonus
    
    let ucb_values = predicted_rewards + self.lambda * uncertainties;
    
    argmax(ucb_values) // Select arm with highest UCB value
}
```

**Uncertainty Computation**:
- Based on gradient magnitude (diagonal approximation)
- Higher uncertainty for contexts less similar to training data
- Encourages exploration of novel situations

**Training**:
```rust
fn train_step(&mut self, context: &Tensor, arm: usize, reward: f32) {
    // Forward pass
    let prediction = self.forward(context);
    
    // Loss: MSE between predicted and actual reward for selected arm
    let loss = (prediction[arm] - reward).powi(2);
    
    // Backward pass (gradient descent)
    let gradients = self.compute_gradients(loss, context);
    self.update_weights(gradients);
    
    // Update gradient history for uncertainty estimation
    self.update_gradient_history(gradients);
}
```

**Hyperparameters** (in `neural_ucb_diag.rs`):
- Learning rate: `0.001`
- Lambda (exploration weight): `0.1` - `1.0`
- Network depth: 2 hidden layers
- Update frequency: After every action

#### 4. Bandit Manager (`manager.rs`)

Coordinates the overall bandit system.

```rust
pub struct BanditManager {
    model: NeuralUCBDiag,
    db: Arc<Mutex<Connection>>,
    context_extractor: ContextExtractor,
}

impl BanditManager {
    pub async fn decide_action(&self, current_context: BanditContext) -> usize {
        let features = current_context.to_feature_vector();
        let arm = self.model.select_arm(&features);
        arm
    }
    
    pub async fn record_feedback(&mut self, 
        context: BanditContext, 
        arm: usize, 
        user_action: UserAction
    ) {
        let reward = context.compute_reward(arm, user_action);
        let features = context.to_feature_vector();
        
        // Train model
        self.model.train_step(&features, arm, reward);
        
        // Save weights to database
        self.save_weights_to_db().await;
        
        // Log to bandit_history table
        self.log_to_history(context, arm, reward).await;
    }
    
    async fn save_weights_to_db(&self) {
        let weights_blob = self.model.serialize_weights();
        // UPDATE bandit_weights SET weights = ?, updated_at = ? WHERE id = 1
    }
    
    pub async fn load_weights_from_db(&mut self) {
        // SELECT weights FROM bandit_weights WHERE id = 1
        let weights_blob = ...;
        self.model.deserialize_weights(weights_blob);
    }
}
```

**Lifecycle**:
1. **Startup**: Load weights from database
2. **Runtime**: Make decisions, collect feedback, train
3. **Shutdown**: Save final weights (also saved after each update)

## Integration with Main Application

### Trigger Points

The bandit is invoked from `src-tauri/src/background_tasks.rs` after user intention analysis:

```rust
async fn analyze_user_intention(...) {
    // 1. Get user intention from LLM
    let intention_data = llm::analyze_intention(...).await?;
    
    // 2. Build context
    let context = BanditContext {
        user_state: intention_data.state,
        keywords: intention_data.keywords,
        // ... other fields
    };
    
    // 3. Query bandit
    let arm = bandit_manager.decide_action(context).await;
    
    // 4. Take action
    if arm == 1 {
        // Display avatar notification
        show_assistance_alert().await;
        
        // Wait for user feedback (20 seconds timeout)
        match wait_for_user_response().await {
            Some(action) => {
                // Record feedback and train
                bandit_manager.record_feedback(context, arm, action).await;
            }
            None => {
                // Timeout = ignored
                bandit_manager.record_feedback(context, arm, UserAction::Ignore).await;
            }
        }
    } else {
        // Arm 0: Stay silent
        // Still record as feedback for training
        bandit_manager.record_feedback(context, arm, UserAction::None).await;
    }
}
```

### User Feedback Collection

Avatar notification (see `notifications.rs`):
```svelte
<!-- Avatar displays alert for 20 seconds -->
<div class="alert">
  <button on:click={() => acceptHelp()}>Accept</button>
  <button on:click={() => rejectHelp()}>Dismiss</button>
</div>
```

**Backend handler**:
```rust
#[tauri::command]
async fn user_responded(action: String) {
    // action: "accept" | "reject"
    emit_event("bandit_feedback", action);
}
```

## Model Persistence

**Database Table**: `bandit_weights`

```sql
CREATE TABLE bandit_weights (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    weights BLOB NOT NULL,
    updated_at INTEGER NOT NULL
);
```

**Serialization Format**:
- Binary format using `serde` and `bincode` (or custom format)
- Includes: layer weights, biases, gradient history
- Compressed with `flate2` if large

**Save Strategy**:
- Save after every training step (or batch of steps)
- Atomic write to prevent corruption

## Evaluation & Monitoring

### Metrics

Track in `bandit_history` table:
- **Total Reward**: Sum of rewards over time
- **Acceptance Rate**: % of Arm 1 actions that are accepted
- **Regret**: Difference between optimal and actual cumulative reward
- **Exploration Rate**: % of decisions where exploration dominates

### Debugging

```rust
// In tests.rs or separate debug module
pub fn analyze_bandit_performance() {
    let conn = get_db_connection();
    
    let total_reward: f32 = conn.query_row(
        "SELECT SUM(reward) FROM bandit_history",
        [],
        |row| row.get(0),
    )?;
    
    let acceptance_rate: f32 = conn.query_row(
        "SELECT 
            COUNT(CASE WHEN reward > 1.0 THEN 1 END) * 100.0 / 
            COUNT(CASE WHEN arm = 1 THEN 1 END)
         FROM bandit_history
         WHERE arm = 1",
        [],
        |row| row.get(0),
    )?;
    
    println!("Total Reward: {}", total_reward);
    println!("Acceptance Rate: {}%", acceptance_rate);
}
```

## Tuning the Bandit

### Hyperparameter Tuning

1. **Lambda (exploration weight)**: 
   - Too high → too exploratory (random behavior)
   - Too low → too exploitative (stuck in local optimum)
   - Typical range: `0.1` - `1.0`

2. **Learning Rate**:
   - Controls how fast the model adapts
   - Too high → unstable learning
   - Too low → slow adaptation
   - Typical range: `0.0001` - `0.01`

3. **Network Architecture**:
   - More layers/units → higher capacity, risk of overfitting
   - Fewer layers/units → faster, risk of underfitting
   - Current: 2 hidden layers (128, 64 units)

### Reward Function Design

Adjust rewards in `context.rs::compute_reward()` if:
- Model is too conservative (rarely offers help)
- Model is too aggressive (offers help too often)
- Certain states are mishandled

**Example Adjustment**:
```rust
// If model ignores struggling users, increase reward:
"struggling" => 3.0,  // was 2.0
```

## Testing

See `src-tauri/src/contextual_bandit/tests.rs` for unit tests.

**Test Scenarios**:
1. Feature extraction from various contexts
2. Reward computation for all (state, arm, action) combinations
3. Model training convergence
4. Arm selection consistency
5. Weight serialization/deserialization

**Run Tests**:
```bash
cargo test --package loyca-ai --lib contextual_bandit
```

## Future Improvements

1. **Batched Training**: Accumulate experiences, train in batches
2. **Replay Buffer**: Store past (context, arm, reward) tuples, sample for training
3. **Multi-Armed Bandit**: More than 2 arms (e.g., different types of assistance)
4. **Contextual Features**: Add more context (time since last assistance, user activity patterns)
5. **Online Evaluation**: A/B testing with different reward functions or models
6. **Personalization**: Separate models per user or user cluster

## Related Code

- `src-tauri/src/contextual_bandit/neural_ucb_diag.rs` - Core algorithm
- `src-tauri/src/contextual_bandit/context.rs` - Feature extraction & rewards
- `src-tauri/src/contextual_bandit/manager.rs` - Training coordinator
- `src-tauri/src/background_tasks.rs` - Integration into main loop
- `src/routes/avatar/+page.svelte` - User feedback UI

## References

- [Neural Contextual Bandits with UCB-based Exploration](https://arxiv.org/pdf/1911.04462)
- [Candle Neural Network Framework](https://github.com/huggingface/candle)
- [Contextual Bandits Overview](https://en.wikipedia.org/wiki/Multi-armed_bandit#Contextual_bandit)

---

**Last Updated**: 2026-01-17
