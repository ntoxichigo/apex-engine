use apex_core::agent::Agent;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invariant {
    pub name: String,
    pub description: String,
    pub check_fn: InvariantType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InvariantType {
    EnergyNonNegative,
    HealthBounded,
    PositionFinite,
    GenomeWellFormed,
    AgeMonotonic,
    PopulationBounded { max: usize },
}

pub struct InvariantChecker {
    invariants: Vec<Invariant>,
    violation_history: HashMap<String, u64>,
}

impl InvariantChecker {
    pub fn new() -> Self {
        let invariants = vec![
            Invariant {
                name: "Energy Non-Negative".to_string(),
                description: "All agents must have energy >= 0".to_string(),
                check_fn: InvariantType::EnergyNonNegative,
            },
            Invariant {
                name: "Health Bounded".to_string(),
                description: "Agent health must be in [0, 100]".to_string(),
                check_fn: InvariantType::HealthBounded,
            },
            Invariant {
                name: "Position Finite".to_string(),
                description: "Agent positions must be finite numbers".to_string(),
                check_fn: InvariantType::PositionFinite,
            },
            Invariant {
                name: "Genome Well-Formed".to_string(),
                description: "Genomes must have valid layer structure".to_string(),
                check_fn: InvariantType::GenomeWellFormed,
            },
            Invariant {
                name: "Age Monotonic".to_string(),
                description: "Agent age must never decrease".to_string(),
                check_fn: InvariantType::AgeMonotonic,
            },
        ];
        
        Self {
            invariants,
            violation_history: HashMap::new(),
        }
    }
    
    pub fn check_all(&mut self, agents: &[Agent], previous_ages: Option<&HashMap<uuid::Uuid, u64>>) -> Vec<InvariantViolation> {
        let mut violations = Vec::new();
        
        for invariant in &self.invariants {
            let result = match &invariant.check_fn {
                InvariantType::EnergyNonNegative => self.check_energy_non_negative(agents),
                InvariantType::HealthBounded => self.check_health_bounded(agents),
                InvariantType::PositionFinite => self.check_position_finite(agents),
                InvariantType::GenomeWellFormed => self.check_genome_well_formed(agents),
                InvariantType::AgeMonotonic => self.check_age_monotonic(agents, previous_ages),
                InvariantType::PopulationBounded { max } => self.check_population_bounded(agents, *max),
            };
            
            if let Some(violation) = result {
                *self.violation_history.entry(invariant.name.clone()).or_insert(0) += 1;
                violations.push(violation);
            }
        }
        
        violations
    }
    
    fn check_energy_non_negative(&self, agents: &[Agent]) -> Option<InvariantViolation> {
        let violators: Vec<uuid::Uuid> = agents.iter()
            .filter(|a| a.energy < 0.0)
            .map(|a| a.id)
            .collect();
        
        if violators.is_empty() {
            None
        } else {
            Some(InvariantViolation {
                invariant_name: "Energy Non-Negative".to_string(),
                severity: Severity::Critical,
                agent_ids: violators.clone(),
                details: format!("{} agents with negative energy", violators.len()),
            })
        }
    }
    
    fn check_health_bounded(&self, agents: &[Agent]) -> Option<InvariantViolation> {
        let violators: Vec<uuid::Uuid> = agents.iter()
            .filter(|a| a.health < 0.0 || a.health > 100.0)
            .map(|a| a.id)
            .collect();
        
        if violators.is_empty() {
            None
        } else {
            Some(InvariantViolation {
                invariant_name: "Health Bounded".to_string(),
                severity: Severity::High,
                agent_ids: violators.clone(),
                details: format!("{} agents with health out of [0, 100]", violators.len()),
            })
        }
    }
    
    fn check_position_finite(&self, agents: &[Agent]) -> Option<InvariantViolation> {
        let violators: Vec<uuid::Uuid> = agents.iter()
            .filter(|a| !a.position.0.is_finite() || !a.position.1.is_finite())
            .map(|a| a.id)
            .collect();
        
        if violators.is_empty() {
            None
        } else {
            Some(InvariantViolation {
                invariant_name: "Position Finite".to_string(),
                severity: Severity::Critical,
                agent_ids: violators.clone(),
                details: format!("{} agents with infinite/NaN positions", violators.len()),
            })
        }
    }
    
    fn check_genome_well_formed(&self, agents: &[Agent]) -> Option<InvariantViolation> {
        let violators: Vec<uuid::Uuid> = agents.iter()
            .filter(|a| {
                if let apex_core::genome::ArchitectureChromosome::Neural(arch) = &a.genome.architecture {
                    arch.layers.is_empty() || 
                    arch.layers.len() > 10 ||
                    arch.layers.iter().any(|l| l.size < 8 || l.size > 256)
                } else {
                    false
                }
            })
            .map(|a| a.id)
            .collect();
        
        if violators.is_empty() {
            None
        } else {
            Some(InvariantViolation {
                invariant_name: "Genome Well-Formed".to_string(),
                severity: Severity::Medium,
                agent_ids: violators.clone(),
                details: format!("{} agents with malformed genomes", violators.len()),
            })
        }
    }
    
    fn check_age_monotonic(&self, agents: &[Agent], previous_ages: Option<&HashMap<uuid::Uuid, u64>>) -> Option<InvariantViolation> {
        if let Some(prev) = previous_ages {
            let violators: Vec<uuid::Uuid> = agents.iter()
                .filter(|a| {
                    if let Some(&prev_age) = prev.get(&a.id) {
                        a.age < prev_age
                    } else {
                        false
                    }
                })
                .map(|a| a.id)
                .collect();
            
            if violators.is_empty() {
                None
            } else {
                Some(InvariantViolation {
                    invariant_name: "Age Monotonic".to_string(),
                    severity: Severity::Critical,
                    agent_ids: violators.clone(),
                    details: format!("{} agents with decreasing age", violators.len()),
                })
            }
        } else {
            None
        }
    }
    
    fn check_population_bounded(&self, agents: &[Agent], max: usize) -> Option<InvariantViolation> {
        if agents.len() > max {
            Some(InvariantViolation {
                invariant_name: "Population Bounded".to_string(),
                severity: Severity::Medium,
                agent_ids: vec![],
                details: format!("Population {} exceeds maximum {}", agents.len(), max),
            })
        } else {
            None
        }
    }
    
    pub fn add_invariant(&mut self, invariant: Invariant) {
        self.invariants.push(invariant);
    }
    
    pub fn get_violation_count(&self, invariant_name: &str) -> u64 {
        self.violation_history.get(invariant_name).copied().unwrap_or(0)
    }
    
    pub fn get_all_violations(&self) -> &HashMap<String, u64> {
        &self.violation_history
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvariantViolation {
    pub invariant_name: String,
    pub severity: Severity,
    pub agent_ids: Vec<uuid::Uuid>,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Default for InvariantChecker {
    fn default() -> Self {
        Self::new()
    }
}
