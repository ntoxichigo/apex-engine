use uuid::Uuid;
use serde::{Deserialize, Serialize};
use crate::genome::{Genome, GenomeId};
use crate::cognitive::{CognitiveCore, SensorData, WorkingMemory, Decision, Experience};
use crate::error::Result;

pub type AgentId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SpecialSkill {
    None,
    Thunderbolt, // High damage strike
    Aegis,       // Temporary invulnerability
    Swiftness,   // Burst of speed
    Vampirism,   // Heal on attack
    Regeneration, // Passive health gain
    Teleport,    // Short range blink
    Berserk,     // High damage, low defense
    Midas,       // Extra energy from food
}

/// The autonomous entity in the simulation.
pub struct Agent {
    pub id: AgentId,
    pub name: String,
    pub special_skill: SpecialSkill,
    pub generation: u32,
    pub genome_id: GenomeId,
    
    // The genetic blueprint
    pub genome: Genome,
    
    // Cognitive components
    // We use Box<dyn> to allow for different brain implementations at runtime
    pub brain: Box<dyn CognitiveCore>,
    pub memory: WorkingMemory,
    
    // Metabolic state
    pub energy: f32,
    pub health: f32,
    pub age: u64,
    pub is_alive: bool,
    
    // Physical location (simplified for core)
    pub position: (f32, f32),
    
    // Phase 1: Reproduction & Lifespan
    pub max_age: u64,
    pub can_reproduce: bool,
    pub reproduction_cooldown: u64,
    pub offspring_count: u32,
    
    // Phase 2: Combat & Body Size
    pub body_size: f32,
    pub attack_damage: f32,
    pub defense: f32,
    pub is_carnivore: bool,
    pub kills: u32,
    
    // Phase 3: Memory & Behavior
    pub remembered_food_locations: Vec<(f32, f32, u64)>, // (x, y, tick_last_seen)
    pub remembered_danger_zones: Vec<(f32, f32, u64)>,
    pub chemical_signature: u64, // For kin recognition
    
    // Phase 4: Social Intelligence
    pub pack_id: Option<uuid::Uuid>, // Group membership
    pub social_bonds: Vec<(uuid::Uuid, f32)>, // (agent_id, bond_strength)
    pub dominance_rank: f32, // 0.0 to 1.0 (alpha = 1.0)
    
    // Phase 5: Adaptive Memory
    pub learned_food_efficiency: f32, // Experience multiplier (starts at 1.0, improves with age)
    pub threat_sensitivity: f32, // How cautious the agent is
    pub exploration_drive: f32, // Curiosity vs exploitation
    
    // Phase 7: Population Dynamics
    pub fat_reserves: f32, // Energy buffer (max = body_size * 100)
    pub is_infected: bool, // Disease status
    pub infection_tick: u64, // When infected
    pub immunity_strength: f32, // Resistance to disease
    pub skill_cooldown: u32,
    pub is_invulnerable: bool,
    pub invulnerability_timer: u32,
}

/// Serializable state of an agent.
#[derive(Serialize, Deserialize)]
pub struct AgentState {
    pub id: AgentId,
    pub name: String,
    pub special_skill: SpecialSkill,
    pub generation: u32,
    pub genome_id: GenomeId,
    pub genome: Genome,
    pub brain_type: String,
    pub brain_data: Vec<u8>,
    pub memory: WorkingMemory,
    pub energy: f32,
    pub health: f32,
    pub age: u64,
    pub is_alive: bool,
    pub position: (f32, f32),
    pub max_age: u64,
    pub can_reproduce: bool,
    pub reproduction_cooldown: u64,
    pub offspring_count: u32,
    pub body_size: f32,
    pub attack_damage: f32,
    pub defense: f32,
    pub is_carnivore: bool,
    pub kills: u32,
    pub remembered_food_locations: Vec<(f32, f32, u64)>,
    pub remembered_danger_zones: Vec<(f32, f32, u64)>,
    pub chemical_signature: u64,
    pub pack_id: Option<uuid::Uuid>,
    pub social_bonds: Vec<(uuid::Uuid, f32)>,
    pub dominance_rank: f32,
    pub learned_food_efficiency: f32,
    pub threat_sensitivity: f32,
    pub exploration_drive: f32,
    pub fat_reserves: f32,
    pub is_infected: bool,
    pub infection_tick: u64,
    pub immunity_strength: f32,
    pub skill_cooldown: u32,
    pub is_invulnerable: bool,
    pub invulnerability_timer: u32,
}

