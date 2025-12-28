use apex_core::agent::Agent;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutonomicResponse {
    pub response_type: ResponseType,
    pub intensity: f64,
    pub duration: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResponseType {
    FightOrFlight { flee: bool },
    EnergyConservation,
    ReproductiveDrive,
    RestAndRepair,
    Foraging,
    SocialBonding,
}

pub struct PeripheralNervousSystem {
    _reflex_threshold: f64,
    autonomic_state: AutonomicState,
    homeostasis_targets: HomeostasisTargets,
}

#[derive(Debug, Clone)]
struct AutonomicState {
    stress_level: f64,
    arousal: f64,
    fatigue: f64,
    satiation: f64,
}

#[derive(Debug, Clone)]
struct HomeostasisTargets {
    target_energy: f64,
    _target_health: f64,
    _comfort_zone_radius: f64,
}

impl PeripheralNervousSystem {
    pub fn new() -> Self {
        Self {
            _reflex_threshold: 0.3,
            autonomic_state: AutonomicState {
                stress_level: 0.0,
                arousal: 0.5,
                fatigue: 0.0,
                satiation: 0.5,
            },
            homeostasis_targets: HomeostasisTargets {
                target_energy: 100.0,
                _target_health: 80.0,
                _comfort_zone_radius: 100.0,
            },
        }
    }
    
    pub fn process_reflexes(&mut self, agent: &Agent) -> Option<AutonomicResponse> {
        // Critical energy reflex
        if agent.energy < 10.0 {
            return Some(AutonomicResponse {
                response_type: ResponseType::EnergyConservation,
                intensity: 1.0,
                duration: 100,
            });
        }
        
        // Health critical reflex
        if agent.health < 20.0 {
            return Some(AutonomicResponse {
                response_type: ResponseType::RestAndRepair,
                intensity: 0.9,
                duration: 200,
            });
        }
        
        // Reproductive drive (high energy + good health)
        if agent.energy > 150.0 && agent.health > 70.0 && agent.age > 100 {
            return Some(AutonomicResponse {
                response_type: ResponseType::ReproductiveDrive,
                intensity: 0.7,
                duration: 50,
            });
        }
        
        None
    }
    
    pub fn update_autonomic_state(&mut self, agent: &Agent, _nearby_agents: usize, nearby_threats: usize) {
        // Update stress based on threats
        self.autonomic_state.stress_level = if nearby_threats > 0 {
            (nearby_threats as f64 * 0.3).min(1.0)
        } else {
            (self.autonomic_state.stress_level * 0.95).max(0.0)
        };
        
        // Update arousal based on energy and health
        self.autonomic_state.arousal = (agent.energy as f64 / 200.0).min(1.0) * 
                                       (agent.health as f64 / 100.0);
        
        // Update fatigue based on age
        self.autonomic_state.fatigue = (agent.age as f64 / 10000.0).min(1.0);
        
        // Update satiation based on energy
        self.autonomic_state.satiation = (agent.energy as f64 / self.homeostasis_targets.target_energy).min(1.0);
    }
    
    pub fn determine_autonomic_response(&self, agent: &Agent) -> AutonomicResponse {
        // High stress -> fight or flight
        if self.autonomic_state.stress_level > 0.7 {
            return AutonomicResponse {
                response_type: ResponseType::FightOrFlight { 
                    flee: agent.health < 50.0 
                },
                intensity: self.autonomic_state.stress_level,
                duration: 100,
            };
        }
        
        // Low satiation -> foraging
        if self.autonomic_state.satiation < 0.3 {
            return AutonomicResponse {
                response_type: ResponseType::Foraging,
                intensity: 1.0 - self.autonomic_state.satiation,
                duration: 200,
            };
        }
        
        // High fatigue -> rest
        if self.autonomic_state.fatigue > 0.8 {
            return AutonomicResponse {
                response_type: ResponseType::RestAndRepair,
                intensity: self.autonomic_state.fatigue,
                duration: 300,
            };
        }
        
        // Default: social bonding if well-fed and healthy
        if self.autonomic_state.satiation > 0.7 && agent.health > 60.0 {
            return AutonomicResponse {
                response_type: ResponseType::SocialBonding,
                intensity: 0.5,
                duration: 150,
            };
        }
        
        // Baseline: energy conservation
        AutonomicResponse {
            response_type: ResponseType::EnergyConservation,
            intensity: 0.3,
            duration: 100,
        }
    }
    
    pub fn modulate_decision(&self, base_decision: &mut apex_core::cognitive::Decision, response: &AutonomicResponse) {
        match response.response_type {
            ResponseType::FightOrFlight { flee } => {
                if flee {
                    // Amplify movement away from danger
                    let scale = (1.5 * response.intensity) as f32;
                    base_decision.movement.0 *= scale;
                    base_decision.movement.1 *= scale;
                }
            },
            ResponseType::EnergyConservation => {
                // Reduce movement
                let scale = (1.0 - response.intensity * 0.5) as f32;
                base_decision.movement.0 *= scale;
                base_decision.movement.1 *= scale;
            },
            ResponseType::Foraging => {
                // Enhance movement toward resources
                // (would need resource gradient info)
            },
            ResponseType::RestAndRepair => {
                // Minimize movement
                base_decision.movement.0 *= 0.1;
                base_decision.movement.1 *= 0.1;
            },
            _ => {},
        }
    }
    
    pub fn get_stress_level(&self) -> f64 {
        self.autonomic_state.stress_level
    }
    
    pub fn get_arousal(&self) -> f64 {
        self.autonomic_state.arousal
    }
    
    pub fn get_fatigue(&self) -> f64 {
        self.autonomic_state.fatigue
    }
}

impl Default for PeripheralNervousSystem {
    fn default() -> Self {
        Self::new()
    }
}
