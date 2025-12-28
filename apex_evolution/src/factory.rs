use apex_core::agent::{Agent, AgentState};
use apex_core::genome::{Genome, ArchitectureChromosome};
use apex_core::error::Result;
use apex_cognitive::{NeuralBrain, SymbolicBrain};

pub struct AgentFactory;

impl AgentFactory {
    pub fn create_agent(genome: Genome, position: (f32, f32)) -> Result<Agent> {
        use tracing::{info, error};
        info!("🏭 AgentFactory: Creating agent with {:?} architecture at ({:.1}, {:.1})", 
            match &genome.architecture {
                apex_core::genome::ArchitectureChromosome::Neural(_) => "Neural",
                apex_core::genome::ArchitectureChromosome::Symbolic(_) => "Symbolic",
                apex_core::genome::ArchitectureChromosome::Hybrid(_) => "Hybrid",
            }, position.0, position.1);
        
        let brain: Box<dyn apex_core::cognitive::CognitiveCore> = match &genome.architecture {
            ArchitectureChromosome::Neural(arch) => {
                match NeuralBrain::new(arch.clone()) {
                    Ok(brain) => {
                        info!("✅ Neural brain created with {} layers", arch.layers.len());
                        Box::new(brain)
                    },
                    Err(e) => {
                        error!("❌ Failed to create neural brain: {}", e);
                        return Err(e);
                    }
                }
            },
            ArchitectureChromosome::Symbolic(arch) => {
                Box::new(SymbolicBrain::new(arch.clone()))
            },
            ArchitectureChromosome::Hybrid(_) => {
                // Placeholder for hybrid
                return Err(apex_core::error::ApexError::GeneticError("Hybrid architecture not yet implemented".to_string()));
            },
        };

        Ok(Agent::new(genome, brain, position))
    }

    pub fn from_state(state: AgentState) -> Result<Agent> {
        let mut brain: Box<dyn apex_core::cognitive::CognitiveCore> = match state.brain_type.as_str() {
            "neural" => {
                if let ArchitectureChromosome::Neural(arch) = &state.genome.architecture {
                    Box::new(NeuralBrain::new(arch.clone())?)
                } else {
                    return Err(apex_core::error::ApexError::SerializationError("Mismatch between brain type and genome architecture".to_string()));
                }
            },
            "symbolic" => {
                if let ArchitectureChromosome::Symbolic(arch) = &state.genome.architecture {
                    Box::new(SymbolicBrain::new(arch.clone()))
                } else {
                    return Err(apex_core::error::ApexError::SerializationError("Mismatch between brain type and genome architecture".to_string()));
                }
            },
            _ => return Err(apex_core::error::ApexError::SerializationError(format!("Unknown brain type: {}", state.brain_type))),
        };

        brain.load_state(&state.brain_data)?;

        Ok(Agent {
            id: state.id,
            name: state.name,
            special_skill: state.special_skill,
            generation: state.generation,
            genome_id: state.genome_id,
            genome: state.genome.clone(),
            brain,
            memory: state.memory,
            energy: state.energy,
            health: state.health,
            age: state.age,
            is_alive: state.is_alive,
            position: state.position,
            max_age: state.max_age,
            can_reproduce: state.can_reproduce,
            reproduction_cooldown: state.reproduction_cooldown,
            offspring_count: state.offspring_count,
            body_size: state.body_size,
            attack_damage: state.attack_damage,
            defense: state.defense,
            is_carnivore: state.is_carnivore,
            kills: state.kills,
            remembered_food_locations: state.remembered_food_locations,
            remembered_danger_zones: state.remembered_danger_zones,
            chemical_signature: state.chemical_signature,
            pack_id: state.pack_id,
            social_bonds: state.social_bonds,
            dominance_rank: state.dominance_rank,
            learned_food_efficiency: state.learned_food_efficiency,
            threat_sensitivity: state.threat_sensitivity,
            exploration_drive: state.exploration_drive,
            fat_reserves: state.fat_reserves,
            is_infected: state.is_infected,
            infection_tick: state.infection_tick,
            immunity_strength: state.immunity_strength,
            skill_cooldown: state.skill_cooldown,
            is_invulnerable: state.is_invulnerable,
            invulnerability_timer: state.invulnerability_timer,
        })
    }
}
