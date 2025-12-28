use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type GenomeId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Genome {
    pub id: GenomeId,
    pub parents: Vec<GenomeId>,
    pub generation: u32,
    
    // Chromosomes
    pub architecture: ArchitectureChromosome,
    pub learning: LearningChromosome,
    pub instinct: InstinctChromosome,
    pub metabolism: MetabolismChromosome,
    pub morphology: MorphologyChromosome, // Phase 2: Body size, combat stats
    pub reproduction: ReproductionChromosome, // Phase 1: Breeding parameters
    pub social: SocialChromosome, // Phase 4: Pack behavior
    pub memory: MemoryChromosome, // Phase 5: Learning capacity
}

impl Genome {
    pub fn new_random() -> Self {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        // Choose architecture type
        let arch_roll: f32 = rng.gen();
        let architecture = if arch_roll < 0.7 {
            // 70% chance: Neural
            ArchitectureChromosome::Neural(Self::generate_random_neural_arch(&mut rng))
        } else {
            // 30% chance: Symbolic
            ArchitectureChromosome::Symbolic(Self::generate_random_symbolic_arch(&mut rng))
        };
        
        Self {
            id: Uuid::new_v4(),
            parents: vec![],
            generation: 0,
            architecture,
            learning: Self::generate_random_learning(&mut rng),
            instinct: InstinctChromosome::default(),
            metabolism: Self::generate_random_metabolism(&mut rng),
            morphology: Self::generate_random_morphology(&mut rng),
            reproduction: Self::generate_random_reproduction(&mut rng),
            social: Self::generate_random_social(&mut rng),
            memory: Self::generate_random_memory(&mut rng),
        }
    }
    
    fn generate_random_neural_arch<R: rand::Rng>(rng: &mut R) -> NeuralArchitecture {
        let num_layers = rng.gen_range(2..6);
        let mut layers = Vec::new();
        let mut _prev_size = 64; // Input size
        
        for i in 0..num_layers {
            let is_output = i == num_layers - 1;
            let size = if is_output {
                rng.gen_range(6..16) // Output layer
            } else {
                rng.gen_range(16..128) // Hidden layers
            };
            
            let layer_type = if is_output {
                LayerType::Dense
            } else {
                match rng.gen_range(0..4) {
                    0 => LayerType::Dense,
                    1 => LayerType::Dense, // Bias toward dense
                    2 => LayerType::LSTM,
                    _ => LayerType::Attention,
                }
            };
            
            let activation = if is_output {
                ActivationFunction::Tanh // Output in [-1, 1]
            } else {
                match rng.gen_range(0..5) {
                    0 => ActivationFunction::ReLU,
                    1 => ActivationFunction::ReLU,
                    2 => ActivationFunction::Tanh,
                    3 => ActivationFunction::GELU,
                    _ => ActivationFunction::Sigmoid,
                }
            };
            
            layers.push(LayerGene {
                layer_type,
                size,
                activation,
            });
            
            _prev_size = size;
        }
        
        NeuralArchitecture {
            layers,
            connections: vec![], // Sequential for now
        }
    }
    
    fn generate_random_symbolic_arch<R: rand::Rng>(rng: &mut R) -> SymbolicArchitecture {
        SymbolicArchitecture {
            max_rules: rng.gen_range(5..20),
            working_memory_capacity: rng.gen_range(10..50),
            inference_depth: rng.gen_range(3..10),
        }
    }
    
    fn generate_random_learning<R: rand::Rng>(rng: &mut R) -> LearningChromosome {
        LearningChromosome {
            plasticity: rng.gen_range(0.1..0.9),
            learning_rate: rng.gen_range(0.001..0.1),
            reward_function: RewardWeights {
                hunger_weight: rng.gen_range(0.5..2.0),
                curiosity_weight: rng.gen_range(0.0..1.0),
                social_weight: rng.gen_range(0.0..1.0),
                survival_weight: rng.gen_range(1.0..3.0),
            },
            optimizer: match rng.gen_range(0..3) {
                0 => OptimizerType::SGD,
                1 => OptimizerType::Adam,
                _ => OptimizerType::RMSprop,
            },
        }
    }
    
