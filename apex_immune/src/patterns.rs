use serde::{Deserialize, Serialize};
use regex::Regex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorPattern {
    pub name: String,
    pub description: String,
    pub pattern_type: PatternType,
    pub severity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PatternType {
    EnergySpike { threshold: f64, window: u64 },
    ReproductionBurst { count: u64, window: u64 },
    StaticBehavior { duration: u64 },
    ErraticMovement { variance_threshold: f64 },
    ResourceHoarding { amount: f64 },
    CodePattern { regex: String },
}

pub struct PatternMatcher {
    patterns: Vec<BehaviorPattern>,
}

impl PatternMatcher {
    pub fn new() -> Self {
        let patterns = vec![
            BehaviorPattern {
                name: "Energy Vampire".to_string(),
                description: "Agent rapidly drains resources from others".to_string(),
                pattern_type: PatternType::EnergySpike {
                    threshold: 50.0,
                    window: 100,
                },
                severity: 0.8,
            },
            BehaviorPattern {
                name: "Reproduction Bomb".to_string(),
                description: "Agent creates excessive offspring".to_string(),
                pattern_type: PatternType::ReproductionBurst {
                    count: 10,
                    window: 50,
                },
                severity: 0.9,
            },
            BehaviorPattern {
                name: "Zombie Agent".to_string(),
                description: "Agent shows no activity despite resources".to_string(),
                pattern_type: PatternType::StaticBehavior {
                    duration: 500,
                },
                severity: 0.3,
            },
            BehaviorPattern {
                name: "Chaotic Mover".to_string(),
                description: "Agent exhibits random, purposeless movement".to_string(),
                pattern_type: PatternType::ErraticMovement {
                    variance_threshold: 2.0,
                },
                severity: 0.4,
            },
            BehaviorPattern {
                name: "Resource Hoarder".to_string(),
                description: "Agent accumulates resources without using them".to_string(),
                pattern_type: PatternType::ResourceHoarding {
                    amount: 300.0,
                },
                severity: 0.6,
            },
        ];
        
        Self { patterns }
    }
    
    pub fn match_patterns(&self, agent_data: &AgentBehaviorData) -> Vec<PatternMatch> {
        let mut matches = Vec::new();
        
        for pattern in &self.patterns {
            if let Some(confidence) = self.check_pattern(pattern, agent_data) {
                matches.push(PatternMatch {
                    pattern_name: pattern.name.clone(),
                    confidence,
                    severity: pattern.severity,
                });
            }
        }
        
        matches
    }
    
    fn check_pattern(&self, pattern: &BehaviorPattern, data: &AgentBehaviorData) -> Option<f64> {
        match &pattern.pattern_type {
            PatternType::EnergySpike { threshold, window } => {
                if data.energy_changes.len() >= *window as usize {
                    let recent = &data.energy_changes[data.energy_changes.len() - *window as usize..];
                    let total_gain: f64 = recent.iter().filter(|&&x| x > 0.0).sum();
                    
                    if total_gain > *threshold {
                        Some((total_gain / threshold).min(1.0))
                    } else {
                        None
                    }
                } else {
                    None
                }
            },
            PatternType::ReproductionBurst { count, window } => {
                if data.reproduction_times.len() >= *count as usize {
                    let recent = &data.reproduction_times[data.reproduction_times.len() - *count as usize..];
                    let time_span = recent.last().unwrap() - recent.first().unwrap();
                    
                    if time_span < *window {
                        Some(1.0 - (time_span as f64 / *window as f64))
                    } else {
                        None
                    }
                } else {
                    None
                }
            },
            PatternType::StaticBehavior { duration } => {
                if data.position_history.len() >= 10 {
                    let recent = &data.position_history[data.position_history.len() - 10..];
                    let variance = self.calculate_position_variance(recent);
                    
                    if variance < 0.1 && data.current_age > *duration {
                        Some(1.0 - variance)
                    } else {
                        None
                    }
                } else {
                    None
                }
            },
            PatternType::ErraticMovement { variance_threshold } => {
                if data.position_history.len() >= 20 {
                    let recent = &data.position_history[data.position_history.len() - 20..];
                    let variance = self.calculate_position_variance(recent);
                    
                    if variance > *variance_threshold {
                        Some((variance / variance_threshold).min(1.0))
                    } else {
                        None
                    }
                } else {
                    None
                }
            },
            PatternType::ResourceHoarding { amount } => {
                if data.current_energy > *amount && data.energy_expenditure < 10.0 {
                    Some((data.current_energy / amount).min(1.0))
                } else {
                    None
                }
            },
            PatternType::CodePattern { regex } => {
                if let Ok(re) = Regex::new(regex) {
                    if re.is_match(&data.genome_signature) {
                        Some(1.0)
                    } else {
                        None
                    }
                } else {
                    None
                }
            },
        }
    }
    
    fn calculate_position_variance(&self, positions: &[(f64, f64)]) -> f64 {
        if positions.is_empty() {
            return 0.0;
        }
        
        let mean_x = positions.iter().map(|p| p.0).sum::<f64>() / positions.len() as f64;
        let mean_y = positions.iter().map(|p| p.1).sum::<f64>() / positions.len() as f64;
        
        let variance_x = positions.iter()
            .map(|p| (p.0 - mean_x).powi(2))
            .sum::<f64>() / positions.len() as f64;
        let variance_y = positions.iter()
            .map(|p| (p.1 - mean_y).powi(2))
            .sum::<f64>() / positions.len() as f64;
        
        (variance_x + variance_y).sqrt()
    }
    
    pub fn add_pattern(&mut self, pattern: BehaviorPattern) {
        self.patterns.push(pattern);
    }
    
    pub fn get_patterns(&self) -> &[BehaviorPattern] {
        &self.patterns
    }
}

#[derive(Debug, Clone)]
pub struct AgentBehaviorData {
    pub agent_id: uuid::Uuid,
    pub current_energy: f64,
    pub current_age: u64,
    pub energy_changes: Vec<f64>,
    pub reproduction_times: Vec<u64>,
    pub position_history: Vec<(f64, f64)>,
    pub energy_expenditure: f64,
    pub genome_signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternMatch {
    pub pattern_name: String,
    pub confidence: f64,
    pub severity: f64,
}

impl Default for PatternMatcher {
    fn default() -> Self {
        Self::new()
    }
}