impl Agent {
    pub fn new(genome: Genome, brain: Box<dyn CognitiveCore>, position: (f32, f32)) -> Self {
        use tracing::info;
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        let agent = Self {
            id: Uuid::new_v4(),
            name: Self::generate_random_name(),
            special_skill: SpecialSkill::None,
            generation: genome.generation,
            genome_id: genome.id,
            max_age: genome.metabolism.max_lifespan,
            body_size: genome.morphology.body_size,
            attack_damage: genome.morphology.attack_strength,
            defense: genome.morphology.defense_strength,
            is_carnivore: genome.morphology.is_carnivore,
            genome,
            brain,
            memory: WorkingMemory::default(),
            energy: 500.0, // Initial energy - MASSIVELY INCREASED for survival
            health: 100.0, // Initial health
            age: 0,
            is_alive: true,
            position,
            can_reproduce: false,
            reproduction_cooldown: 0,
            offspring_count: 0,
            kills: 0,
            remembered_food_locations: Vec::new(),
            remembered_danger_zones: Vec::new(),
            chemical_signature: rand::random::<u64>(),
            pack_id: None,
            social_bonds: Vec::new(),
            dominance_rank: rng.gen_range(0.35..0.65), // Start near middle
            learned_food_efficiency: 1.0,
            threat_sensitivity: rng.gen_range(0.3..0.7),
            exploration_drive: rng.gen_range(0.3..0.9),
            fat_reserves: 0.0,
            is_infected: false,
            infection_tick: 0,
            immunity_strength: rng.gen_range(0.5..1.0),
            skill_cooldown: 0,
            is_invulnerable: false,
            invulnerability_timer: 0,
        };
        if rand::random::<f32>() < 0.05 { // Only print 5% to avoid spam
            println!("✨ Agent {} ({}) created at ({:.1}, {:.1}) with E={:.1}", 
                agent.name, agent.id, position.0, position.1, agent.energy);
        }
        info!("✨ New agent {} ({}) created at ({:.1}, {:.1}) with E={:.1}, H={:.1}", 
            agent.name, agent.id, position.0, position.1, agent.energy, agent.health);
        agent
    }

    fn generate_random_name() -> String {
        let prefixes = ["Aero", "Bio", "Cyber", "Dyna", "Echo", "Flux", "Geo", "Hydro", "Ion", "Jolt", "Kilo", "Luna", "Mega", "Nano", "Omni", "Proto", "Quantum", "Rune", "Solar", "Terra", "Ultra", "Vortex", "Warp", "Xeno", "Yotta", "Zetta"];
        let suffixes = ["tron", "core", "pulse", "node", "link", "grid", "byte", "flux", "wave", "spark", "shard", "wing", "claw", "fang", "eye", "mind", "soul", "heart", "blade", "shield", "storm", "fire", "ice", "void", "star", "nova"];
        
        let mut rng = rand::thread_rng();
        use rand::seq::SliceRandom;
        let p = prefixes.choose(&mut rng).unwrap_or(&"Apex");
        let s = suffixes.choose(&mut rng).unwrap_or(&"Agent");
        format!("{}-{}", p, s)
    }

    pub fn to_state(&self) -> Result<AgentState> {
        Ok(AgentState {
            id: self.id,
            name: self.name.clone(),
            special_skill: self.special_skill.clone(),
            generation: self.generation,
            genome_id: self.genome_id,
            genome: self.genome.clone(),
            brain_type: self.brain.brain_type(),
            brain_data: self.brain.serialize_state()?,
            memory: self.memory.clone(),
            energy: self.energy,
            health: self.health,
            age: self.age,
            is_alive: self.is_alive,
            position: self.position,
            max_age: self.max_age,
            can_reproduce: self.can_reproduce,
            reproduction_cooldown: self.reproduction_cooldown,
            offspring_count: self.offspring_count,
            body_size: self.body_size,
            attack_damage: self.attack_damage,
            defense: self.defense,
            is_carnivore: self.is_carnivore,
            kills: self.kills,
            remembered_food_locations: self.remembered_food_locations.clone(),
            remembered_danger_zones: self.remembered_danger_zones.clone(),
            chemical_signature: self.chemical_signature,
            pack_id: self.pack_id,
            social_bonds: self.social_bonds.clone(),
            dominance_rank: self.dominance_rank,
            learned_food_efficiency: self.learned_food_efficiency,
            threat_sensitivity: self.threat_sensitivity,
            exploration_drive: self.exploration_drive,
            fat_reserves: self.fat_reserves,
            is_infected: self.is_infected,
            infection_tick: self.infection_tick,
            immunity_strength: self.immunity_strength,
            skill_cooldown: self.skill_cooldown,
            is_invulnerable: self.is_invulnerable,
            invulnerability_timer: self.invulnerability_timer,
        })
    }