    fn generate_random_metabolism<R: rand::Rng>(rng: &mut R) -> MetabolismChromosome {
        MetabolismChromosome {
            sensor_range: rng.gen_range(50.0..150.0), // INCREASED sensor range
            movement_speed: rng.gen_range(2.0..5.0), // INCREASED movement speed
            digestion_efficiency: rng.gen_range(0.5..1.0),
            base_metabolic_rate: rng.gen_range(0.001..0.01), // DRASTICALLY REDUCED - was too high
            max_lifespan: rng.gen_range(5000..15000), // Variable lifespan
        }
    }
    
    fn generate_random_morphology<R: rand::Rng>(rng: &mut R) -> MorphologyChromosome {
        use tracing::info;
        let is_carnivore = rng.gen_bool(0.2); // 20% are carnivores
        let body_size = rng.gen_range(0.5..2.0);
        
        let morphology = MorphologyChromosome {
            body_size,
            attack_strength: if is_carnivore { rng.gen_range(1.0..5.0) } else { 0.0 },
            defense_strength: rng.gen_range(0.0..3.0),
            is_carnivore,
            camouflage: rng.gen_range(0.0..0.5),
        };
        
        if is_carnivore {
            info!("🦁 Generated CARNIVORE genome: size={:.2}, attack={:.2}", 
                morphology.body_size, morphology.attack_strength);
        }
        
        morphology
    }
    
    fn generate_random_reproduction<R: rand::Rng>(rng: &mut R) -> ReproductionChromosome {
        ReproductionChromosome {
            energy_threshold: rng.gen_range(250.0..400.0),
            offspring_energy_cost: rng.gen_range(100.0..200.0),
            mutation_rate: rng.gen_range(0.01..0.15),
            fertility_start_age: rng.gen_range(300..1000),
            fertility_end_age: rng.gen_range(6000..10000),
            gestation_time: rng.gen_range(50..200),
        }
    }
    
    /// Phase 1: Sexual reproduction with mutation
    pub fn breed(parent1: &Genome, parent2: &Genome) -> Self {
        use rand::Rng;
        use tracing::info;
        let mut rng = rand::thread_rng();
        
        let mutation_rate = (parent1.reproduction.mutation_rate + parent2.reproduction.mutation_rate) / 2.0;
        
        // Inherit from both parents with possible mutations
        let mut child = Self {
            id: Uuid::new_v4(),
            parents: vec![parent1.id, parent2.id],
            generation: parent1.generation.max(parent2.generation) + 1,
            architecture: Self::crossover_architecture(&parent1.architecture, &parent2.architecture, mutation_rate),
            learning: Self::crossover_learning(&parent1.learning, &parent2.learning, mutation_rate, &mut rng),
            instinct: parent1.instinct.clone(), // Simple copy for now
            metabolism: Self::crossover_metabolism(&parent1.metabolism, &parent2.metabolism, mutation_rate, &mut rng),
            morphology: Self::crossover_morphology(&parent1.morphology, &parent2.morphology, mutation_rate, &mut rng),
            reproduction: Self::crossover_reproduction(&parent1.reproduction, &parent2.reproduction, mutation_rate, &mut rng),
            social: Self::crossover_social(&parent1.social, &parent2.social, mutation_rate, &mut rng),
            memory: Self::crossover_memory(&parent1.memory, &parent2.memory, mutation_rate, &mut rng),
        };
        
        info!("👶 REPRODUCTION! Parents: gen {} + gen {} → Child: gen {}, mutation_rate={:.2}%",
            parent1.generation, parent2.generation, child.generation, mutation_rate * 100.0);
        
        child
    }
    
    fn crossover_architecture(p1: &ArchitectureChromosome, p2: &ArchitectureChromosome, mutation_rate: f32) -> ArchitectureChromosome {
        // Simple: inherit from one parent (50/50)
        if rand::random::<bool>() {
            p1.clone()
        } else {
            p2.clone()
        }
    }
    
    fn crossover_learning(p1: &LearningChromosome, p2: &LearningChromosome, mutation_rate: f32, rng: &mut impl rand::Rng) -> LearningChromosome {
        LearningChromosome {
            plasticity: Self::mutate_f32((p1.plasticity + p2.plasticity) / 2.0, mutation_rate, 0.0, 1.0, rng),
            learning_rate: Self::mutate_f32((p1.learning_rate + p2.learning_rate) / 2.0, mutation_rate, 0.001, 0.1, rng),
            reward_function: p1.reward_function.clone(),
            optimizer: if rng.gen_bool(0.5) { p1.optimizer.clone() } else { p2.optimizer.clone() },
        }
    }
    
