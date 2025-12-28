use crate::detector::Threat;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantineReason {
    pub threat: Threat,
    pub action_taken: QuarantineAction,
    pub quarantine_start: u64,
    pub duration: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuarantineAction {
    Isolate,           // Prevent interaction with other agents
    EnergyThrottle,    // Reduce energy gain rate
    ReproductionBlock, // Prevent reproduction
    Terminate,         // Remove from simulation
    Monitor,           // Increased surveillance
}

pub struct QuarantineSystem {
    quarantined: HashMap<Uuid, QuarantineReason>,
    monitored: HashSet<Uuid>,
    terminated: HashSet<Uuid>,
    action_history: Vec<QuarantineEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantineEvent {
    pub agent_id: Uuid,
    pub action: QuarantineAction,
    pub reason: String,
    pub timestamp: u64,
}

impl QuarantineSystem {
    pub fn new() -> Self {
        Self {
            quarantined: HashMap::new(),
            monitored: HashSet::new(),
            terminated: HashSet::new(),
            action_history: Vec::new(),
        }
    }
    
    pub fn process_threat(&mut self, threat: Threat, current_time: u64) -> QuarantineAction {
        let action = self.determine_action(&threat);
        
        let reason = QuarantineReason {
            threat: threat.clone(),
            action_taken: action.clone(),
            quarantine_start: current_time,
            duration: self.calculate_duration(&action),
        };
        
        match &action {
            QuarantineAction::Isolate => {
                self.quarantined.insert(threat.agent_id, reason);
            },
            QuarantineAction::EnergyThrottle => {
                self.quarantined.insert(threat.agent_id, reason);
            },
            QuarantineAction::ReproductionBlock => {
                self.quarantined.insert(threat.agent_id, reason);
            },
            QuarantineAction::Terminate => {
                self.terminated.insert(threat.agent_id);
                self.quarantined.remove(&threat.agent_id);
                self.monitored.remove(&threat.agent_id);
            },
            QuarantineAction::Monitor => {
                self.monitored.insert(threat.agent_id);
            },
        }
        
        self.action_history.push(QuarantineEvent {
            agent_id: threat.agent_id,
            action: action.clone(),
            reason: threat.evidence.join("; "),
            timestamp: current_time,
        });
        
        action
    }
    
    fn determine_action(&self, threat: &Threat) -> QuarantineAction {
        use crate::detector::ThreatLevel;
        
        match threat.level {
            ThreatLevel::Low => QuarantineAction::Monitor,
            ThreatLevel::Medium => QuarantineAction::EnergyThrottle,
            ThreatLevel::High => QuarantineAction::ReproductionBlock,
            ThreatLevel::Critical => QuarantineAction::Terminate,
        }
    }
    
    fn calculate_duration(&self, action: &QuarantineAction) -> Option<u64> {
        match action {
            QuarantineAction::Isolate => Some(500),
            QuarantineAction::EnergyThrottle => Some(1000),
            QuarantineAction::ReproductionBlock => Some(2000),
            QuarantineAction::Terminate => None,
            QuarantineAction::Monitor => Some(5000),
        }
    }
    
    pub fn is_quarantined(&self, agent_id: &Uuid) -> bool {
        self.quarantined.contains_key(agent_id)
    }
    
    pub fn is_terminated(&self, agent_id: &Uuid) -> bool {
        self.terminated.contains(agent_id)
    }
    
    pub fn is_monitored(&self, agent_id: &Uuid) -> bool {
        self.monitored.contains(agent_id)
    }
    
    pub fn can_reproduce(&self, agent_id: &Uuid) -> bool {
        if let Some(reason) = self.quarantined.get(agent_id) {
            !matches!(reason.action_taken, QuarantineAction::ReproductionBlock)
        } else {
            true
        }
    }
    
    pub fn get_energy_multiplier(&self, agent_id: &Uuid) -> f64 {
        if let Some(reason) = self.quarantined.get(agent_id) {
            match reason.action_taken {
                QuarantineAction::EnergyThrottle => 0.5,
                _ => 1.0,
            }
        } else {
            1.0
        }
    }
    
    pub fn can_interact(&self, agent_id: &Uuid) -> bool {
        if let Some(reason) = self.quarantined.get(agent_id) {
            !matches!(reason.action_taken, QuarantineAction::Isolate)
        } else {
            true
        }
    }
    
    pub fn update_quarantine(&mut self, current_time: u64) {
        let expired: Vec<Uuid> = self.quarantined.iter()
            .filter_map(|(id, reason)| {
                if let Some(duration) = reason.duration {
                    if current_time - reason.quarantine_start > duration {
                        Some(*id)
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .collect();
        
        for id in expired {
            self.quarantined.remove(&id);
        }
    }
    
    pub fn release_agent(&mut self, agent_id: &Uuid) {
        self.quarantined.remove(agent_id);
        self.monitored.remove(agent_id);
    }
    
    pub fn get_quarantine_info(&self, agent_id: &Uuid) -> Option<&QuarantineReason> {
        self.quarantined.get(agent_id)
    }
    
    pub fn get_all_quarantined(&self) -> Vec<Uuid> {
        self.quarantined.keys().copied().collect()
    }
    
    pub fn get_all_terminated(&self) -> &HashSet<Uuid> {
        &self.terminated
    }
    
    pub fn get_action_history(&self) -> &[QuarantineEvent] {
        &self.action_history
    }
    
    pub fn get_statistics(&self) -> QuarantineStats {
        let mut stats = QuarantineStats {
            total_quarantined: self.quarantined.len(),
            total_terminated: self.terminated.len(),
            total_monitored: self.monitored.len(),
            actions_by_type: HashMap::new(),
        };
        
        for event in &self.action_history {
            *stats.actions_by_type.entry(format!("{:?}", event.action)).or_insert(0) += 1;
        }
        
        stats
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantineStats {
    pub total_quarantined: usize,
    pub total_terminated: usize,
    pub total_monitored: usize,
    pub actions_by_type: HashMap<String, u64>,
}

impl Default for QuarantineSystem {
    fn default() -> Self {
        Self::new()
    }
}
