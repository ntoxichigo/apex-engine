use apex_core::agent::Agent;
use apex_core::genome::Genome;
use apex_core::error::Result;
use rand::Rng;

pub struct ReproductionEngine;

impl ReproductionEngine {
    pub fn crossover(parent1: &Agent, parent2: &Agent) -> Result<Genome> {
        // Use the new Genome::breed method which handles all chromosomes
        Ok(Genome::breed(&parent1.genome, &parent2.genome))
    }

    pub fn mutate(genome: &mut Genome) {
        let mut rng = rand::thread_rng();
        
        // Mutate metabolism chromosome
        if rng.gen_bool(0.3) {
            genome.metabolism.sensor_range = (genome.metabolism.sensor_range * rng.gen_range(0.9..1.1)).clamp(10.0, 150.0);
        }
        if rng.gen_bool(0.3) {
            genome.metabolism.movement_speed = (genome.metabolism.movement_speed * rng.gen_range(0.9..1.1)).clamp(0.5, 3.0);
        }
        if rng.gen_bool(0.3) {
            genome.metabolism.digestion_efficiency = (genome.metabolism.digestion_efficiency * rng.gen_range(0.95..1.05)).clamp(0.3, 1.0);
        }
        if rng.gen_bool(0.3) {
            genome.metabolism.base_metabolic_rate = (genome.metabolism.base_metabolic_rate * rng.gen_range(0.9..1.1)).clamp(0.01, 0.3);
        }
        
        // Mutate morphology chromosome
        if rng.gen_bool(0.3) {
            genome.morphology.body_size = (genome.morphology.body_size * rng.gen_range(0.9..1.1)).clamp(0.5, 2.0);
        }
        if rng.gen_bool(0.3) {
            genome.morphology.attack_strength = (genome.morphology.attack_strength * rng.gen_range(0.9..1.1)).clamp(0.0, 30.0);
        }
        if rng.gen_bool(0.3) {
            genome.morphology.defense_strength = (genome.morphology.defense_strength * rng.gen_range(0.9..1.1)).clamp(0.0, 20.0);
        }
        
        // Mutate reproduction chromosome  
        if rng.gen_bool(0.2) {
            genome.reproduction.mutation_rate = (genome.reproduction.mutation_rate * rng.gen_range(0.95..1.05)).clamp(0.01, 0.3);
        }
        if rng.gen_bool(0.2) {
            genome.reproduction.fertility_end_age = (genome.reproduction.fertility_end_age as f32 * rng.gen_range(0.95..1.05)) as u64;
            genome.reproduction.fertility_end_age = genome.reproduction.fertility_end_age.clamp(5000, 15000);
        }
        
        // Mutate social chromosome
        if rng.gen_bool(0.2) {
            genome.social.pack_affinity = (genome.social.pack_affinity * rng.gen_range(0.9..1.1)).clamp(0.0, 1.0);
        }
        if rng.gen_bool(0.2) {
            genome.social.cooperation_tendency = (genome.social.cooperation_tendency * rng.gen_range(0.9..1.1)).clamp(0.0, 1.0);
        }
        
        // Mutate memory chromosome
        if rng.gen_bool(0.2) {
            genome.memory.learning_speed = (genome.memory.learning_speed * rng.gen_range(0.9..1.1)).clamp(0.005, 0.05);
        }
        if rng.gen_bool(0.2) {
            let delta = rng.gen_range(-2..3);
            genome.memory.spatial_memory_capacity = (genome.memory.spatial_memory_capacity as i32 + delta).clamp(5, 30) as usize;
        }
    }
}