    fn crossover_metabolism(p1: &MetabolismChromosome, p2: &MetabolismChromosome, mutation_rate: f32, rng: &mut impl rand::Rng) -> MetabolismChromosome {
        MetabolismChromosome {
            sensor_range: Self::mutate_f32((p1.sensor_range + p2.sensor_range) / 2.0, mutation_rate, 20.0, 200.0, rng),
            movement_speed: Self::mutate_f32((p1.movement_speed + p2.movement_speed) / 2.0, mutation_rate, 0.5, 10.0, rng),
            digestion_efficiency: Self::mutate_f32((p1.digestion_efficiency + p2.digestion_efficiency) / 2.0, mutation_rate, 0.3, 1.0, rng),
            base_metabolic_rate: Self::mutate_f32((p1.base_metabolic_rate + p2.base_metabolic_rate) / 2.0, mutation_rate, 0.0005, 0.02, rng),
            max_lifespan: Self::mutate_u64((p1.max_lifespan + p2.max_lifespan) / 2, mutation_rate, 3000, 20000, rng),
        }
    }
    
    fn crossover_morphology(p1: &MorphologyChromosome, p2: &MorphologyChromosome, mutation_rate: f32, rng: &mut impl rand::Rng) -> MorphologyChromosome {
        MorphologyChromosome {
            body_size: Self::mutate_f32((p1.body_size + p2.body_size) / 2.0, mutation_rate, 0.3, 3.0, rng),
            attack_strength: Self::mutate_f32((p1.attack_strength + p2.attack_strength) / 2.0, mutation_rate, 0.0, 10.0, rng),
            defense_strength: Self::mutate_f32((p1.defense_strength + p2.defense_strength) / 2.0, mutation_rate, 0.0, 10.0, rng),
            is_carnivore: if rng.gen_bool((mutation_rate * 0.1) as f64) { !p1.is_carnivore } else { p1.is_carnivore || p2.is_carnivore },
            camouflage: Self::mutate_f32((p1.camouflage + p2.camouflage) / 2.0, mutation_rate, 0.0, 1.0, rng),
        }
    }
    
    fn crossover_reproduction(p1: &ReproductionChromosome, p2: &ReproductionChromosome, mutation_rate: f32, rng: &mut impl rand::Rng) -> ReproductionChromosome {
        ReproductionChromosome {
            energy_threshold: Self::mutate_f32((p1.energy_threshold + p2.energy_threshold) / 2.0, mutation_rate, 150.0, 500.0, rng),
            offspring_energy_cost: Self::mutate_f32((p1.offspring_energy_cost + p2.offspring_energy_cost) / 2.0, mutation_rate, 50.0, 300.0, rng),
            mutation_rate: Self::mutate_f32((p1.mutation_rate + p2.mutation_rate) / 2.0, mutation_rate * 0.5, 0.001, 0.3, rng), // Mutation rate itself mutates!
            fertility_start_age: Self::mutate_u64((p1.fertility_start_age + p2.fertility_start_age) / 2, mutation_rate, 100, 2000, rng),
            fertility_end_age: Self::mutate_u64((p1.fertility_end_age + p2.fertility_end_age) / 2, mutation_rate, 5000, 15000, rng),
            gestation_time: Self::mutate_u64((p1.gestation_time + p2.gestation_time) / 2, mutation_rate, 20, 300, rng),
        }
    }
    
    fn mutate_f32(value: f32, mutation_rate: f32, min: f32, max: f32, rng: &mut impl rand::Rng) -> f32 {
        if rng.gen::<f32>() < mutation_rate {
            let delta = (max - min) * rng.gen_range(-0.2..0.2); // ±20% change
            (value + delta).clamp(min, max)
        } else {
            value.clamp(min, max)
        }
    }
    
    fn mutate_u64(value: u64, mutation_rate: f32, min: u64, max: u64, rng: &mut impl rand::Rng) -> u64 {
        if rng.gen::<f32>() < mutation_rate {
            let range = (max - min) as f32;
            let delta = (range * rng.gen_range(-0.2..0.2)) as i64; // ±20% change
            ((value as i64 + delta).max(min as i64).min(max as i64)) as u64
        } else {
            value.clamp(min, max)
        }
    }
    
