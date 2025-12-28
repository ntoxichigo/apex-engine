use apex_core::cognitive::{CognitiveCore, SensorData, WorkingMemory, Decision, Experience, ActionType};
use apex_core::error::{Result, ApexError};
use apex_core::genome::SymbolicArchitecture;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use rand::Rng;

#[derive(Debug, Serialize, Deserialize)]
pub struct SymbolicBrain {
    architecture: SymbolicArchitecture,
    rules: Vec<Rule>,
    facts: HashMap<String, FactValue>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Rule {
    pub conditions: Vec<Condition>,
    pub action: ActionType,
    pub priority: u8,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Condition {
    FactExists(String),
    FactValueGreaterThan(String, f32),
    FactValueLessThan(String, f32),
    FactValueEquals(String, FactValue),
    Not(Box<Condition>),
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum FactValue {
    Boolean(bool),
    Float(f32),
    String(String),
}

impl SymbolicBrain {
    pub fn new(architecture: SymbolicArchitecture) -> Self {
        // In a real scenario, rules would be generated from the genome or loaded.
        // For now, we initialize with a basic survival set that respects the architecture limits.
        let mut rules = Vec::new();
        
        // Rule 1: If energy < 0.3, Consume
        rules.push(Rule {
            conditions: vec![Condition::FactValueLessThan("energy".to_string(), 0.3)],
            action: ActionType::Consume,
            priority: 10,
        });
        
        // Rule 2: If health < 0.5, Reproduce (Panic reproduction strategy)
        rules.push(Rule {
            conditions: vec![Condition::FactValueLessThan("health".to_string(), 0.5)],
            action: ActionType::Reproduce,
            priority: 5,
        });

        // Rule 3: If signal_strength > 0.8, Attack (Aggressive response)
        rules.push(Rule {
            conditions: vec![Condition::FactValueGreaterThan("max_signal".to_string(), 0.8)],
            action: ActionType::Attack,
            priority: 8,
        });

        Self {
            architecture,
            rules,
            facts: HashMap::new(),
        }
    }

    fn evaluate_condition(&self, condition: &Condition) -> bool {
        match condition {
            Condition::FactExists(key) => self.facts.contains_key(key),
            Condition::FactValueGreaterThan(key, val) => {
                if let Some(FactValue::Float(v)) = self.facts.get(key) {
                    *v > *val
                } else {
                    false
                }
            },
            Condition::FactValueLessThan(key, val) => {
                if let Some(FactValue::Float(v)) = self.facts.get(key) {
                    *v < *val
                } else {
                    false
                }
            },
            Condition::FactValueEquals(key, val) => {
                if let Some(v) = self.facts.get(key) {
                    v == val
                } else {
                    false
                }
            },
            Condition::Not(inner) => !self.evaluate_condition(inner),
        }
    }

    fn infer(&mut self) -> ActionType {
        // Sort rules by priority
        let mut applicable_rules: Vec<&Rule> = self.rules.iter()
            .filter(|r| r.conditions.iter().all(|c| self.evaluate_condition(c)))
            .collect();
            
        applicable_rules.sort_by(|a, b| b.priority.cmp(&a.priority));

        if let Some(rule) = applicable_rules.first() {
            rule.action.clone()
        } else {
            ActionType::Idle
        }
    }
}

impl CognitiveCore for SymbolicBrain {
    fn think(&mut self, sensors: &SensorData, _memory: &mut WorkingMemory) -> Result<Decision> {
        // 1. Perception: Populate Fact Base
        self.facts.clear();
        self.facts.insert("energy".to_string(), FactValue::Float(sensors.energy_level));
        self.facts.insert("health".to_string(), FactValue::Float(sensors.health_level));
        
        let max_signal = sensors.signals.iter()
            .map(|s| s.strength)
            .fold(0.0, f32::max);
        self.facts.insert("max_signal".to_string(), FactValue::Float(max_signal));

        // 2. Inference
        let action = self.infer();

        // 3. Movement Logic (Symbolic needs explicit movement rules too, but for now random walk + bias)
        // In a full implementation, movement would be an output of the rule system (e.g., SetFact("move_x", 1.0))
        let mut rng = rand::thread_rng();
        let move_x = rng.gen_range(-1.0..1.0);
        let move_y = rng.gen_range(-1.0..1.0);

        Ok(Decision {
            movement: (move_x, move_y),
            action,
            communication: None,
            focus_point: (0.0, 0.0),
        })
    }

    fn learn(&mut self, experience: &Experience) {
        // Rule Induction Logic (Simplified)
        // If outcome was bad (health loss), try to find the rule that fired and lower its priority
        if experience.outcome.health_change < 0.0 {
            // This requires knowing WHICH rule fired. 
            // For this stateless implementation, we'd need to store the last fired rule index in memory.
            // We'll skip for now to maintain the trait signature, but in production this needs state tracking.
        }
    }

    fn serialize_state(&self) -> Result<Vec<u8>> {
        bincode::serialize(self).map_err(|e| ApexError::SerializationError(e.to_string()))
    }

    fn load_state(&mut self, data: &[u8]) -> Result<()> {
        let state: SymbolicBrain = bincode::deserialize(data)
            .map_err(|e| ApexError::SerializationError(e.to_string()))?;
        self.rules = state.rules;
        // We don't load facts, they are transient
        Ok(())
    }

    fn complexity(&self) -> f64 {
        self.rules.len() as f64
    }

    fn brain_type(&self) -> String {
        "symbolic".to_string()
    }
}