    /// The main update loop for the agent.
    pub fn tick(&mut self, sensors: &SensorData) -> Result<Decision> {
        if !self.is_alive {
            return Ok(Decision {
                movement: (0.0, 0.0),
                action: crate::cognitive::ActionType::Idle,
                communication: None,
                focus_point: (0.0, 0.0),
            });
        }

        // 1. Update metabolic state based on time/existence
        self.metabolize();

        // 2. Think
        let decision = self.brain.think(sensors, &mut self.memory)?;

        // 3. Age
        self.age += 1;

        Ok(decision)
    }

    /// Process the result of an action (Reinforcement Learning step).
    pub fn feedback(&mut self, experience: &Experience) {
        if self.is_alive {
            self.brain.learn(experience);
        }
    }

    fn metabolize(&mut self) {
        use tracing::{debug, warn, info};
        // Base metabolic cost
        let cost = self.genome.metabolism.base_metabolic_rate;
        // Brain complexity cost
        let brain_cost = self.brain.complexity() * 0.01;
        // Body size cost (larger bodies need more energy)
        let size_cost = self.body_size * 0.002;
        
        let energy_before = self.energy;
        self.energy -= cost + brain_cost as f32 + size_cost;

        if self.age % 100 == 0 && self.age > 0 {
            debug!("💚 Agent {} metabolize: Energy {:.1} -> {:.1} (cost: {:.3})", 
                self.id, energy_before, self.energy, cost + brain_cost as f32 + size_cost);
        }

        if self.energy <= 0.0 {
            warn!("⚠️  Agent {} STARVING! Energy depleted, damaging health. Health: {:.1}", 
                self.id, self.health);
            self.health += self.energy; // Negative energy damages health
            self.energy = 0.0;
        }
        
        // Phase 1: Age-based death
        if self.age >= self.max_age {
            info!("👴 Agent {} DIED OF OLD AGE at age {} (max: {})", self.id, self.age, self.max_age);
            println!("👴 Agent died of OLD AGE - Age: {}, Max Age: {}", self.age, self.max_age);
            self.die();
            return;
        }

        if self.health <= 0.0 {
            println!("💀 Agent died - Age: {}, Energy: {:.1}, Health: {:.1}", 
                self.age, self.energy, self.health);
            warn!("💀 Agent {} DYING! Health depleted (Energy was {:.1}, Age: {})", 
                self.id, self.energy, self.age);
            self.die();
        }
        
        // Phase 1: Update reproduction availability
        if self.age >= self.genome.reproduction.fertility_start_age 
            && self.age <= self.genome.reproduction.fertility_end_age 
            && self.energy >= self.genome.reproduction.energy_threshold 
            && self.reproduction_cooldown == 0 {
            self.can_reproduce = true;
        } else {
            self.can_reproduce = false;
        }
        
        if self.reproduction_cooldown > 0 {
            self.reproduction_cooldown -= 1;
        }

        if self.skill_cooldown > 0 {
            self.skill_cooldown -= 1;
        }

        if self.invulnerability_timer > 0 {
            self.invulnerability_timer -= 1;
            if self.invulnerability_timer == 0 {
                self.is_invulnerable = false;
            }
        }
    }

    pub fn die(&mut self) {
        self.is_alive = false;
        // Cleanup or final signal logic could go here
    }
}

// Custom Debug implementation because Box<dyn CognitiveCore> is tricky if not handled well,
// but we added Debug to the trait bound, so it should be fine.
impl std::fmt::Debug for Agent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Agent")
            .field("id", &self.id)
            .field("generation", &self.generation)
            .field("energy", &self.energy)
            .field("health", &self.health)
            .field("age", &self.age)
            .field("brain_type", &"Box<dyn CognitiveCore>")
            .finish()
    }
}