    fn generate_random_social<R: rand::Rng>(rng: &mut R) -> SocialChromosome {
        SocialChromosome {
            pack_affinity: rng.gen_range(0.0..1.0),
            cooperation_tendency: rng.gen_range(0.0..0.8),
            aggression: rng.gen_range(0.2..1.0),
            communication_range: rng.gen_range(30.0..100.0),
            leadership_potential: rng.gen_range(0.0..1.0),
        }
    }
    
    fn generate_random_memory<R: rand::Rng>(rng: &mut R) -> MemoryChromosome {
        MemoryChromosome {
            spatial_memory_capacity: rng.gen_range(5..30),
            memory_retention: rng.gen_range(0.8..0.99),
            learning_speed: rng.gen_range(0.005..0.05),
            pattern_recognition: rng.gen_range(0.3..0.9),
            risk_assessment: rng.gen_range(0.2..0.8),
        }
    }
    
    fn crossover_social(p1: &SocialChromosome, p2: &SocialChromosome, mutation_rate: f32, rng: &mut impl rand::Rng) -> SocialChromosome {
        SocialChromosome {
            pack_affinity: Self::mutate_f32((p1.pack_affinity + p2.pack_affinity) / 2.0, mutation_rate, 0.0, 1.0, rng),
            cooperation_tendency: Self::mutate_f32((p1.cooperation_tendency + p2.cooperation_tendency) / 2.0, mutation_rate, 0.0, 1.0, rng),
            aggression: Self::mutate_f32((p1.aggression + p2.aggression) / 2.0, mutation_rate, 0.0, 1.0, rng),
            communication_range: Self::mutate_f32((p1.communication_range + p2.communication_range) / 2.0, mutation_rate, 20.0, 150.0, rng),
            leadership_potential: Self::mutate_f32((p1.leadership_potential + p2.leadership_potential) / 2.0, mutation_rate, 0.0, 1.0, rng),
        }
    }
    
