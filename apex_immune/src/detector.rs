use apex_core::agent::Agent;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Threat {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub threat_type: ThreatType,
    pub level: ThreatLevel,
    pub detection_time: u64,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ThreatType {
    ExcessiveResourceConsumption,
    MaliciousReplication,
    SystemExploit,
    AnomalousBehavior,
    InfiniteLoop,
    MemoryViolation,
    EnergyTheft,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThreatLevel {
    Low,
    Medium,
    High,
    Critical,
}

pub struct ThreatDetector {
    detected_threats: Vec<Threat>,
    agent_history: HashMap<Uuid, AgentHistory>,
    detection_threshold: f64,
}

#[derive(Debug, Clone)]
struct AgentHistory {
    energy_samples: Vec<f64>,
    reproduction_count: u64,
    _resource_consumption: f64,
    cpu_time: u64,
    anomaly_score: f64,
}

impl ThreatDetector {
    pub fn new(detection_threshold: f64) -> Self {
        Self {
            detected_threats: Vec::new(),
            agent_history: HashMap::new(),
            detection_threshold,
        }
    }
    
    pub fn analyze_agent(&mut self, agent: &Agent, current_time: u64) -> Option<Threat> {
        // Get or create history and extract needed data
        let (reproduction_count, energy_samples_len, recent_avg, old_avg, cpu_time) = {
            let history = self.agent_history.entry(agent.id)
                .or_insert_with(|| AgentHistory {
                    energy_samples: Vec::new(),
                    reproduction_count: 0,
                    _resource_consumption: 0.0,
                    cpu_time: 0,
                    anomaly_score: 0.0,
                });
            
            // Update history
            history.energy_samples.push(agent.energy as f64);
            if history.energy_samples.len() > 100 {
                history.energy_samples.remove(0);
            }
            
            let len = history.energy_samples.len();
            let (recent, old) = if len >= 10 {
                let recent = history.energy_samples[len-10..].iter().sum::<f64>() / 10.0;
                let old = history.energy_samples[0..10].iter().sum::<f64>() / 10.0;
                (recent, old)
            } else {
                (0.0, 0.0)
            };
            
            (history.reproduction_count, len, recent, old, history.cpu_time)
        };
        
        // Calculate anomaly score before borrowing history mutably again
        let anomaly_score = self.calculate_anomaly_score(agent, reproduction_count);
        
        // Now update history with anomaly score
        if let Some(history) = self.agent_history.get_mut(&agent.id) {
            history.anomaly_score = anomaly_score;
        }
        
        // Check for threats
        let mut evidence = Vec::new();
        let mut threat_type = None;
        let mut level = ThreatLevel::Low;
        
        // 1. Excessive energy accumulation
        if agent.energy > 500.0 {
            evidence.push(format!("Energy: {:.1}", agent.energy));
            threat_type = Some(ThreatType::ExcessiveResourceConsumption);
            level = ThreatLevel::Medium;
        }
        
        // 2. Rapid energy growth (potential theft)
        if energy_samples_len >= 10 {
            if recent_avg > old_avg * 2.0 && recent_avg > 100.0 {
                evidence.push(format!("Energy growth: {:.1}x", recent_avg / old_avg.max(1.0)));
                threat_type = Some(ThreatType::EnergyTheft);
                level = ThreatLevel::High;
            }
        }
        
        // 3. Excessive reproduction
        if reproduction_count > 50 {
            evidence.push(format!("Reproductions: {}", reproduction_count));
            threat_type = Some(ThreatType::MaliciousReplication);
            level = ThreatLevel::Critical;
        }
        
        // 4. Anomalous genome structure
        let layer_count = match &agent.genome.architecture {
            apex_core::genome::ArchitectureChromosome::Neural(arch) => arch.layers.len(),
            apex_core::genome::ArchitectureChromosome::Symbolic(_) => 0,
            apex_core::genome::ArchitectureChromosome::Hybrid(arch) => arch.neural_component.layers.len(),
        };
        if layer_count > 8 {
            evidence.push(format!("Genome layers: {}", layer_count));
            threat_type = Some(ThreatType::AnomalousBehavior);
            level = ThreatLevel::Medium;
        }
        
        // 5. Infinite loop detection (high CPU time with no progress)
        if cpu_time > 10_000_000 && agent.age < 100 {
            evidence.push(format!("CPU time: {}, Age: {}", cpu_time, agent.age));
            threat_type = Some(ThreatType::InfiniteLoop);
            level = ThreatLevel::High;
        }
        
        // 6. NaN/Infinite position (memory violation indicator)
        if !agent.position.0.is_finite() || !agent.position.1.is_finite() {
            evidence.push(format!("Invalid position: ({}, {})", agent.position.0, agent.position.1));
            threat_type = Some(ThreatType::MemoryViolation);
            level = ThreatLevel::Critical;
        }
        
        // Anomaly score already calculated above
        if anomaly_score > self.detection_threshold {
            evidence.push(format!("Anomaly score: {:.3}", anomaly_score));
            if threat_type.is_none() {
                threat_type = Some(ThreatType::AnomalousBehavior);
            }
        }
        
        // Create threat if detected
        if let Some(ttype) = threat_type {
            let threat = Threat {
                id: Uuid::new_v4(),
                agent_id: agent.id,
                threat_type: ttype,
                level,
                detection_time: current_time,
                evidence,
            };
            
            self.detected_threats.push(threat.clone());
            Some(threat)
        } else {
            None
        }
    }
    
    fn calculate_anomaly_score(&self, agent: &Agent, reproduction_count: u64) -> f64 {
        let mut score = 0.0;
        
        // Energy anomaly
        let energy_ratio = agent.energy / 100.0;
        if energy_ratio > 2.0 {
            score += (energy_ratio - 2.0) * 0.3;
        }
        
        // Reproduction rate anomaly
        let reproduction_rate = reproduction_count as f64 / agent.age.max(1) as f64;
        if reproduction_rate > 0.1 {
            score += ((reproduction_rate - 0.1) * 5.0) as f32;
        }
        
        // Genome complexity anomaly
        let layer_count = match &agent.genome.architecture {
            apex_core::genome::ArchitectureChromosome::Neural(arch) => arch.layers.len(),
            apex_core::genome::ArchitectureChromosome::Symbolic(_) => 0,
            apex_core::genome::ArchitectureChromosome::Hybrid(arch) => arch.neural_component.layers.len(),
        };
        if layer_count > 6 {
            score += ((layer_count - 6) as f64 * 0.1) as f32;
        }
        
        // Health anomaly (too high for age)
        if agent.health > 90.0 && agent.age > 1000 {
            score += 0.2;
        }
        
        (score.min(1.0)) as f64
    }
    
    pub fn record_reproduction(&mut self, agent_id: Uuid) {
        if let Some(history) = self.agent_history.get_mut(&agent_id) {
            history.reproduction_count += 1;
        }
    }
    
    pub fn record_cpu_time(&mut self, agent_id: Uuid, cpu_time: u64) {
        if let Some(history) = self.agent_history.get_mut(&agent_id) {
            history.cpu_time += cpu_time;
        }
    }
    
    pub fn get_threats(&self) -> &[Threat] {
        &self.detected_threats
    }
    
    pub fn get_threats_by_level(&self, min_level: ThreatLevel) -> Vec<&Threat> {
        self.detected_threats.iter()
            .filter(|t| t.level >= min_level)
            .collect()
    }
    
    pub fn clear_old_threats(&mut self, current_time: u64, max_age: u64) {
        self.detected_threats.retain(|t| current_time - t.detection_time < max_age);
    }
    
    pub fn get_agent_anomaly_score(&self, agent_id: &Uuid) -> f64 {
        self.agent_history.get(agent_id)
            .map(|h| h.anomaly_score)
            .unwrap_or(0.0)
    }
}

impl Default for ThreatDetector {
    fn default() -> Self {
        Self::new(0.7)
    }
}
