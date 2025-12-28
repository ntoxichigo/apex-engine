use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NeuralSignal {
    pub id: Uuid,
    pub sender: Uuid,
    pub receiver: Option<Uuid>,
    pub signal_type: SignalType,
    pub priority: SignalPriority,
    pub payload: Vec<f64>,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum SignalPriority {
    Critical = 4,
    High = 3,
    Medium = 2,
    Low = 1,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SignalType {
    Sensory { modality: SensoryModality },
    Motor { action: String },
    Cognitive { thought: String },
    Emotional { valence: f64, arousal: f64 },
    Metabolic { resource_type: String, amount: f64 },
    Social { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SensoryModality {
    Visual,
    Chemical,
    Tactile,
    Energy,
    Health,
}

impl NeuralSignal {
    pub fn new(sender: Uuid, signal_type: SignalType, priority: SignalPriority) -> Self {
        Self {
            id: Uuid::new_v4(),
            sender,
            receiver: None,
            signal_type,
            priority,
            payload: Vec::new(),
            timestamp: 0,
        }
    }
    
    pub fn with_receiver(mut self, receiver: Uuid) -> Self {
        self.receiver = Some(receiver);
        self
    }
    
    pub fn with_payload(mut self, payload: Vec<f64>) -> Self {
        self.payload = payload;
        self
    }
    
    pub fn with_timestamp(mut self, timestamp: u64) -> Self {
        self.timestamp = timestamp;
        self
    }
    
    pub fn is_broadcast(&self) -> bool {
        self.receiver.is_none()
    }
}

pub struct SignalRouter {
    signal_buffer: Vec<NeuralSignal>,
    max_buffer_size: usize,
}

impl SignalRouter {
    pub fn new(max_buffer_size: usize) -> Self {
        Self {
            signal_buffer: Vec::new(),
            max_buffer_size,
        }
    }
    
    pub fn route_signal(&mut self, signal: NeuralSignal) {
        if self.signal_buffer.len() >= self.max_buffer_size {
            // Remove lowest priority signals
            self.signal_buffer.sort_by(|a, b| b.priority.cmp(&a.priority));
            self.signal_buffer.truncate(self.max_buffer_size - 1);
        }
        
        self.signal_buffer.push(signal);
    }
    
    pub fn get_signals_for(&mut self, receiver: &Uuid) -> Vec<NeuralSignal> {
        let (matching, remaining): (Vec<_>, Vec<_>) = self.signal_buffer.drain(..)
            .partition(|s| s.receiver.as_ref() == Some(receiver) || s.is_broadcast());
        
        self.signal_buffer = remaining;
        matching
    }
    
    pub fn get_all_signals(&mut self) -> Vec<NeuralSignal> {
        self.signal_buffer.drain(..).collect()
    }
    
    pub fn clear_old_signals(&mut self, current_time: u64, max_age: u64) {
        self.signal_buffer.retain(|s| current_time - s.timestamp < max_age);
    }
    
    pub fn buffer_size(&self) -> usize {
        self.signal_buffer.len()
    }
}

impl Default for SignalRouter {
    fn default() -> Self {
        Self::new(10000)
    }
}