    fn crossover_memory(p1: &MemoryChromosome, p2: &MemoryChromosome, mutation_rate: f32, rng: &mut impl rand::Rng) -> MemoryChromosome {
        MemoryChromosome {
            spatial_memory_capacity: Self::mutate_u64(
                ((p1.spatial_memory_capacity + p2.spatial_memory_capacity) / 2) as u64,
                mutation_rate, 3, 50, rng
            ) as usize,
            memory_retention: Self::mutate_f32((p1.memory_retention + p2.memory_retention) / 2.0, mutation_rate, 0.7, 0.99, rng),
            learning_speed: Self::mutate_f32((p1.learning_speed + p2.learning_speed) / 2.0, mutation_rate, 0.001, 0.1, rng),
            pattern_recognition: Self::mutate_f32((p1.pattern_recognition + p2.pattern_recognition) / 2.0, mutation_rate, 0.1, 1.0, rng),
            risk_assessment: Self::mutate_f32((p1.risk_assessment + p2.risk_assessment) / 2.0, mutation_rate, 0.0, 1.0, rng),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArchitectureChromosome {
    Neural(NeuralArchitecture),
    Symbolic(SymbolicArchitecture),
    Hybrid(HybridArchitecture),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NeuralArchitecture {
    pub layers: Vec<LayerGene>,
    pub connections: Vec<ConnectionGene>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerGene {
    pub layer_type: LayerType,
    pub size: usize,
    pub activation: ActivationFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LayerType {
    Dense,
    Convolutional,
    LSTM,
    Attention,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActivationFunction {
    ReLU,
    Tanh,
    Sigmoid,
    Linear,
    GELU,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionGene {
    pub from_layer: usize,
    pub to_layer: usize,
    pub connection_type: ConnectionType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConnectionType {
    Full,
    Sparse(f32), // sparsity ratio
    OneToOne,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolicArchitecture {
    pub max_rules: usize,
    pub working_memory_capacity: usize,
    pub inference_depth: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridArchitecture {
    pub neural_component: NeuralArchitecture,
    pub symbolic_component: SymbolicArchitecture,
    pub interface_bandwidth: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningChromosome {
    pub plasticity: f32,
    pub learning_rate: f32,
    pub reward_function: RewardWeights,
    pub optimizer: OptimizerType,
}

impl Default for LearningChromosome {
    fn default() -> Self {
        Self {
            plasticity: 0.5,
            learning_rate: 0.01,
            reward_function: RewardWeights::default(),
            optimizer: OptimizerType::Adam,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardWeights {
    pub hunger_weight: f32,
    pub curiosity_weight: f32,
    pub social_weight: f32,
    pub survival_weight: f32,
}

impl Default for RewardWeights {
    fn default() -> Self {
        Self {
            hunger_weight: 1.0,
            curiosity_weight: 0.1,
            social_weight: 0.0,
            survival_weight: 2.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OptimizerType {
    SGD,
    Adam,
    RMSprop,
    Genetic, // Meta-learning
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstinctChromosome {
    pub reflexes: Vec<ReflexGene>,
    pub prior_knowledge: Vec<u8>, // Serialized initial state
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReflexGene {
    pub trigger: String, // Simplified for now
    pub response: String,
    pub priority: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetabolismChromosome {
    pub sensor_range: f32,
    pub movement_speed: f32,
    pub digestion_efficiency: f32,
    pub base_metabolic_rate: f32,
    pub max_lifespan: u64, // Phase 1: Age limit
}

impl Default for MetabolismChromosome {
    fn default() -> Self {
        Self {
            sensor_range: 100.0,
            movement_speed: 3.0,
            digestion_efficiency: 0.9,
            base_metabolic_rate: 0.005, // VERY LOW for survival
            max_lifespan: 10000, // ~100 seconds at 100 ticks/sec
        }
    }
}

// Phase 2: Body morphology and combat traits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MorphologyChromosome {
    pub body_size: f32, // 0.5 to 2.0 (affects energy storage, movement cost, visibility)
    pub attack_strength: f32, // 0 to 10 (damage per attack)
    pub defense_strength: f32, // 0 to 10 (damage reduction)
    pub is_carnivore: bool, // Can eat other agents
    pub camouflage: f32, // 0 to 1 (reduces detection range)
}

impl Default for MorphologyChromosome {
    fn default() -> Self {
        Self {
            body_size: 1.0,
            attack_strength: 0.0,
            defense_strength: 0.0,
            is_carnivore: false,
            camouflage: 0.0,
        }
    }
}

// Phase 1: Reproduction parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReproductionChromosome {
    pub energy_threshold: f32, // Min energy to reproduce
    pub offspring_energy_cost: f32, // Energy consumed per offspring
    pub mutation_rate: f32, // 0.0 to 1.0 chance of trait changes
    pub fertility_start_age: u64, // Min age to reproduce
    pub fertility_end_age: u64, // Max age to reproduce
    pub gestation_time: u64, // Ticks between mating and birth
}

impl Default for ReproductionChromosome {
    fn default() -> Self {
        Self {
            energy_threshold: 300.0,
            offspring_energy_cost: 150.0,
            mutation_rate: 0.05,
            fertility_start_age: 500,
            fertility_end_age: 8000,
            gestation_time: 100,
        }
    }
}

// Phase 4: Social behavior traits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialChromosome {
    pub pack_affinity: f32, // 0 to 1 (tendency to form/join groups)
    pub cooperation_tendency: f32, // 0 to 1 (willingness to share resources)
    pub aggression: f32, // 0 to 1 (likelihood to attack)
    pub communication_range: f32, // Distance for pheromone detection
    pub leadership_potential: f32, // 0 to 1 (chance to become alpha)
}

impl Default for SocialChromosome {
    fn default() -> Self {
        Self {
            pack_affinity: 0.3,
            cooperation_tendency: 0.2,
            aggression: 0.5,
            communication_range: 50.0,
            leadership_potential: 0.5,
        }
    }
}

// Phase 5: Learning and memory capacity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryChromosome {
    pub spatial_memory_capacity: usize, // Max remembered locations
    pub memory_retention: f32, // 0 to 1 (how long memories last)
    pub learning_speed: f32, // 0 to 1 (how fast experience accumulates)
    pub pattern_recognition: f32, // 0 to 1 (ability to identify threats/opportunities)
    pub risk_assessment: f32, // 0 to 1 (caution vs boldness)
}

impl Default for MemoryChromosome {
    fn default() -> Self {
        Self {
            spatial_memory_capacity: 10,
            memory_retention: 0.95,
            learning_speed: 0.01,
            pattern_recognition: 0.5,
            risk_assessment: 0.5,
        }
    }
}
