use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::error::Result;

/// Represents the raw sensory input available to an agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorData {
    /// Visual grid data (simplified as a vector for now)
    pub visual_input: Vec<f32>,
    /// Detected signals from other agents
    pub signals: Vec<Signal>,
    /// Internal energy level (0.0 to 1.0)
    pub energy_level: f32,
    /// Health level (0.0 to 1.0)
    pub health_level: f32,
    /// Local gradient information (e.g., resource scent)
    pub gradients: HashMap<String, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub source_id: uuid::Uuid,
    pub content: Vec<u8>,
    pub strength: f32,
}

/// Represents the agent's short-term working memory.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkingMemory {
    pub registers: HashMap<String, f64>,
    pub attention_buffer: Vec<f32>,
}

/// The output of the cognitive process.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decision {
    /// Movement vector (x, y)
    pub movement: (f32, f32),
    /// Action to perform
    pub action: ActionType,
    /// Communication output
    pub communication: Option<Vec<u8>>,
    /// Focus of attention for next tick
    pub focus_point: (f32, f32),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ActionType {
    Idle,
    Consume,
    Attack,
    Reproduce,
    Communicate,
    Special,
    Trade,
}

/// Records a single step of interaction for learning.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experience {
    pub sensor_snapshot: SensorData,
    pub decision_taken: Decision,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outcome {
    pub energy_change: f32,
    pub health_change: f32,
    pub raw_reward: f32,
}

/// The core trait that all agent brains must implement.
/// This allows for heterogeneous agent architectures (Neural, Symbolic, Hybrid).
pub trait CognitiveCore: std::fmt::Debug + Send + Sync {
    /// Process sensory input and internal state to produce an action plan.
    fn think(&mut self, sensors: &SensorData, memory: &mut WorkingMemory) -> Result<Decision>;

    /// Update internal models based on the outcome of actions.
    fn learn(&mut self, experience: &Experience);

    /// Serialize the cognitive state (weights, rules) for reproduction/persistence.
    fn serialize_state(&self) -> Result<Vec<u8>>;
    
    /// Load state from serialized data.
    fn load_state(&mut self, data: &[u8]) -> Result<()>;
    
    /// Return the complexity/cost of this brain (for metabolic calculations).
    fn complexity(&self) -> f64;

    /// Returns the type identifier for this brain.
    fn brain_type(&self) -> String;
}
