use crate::config::SimulationConfig;
use crate::environment::{Environment, EnvironmentState};
use apex_core::genome::Genome;
use apex_evolution::factory::AgentFactory;
use std::time::Duration;
use tokio::time::interval;
use tracing::{info, warn};
use serde::{Serialize, Deserialize};
use std::fs::File;
use std::io::{Read, Write};

#[derive(Serialize, Deserialize)]
pub struct SimulationState {
    pub config: SimulationConfig,
    pub environment: EnvironmentState,
    pub tick_count: u64,
}

pub struct Simulation {
    pub config: SimulationConfig,
    pub environment: Environment,
    pub tick_count: u64,
}

impl Simulation {
    pub fn new(config: SimulationConfig) -> Self {
        let environment = Environment::new(config.world_width, config.world_height);
        Self {
            config,
            environment,
            tick_count: 0,
        }
    }

    pub fn save_to_file(&self, path: &str) -> Result<(), anyhow::Error> {
        let state = SimulationState {
            config: self.config.clone(),
            environment: self.environment.to_state()
                .map_err(|e| anyhow::anyhow!("Failed to serialize environment: {}", e))?,
            tick_count: self.tick_count,
        };

        let encoded: Vec<u8> = bincode::serialize(&state)?;
        let mut file = File::create(path)?;
        file.write_all(&encoded)?;
        info!("Simulation saved to {}", path);
        Ok(())
    }

    pub fn load_from_file(path: &str) -> Result<Self, anyhow::Error> {
        let mut file = File::open(path)?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        
        let state: SimulationState = bincode::deserialize(&buffer)?;
        
        let environment = Environment::from_state(state.environment)
            .map_err(|e| anyhow::anyhow!("Failed to deserialize environment: {}", e))?;
            
        Ok(Self {
            config: state.config,
            environment,
            tick_count: state.tick_count,
        })
    }

    pub fn initialize(&mut self) -> Result<(), anyhow::Error> {
        info!("🚀 INITIALIZATION START: World {}x{}, Target population: {}", 
            self.config.world_width, self.config.world_height, self.config.initial_population);
        
        for i in 0..self.config.initial_population {
            let genome = Genome::new_random();
            let x = rand::random::<f32>() * self.config.world_width;
            let y = rand::random::<f32>() * self.config.world_height;
            
            info!("🧬 Creating agent {}/{} at position ({:.1}, {:.1})", 
                i + 1, self.config.initial_population, x, y);
            
            let agent = AgentFactory::create_agent(genome, (x, y))
                .map_err(|e| {
                    warn!("❌ Failed to create agent {}: {}", i, e);
                    anyhow::anyhow!("Failed to create agent: {}", e)
                })?;
            
            info!("✅ Agent created successfully: ID={}, Energy={}, Health={}", 
                agent.id, agent.energy, agent.health);
                
            self.environment.add_agent(agent);
        }
        
        info!("🌳 Current agent count after creation: {}", self.environment.agents.len());
        println!("✅ Created {} agents!", self.environment.agents.len());
        
        // Spawn initial resources - MASSIVELY INCREASED
        info!("🌱 Spawning 500 initial resources...");
        println!("🌱 Spawning 500 initial resources for agent survival...");
        for i in 0..500 {
            self.environment.spawn_resource();
            if i % 100 == 0 {
                info!("🌱 Spawned {}/500 resources", i);
                println!("🌱 Spawned {}/500 resources", i);
            }
        }
        println!("✅ Initialization complete! Agents: {}, Resources: {}", 
            self.environment.agents.len(), self.environment.resources.len());
        info!("✅ Initialization complete! Agents: {}, Resources: {}", 
            self.environment.agents.len(), self.environment.resources.len());

        Ok(())
    }

    pub async fn run(&mut self) -> Result<(), anyhow::Error> {
        let mut ticker = interval(Duration::from_millis(self.config.tick_rate_ms));

        loop {
            ticker.tick().await;
            self.step()?;
        }
    }

    pub fn step(&mut self) -> Result<(), anyhow::Error> {
        self.tick_count += 1;

        // Hunger Games Logic: Shrink arena and damage agents outside
        if self.config.hunger_games_mode {
            self.config.arena_radius -= self.config.arena_shrink_rate;
            if self.config.arena_radius < 50.0 {
                self.config.arena_radius = 50.0;
            }

            let center_x = self.config.world_width / 2.0;
            let center_y = self.config.world_height / 2.0;
            let radius_sq = self.config.arena_radius * self.config.arena_radius;

            for agent in self.environment.agents.values_mut() {
                let dx = agent.position.0 - center_x;
                let dy = agent.position.1 - center_y;
                let dist_sq = dx * dx + dy * dy;

                if dist_sq > radius_sq {
                    agent.health -= 2.0; // Take 2 damage per tick outside
                    if agent.health <= 0.0 {
                        agent.is_alive = false;
                    }
                }
            }
        }
        
        if self.tick_count % 10 == 0 {
            info!("⏱️  TICK {}: Population={}, Resources={}", 
                self.tick_count, self.environment.agents.len(), self.environment.resources.len());
            println!("⏱️  TICK {}: Population={}, Resources={}", 
                self.tick_count, self.environment.agents.len(), self.environment.resources.len());
        }
        
        // Collect decisions sequentially (parallel approach requires Arc/Mutex)
        let agent_ids: Vec<uuid::Uuid> = self.environment.agents.keys().cloned().collect();
        let mut decisions: Vec<(uuid::Uuid, apex_core::cognitive::Decision)> = Vec::new();
        
        if self.tick_count == 1 {
            info!("🧠 First tick: Processing {} agents...", agent_ids.len());
        }
        
        for id in agent_ids.iter() {
            if let Some(sensor_data) = self.environment.get_sensor_data(id) {
                if let Some(agent) = self.environment.agents.get_mut(id) {
                    match agent.tick(&sensor_data) {
                        Ok(decision) => decisions.push((*id, decision)),
                        Err(e) => warn!("Agent {} error: {}", id, e),
                    }
                }
            }
        }

        // 2. Execute Decisions
        for (id, decision) in decisions {
            self.execute_decision(id, decision.clone());
            
            // Provide immediate learning feedback based on action results
            if let Some(agent) = self.environment.agents.get_mut(&id) {
                let reward = match decision.action {
                    apex_core::cognitive::ActionType::Consume => {
                        // Reward if energy increased (food was found)
                        let energy_delta = agent.energy - 100.0; // Rough baseline
                        (energy_delta / 100.0).clamp(-1.0, 1.0)
                    },
                    apex_core::cognitive::ActionType::Reproduce => {
                        // Reward successful reproduction
                        if agent.offspring_count > 0 {
                            1.0
                        } else {
                            -0.2
                        }
                    },
                    apex_core::cognitive::ActionType::Attack => {
                        // Reward based on recent kills
                        if agent.kills > 0 {
                            0.5
                        } else {
                            -0.1
                        }
                    },
                    apex_core::cognitive::ActionType::Idle => {
                        // Small penalty for idling when energy is low
                        if agent.energy < 200.0 {
                            -0.1
                        } else {
                            0.0
                        }
                    },
                    _ => 0.0,
                };
                
                let experience = apex_core::cognitive::Experience {
                    sensor_snapshot: apex_core::cognitive::SensorData {
                        visual_input: vec![],
                        energy_level: agent.energy / 500.0,
                        health_level: agent.health / 100.0,
                        signals: vec![],
                        gradients: std::collections::HashMap::new(),
                    },
                    decision_taken: decision.clone(),
                    outcome: apex_core::cognitive::Outcome {
                        energy_change: 0.0,
                        health_change: 0.0,
                        raw_reward: reward,
                    },
                };
                
                agent.feedback(&experience);
            }
        }
        
        // Phase 4: Pack formation and social bonds
        self.update_social_structures();
        
        // Phase 5: Learning from experience
        self.update_agent_learning();
        
        // Phase 7: Disease transmission
        if self.tick_count % 50 == 0 {
            self.transmit_disease();
        }
        
        // Phase 2: Combat resolution
        self.resolve_combat();
        
        // Phase 1: Reproduction
        self.process_reproduction();

        // 3. Environment Physics & Cleanup
        self.environment.update_physics();
        
        // Rebuild trees
        self.environment.rebuild_agent_tree();
        self.environment.rebuild_resource_tree();
        
        // Remove dead agents (Phase 2: drop meat resources)
        let mut corpse_positions = Vec::new();
        let alive_before = self.environment.agents.len();
        self.environment.agents.retain(|id, agent| {
            if !agent.is_alive {
                info!("💀 Agent {} died - Energy: {:.1}, Health: {:.1}, Age: {}", 
                    id, agent.energy, agent.health, agent.age);
                corpse_positions.push((agent.position, agent.body_size * 50.0)); // Meat amount based on size
                false
            } else {
                true
            }
        });
        
        // Spawn meat from corpses
        for (pos, meat_amount) in corpse_positions {
            self.environment.spawn_meat(pos, meat_amount);
        }
        
        let alive_after = self.environment.agents.len();
        if alive_before != alive_after {
            let deaths = alive_before - alive_after;
            warn!("⚰️  {} agents died this tick! ({} -> {})", 
                deaths, alive_before, alive_after);
            println!("💀 {} AGENTS DIED! Population: {} -> {}", deaths, alive_before, alive_after);
        }

        // 4. Resource Regeneration (Phase 1: diverse resources)
        if self.tick_count % 10 == 0 {
            self.environment.spawn_resource();
        }
        
        // Phase 2: Environmental hazards (every 100 ticks)
        if self.tick_count % 100 == 0 {
            self.spawn_environmental_hazard();
        }

        if self.tick_count % 100 == 0 {
            info!("Tick {}: Population {}", self.tick_count, self.environment.agents.len());
        }

        Ok(())
    }

    fn execute_decision(&mut self, agent_id: uuid::Uuid, decision: apex_core::cognitive::Decision) {
        // 1. Movement (requires mutable agent)
        // We extract necessary data first to minimize borrow scope
        let (pos_x, pos_y) = if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
            let speed = agent.genome.metabolism.movement_speed;
            let dx = decision.movement.0 * speed;
            let dy = decision.movement.1 * speed;
            
            let new_x = (agent.position.0 + dx).clamp(0.0, self.environment.width);
            let new_y = (agent.position.1 + dy).clamp(0.0, self.environment.height);
            
            // Check for wall collisions
            let mut collision = false;
            let p = crate::spatial::Point { x: new_x, y: new_y };
            for wall in &self.environment.walls {
                if wall.contains(&p) {
                    collision = true;
                    break;
                }
            }

            if !collision {
                agent.position.0 = new_x;
                agent.position.1 = new_y;
            }
            
            // Energy cost for movement - DRASTICALLY REDUCED
            let move_cost = (dx*dx + dy*dy).sqrt() * 0.01; // Was 0.1, now 0.01
            agent.energy -= move_cost;
            
            (agent.position.0, agent.position.1)
        } else {
            return;
        };

        // 2. Actions (requires mutable environment)
        match decision.action {
            apex_core::cognitive::ActionType::Consume => {
                use tracing::{debug, info};
                debug!("🍴 Agent {} attempting to consume", agent_id);
                // Find resources near pos_x, pos_y using QuadTree
                let interaction_range = 5.0;
                let query_rect = crate::spatial::Rect {
                    x: pos_x - interaction_range,
                    y: pos_y - interaction_range,
                    w: interaction_range * 2.0,
                    h: interaction_range * 2.0,
                };
                
                let candidates = self.environment.resource_tree.query(&query_rect);
                debug!("🔍 Found {} resource candidates near agent {}", candidates.len(), agent_id);
                let mut energy_gained = 0.0;
                let mut health_impact = 0.0;
                let mut consumed_ids = Vec::new();
                
                // Get agent properties
                let is_carnivore = self.environment.agents.get(&agent_id).map(|a| a.is_carnivore).unwrap_or(false);
                
                for item in candidates {
                    if let Some(res) = self.environment.resources.get(&item.data) {
                        let dx = res.position.0 - pos_x;
                        let dy = res.position.1 - pos_y;
                        let dist = (dx*dx + dy*dy).sqrt();
                        
                        if dist < interaction_range {
                            // Phase 1: Resource type compatibility
                            let can_eat = match res.resource_type {
                                crate::environment::ResourceType::Plant => !is_carnivore,
                                crate::environment::ResourceType::Meat => is_carnivore,
                                crate::environment::ResourceType::Water => true,
                                crate::environment::ResourceType::Toxin => false,
                            };
                            
                            if can_eat {
                                energy_gained += res.amount * res.quality;
                            } else if res.resource_type == crate::environment::ResourceType::Toxin {
                                health_impact -= res.amount * 0.5;
                                info!("☠️  Agent {} ate TOXIN! Health damage: {:.1}", agent_id, res.amount * 0.5);
                            } else {
                                continue;
                            }
                            consumed_ids.push(item.data);
                        }
                    }
                }
                
                // Remove consumed resources
                for id in consumed_ids {
                    self.environment.resources.remove(&id);
                }
                
                // Apply energy gain and health impact
                if energy_gained > 0.0 || health_impact != 0.0 {
                    if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                        let final_gain = energy_gained * agent.genome.metabolism.digestion_efficiency;
                        agent.energy += final_gain;
                        agent.health += health_impact;
                        
                        if final_gain > 0.0 {
                            println!("✅ AGENT ATE! Energy: {:.1} -> {:.1} (+{:.1})", 
                                agent.energy - final_gain, agent.energy, final_gain);
                            info!("✅ Agent {} consumed resources! Gained {:.1} energy (raw: {:.1})", 
                                agent_id, final_gain, energy_gained);
                        }
                        if health_impact < 0.0 {
                            println!("☠️  TOXIN! Agent health: {:.1}", agent.health);
                        }
                    }
                } else {
                    debug!("❌ Agent {} found no compatible resources to consume", agent_id);
                }
            },
            apex_core::cognitive::ActionType::Reproduce => {
                // Asexual reproduction for now
                let mut offspring = None;
                
                if let Some(parent) = self.environment.agents.get_mut(&agent_id) {
                    if parent.energy > 80.0 {
                        parent.energy -= 50.0; // Cost of reproduction
                        
                        // Clone genome and mutate
                        let mut child_genome = parent.genome.clone();
                        child_genome.parents = vec![parent.id];
                        child_genome.generation += 1;
                        child_genome.id = uuid::Uuid::new_v4();
                        
                        apex_evolution::reproduction::ReproductionEngine::mutate(&mut child_genome);
                        
                        // Create child agent
                        // We need to call factory, but factory is in another crate.
                        // We can't call it easily inside this borrow.
                        // We'll defer creation.
                        offspring = Some((child_genome, parent.position));
                    }
                }
                
                if let Some((genome, pos)) = offspring {
                    // Offset position slightly
                    let new_pos = (pos.0 + 1.0, pos.1 + 1.0);
                    if let Ok(child_agent) = AgentFactory::create_agent(genome, new_pos) {
                        self.environment.add_agent(child_agent);
                    }
                }
            },
            apex_core::cognitive::ActionType::Special => {
                self.handle_special_skill(agent_id);
            },
            _ => {}
        }
    }

    fn handle_special_skill(&mut self, agent_id: uuid::Uuid) {
        use apex_core::agent::SpecialSkill;
        use rand::Rng;

        let (skill, pos, damage) = if let Some(agent) = self.environment.agents.get(&agent_id) {
            if agent.skill_cooldown > 0 {
                return;
            }
            (agent.special_skill.clone(), agent.position, agent.attack_damage)
        } else {
            return;
        };

        match skill {
            SpecialSkill::Thunderbolt => {
                let range = 60.0;
                let query_rect = crate::spatial::Rect {
                    x: pos.0 - range,
                    y: pos.1 - range,
                    w: range * 2.0,
                    h: range * 2.0,
                };
                let nearby = self.environment.agent_tree.query(&query_rect);
                let mut hit_ids = Vec::new();
                for item in nearby {
                    if item.data != agent_id {
                        hit_ids.push(item.data);
                    }
                }
                for hit_id in hit_ids {
                    if let Some(target) = self.environment.agents.get_mut(&hit_id) {
                        if !target.is_invulnerable {
                            target.health -= damage * 3.0;
                            println!("⚡ THUNDERBOLT! {} hit {} for {:.1} damage", agent_id, hit_id, damage * 3.0);
                        }
                    }
                }
                if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                    agent.skill_cooldown = 200;
                }
            },
            SpecialSkill::Teleport => {
                let mut rng = rand::thread_rng();
                let new_x = rng.gen_range(0.0..self.environment.width);
                let new_y = rng.gen_range(0.0..self.environment.height);
                if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                    agent.position = (new_x, new_y);
                    agent.skill_cooldown = 150;
                    println!("🌀 TELEPORT! {} jumped to ({:.1}, {:.1})", agent_id, new_x, new_y);
                }
            },
            SpecialSkill::Aegis => {
                if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                    agent.is_invulnerable = true;
                    agent.invulnerability_timer = 100;
                    agent.skill_cooldown = 400;
                    println!("🛡️  AEGIS! {} is now invulnerable", agent_id);
                }
            },
            SpecialSkill::Swiftness => {
                if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                    agent.energy += 100.0;
                    agent.skill_cooldown = 100;
                    println!("👟 SWIFTNESS! {} gained energy burst", agent_id);
                }
            },
            SpecialSkill::Regeneration => {
                if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                    agent.health = (agent.health + 30.0).min(100.0);
                    agent.skill_cooldown = 200;
                    println!("💚 REGENERATION! {} healed", agent_id);
                }
            },
            _ => {}
        }
    }
    
    /// Phase 2: Combat System
    fn resolve_combat(&mut self) {
        use tracing::info;
        let agent_ids: Vec<uuid::Uuid> = self.environment.agents.keys().cloned().collect();
        let mut combat_events = Vec::new(); // (attacker_id, victim_id, damage)
        
        for attacker_id in &agent_ids {
            if let Some(attacker) = self.environment.agents.get(attacker_id) {
                if !attacker.is_carnivore || attacker.attack_damage <= 0.0 {
                    continue;
                }
                
                // Find nearby agents to attack
                let attack_range = 10.0;
                let query_rect = crate::spatial::Rect {
                    x: attacker.position.0 - attack_range,
                    y: attacker.position.1 - attack_range,
                    w: attack_range * 2.0,
                    h: attack_range * 2.0,
                };
                
                let nearby = self.environment.agent_tree.query(&query_rect);
                for item in nearby {
                    let victim_id = item.data;
                    if victim_id == *attacker_id {
                        continue; // Don't attack self
                    }
                    
                    if let Some(victim) = self.environment.agents.get(&victim_id) {
                        let dx = victim.position.0 - attacker.position.0;
                        let dy = victim.position.1 - attacker.position.1;
                        let dist = (dx*dx + dy*dy).sqrt();
                        
                        if dist < attack_range {
                            let damage = (attacker.attack_damage - victim.defense).max(0.5);
                            combat_events.push((*attacker_id, victim_id, damage));
                            break; // One attack per tick
                        }
                    }
                }
            }
        }
        
        // Apply combat damage
        for (attacker_id, victim_id, damage) in combat_events {
            if let Some(victim) = self.environment.agents.get_mut(&victim_id) {
                victim.health -= damage;
                info!("⚔️  COMBAT! Attacker {} dealt {:.1} damage to {}. Victim health: {:.1}",
                    attacker_id, damage, victim_id, victim.health);
                println!("⚔️  COMBAT! Damage: {:.1}, Victim health: {:.1}", damage, victim.health);
            }
            if let Some(attacker) = self.environment.agents.get_mut(&attacker_id) {
                attacker.kills += 1;
            }
        }
    }
    
    /// Phase 1: Reproduction System
    fn process_reproduction(&mut self) {
        use tracing::info;
        use apex_core::genome::Genome;
        
        let agent_ids: Vec<uuid::Uuid> = self.environment.agents.keys().cloned().collect();
        let mut offspring_to_spawn = Vec::new(); // (genome, position)
        
        // Find pairs of fertile agents
        for i in 0..agent_ids.len() {
            // HARD STOP: Don't even try to reproduce if at 95% capacity
            if self.environment.agents.len() + offspring_to_spawn.len() >= (self.config.max_population * 95 / 100) {
                println!("🚫 Population at 95% capacity ({}/{}), halting reproduction", 
                    self.environment.agents.len(), self.config.max_population);
                break;
            }
            
            let parent1_id = agent_ids[i];
            if let Some(parent1) = self.environment.agents.get(&parent1_id) {
                if !parent1.can_reproduce {
                    continue;
                }
                
                // Find a nearby mate
                let mate_range = 20.0;
                let query_rect = crate::spatial::Rect {
                    x: parent1.position.0 - mate_range,
                    y: parent1.position.1 - mate_range,
                    w: mate_range * 2.0,
                    h: mate_range * 2.0,
                };
                
                let nearby = self.environment.agent_tree.query(&query_rect);
                for item in nearby {
                    let parent2_id = item.data;
                    if parent2_id == parent1_id {
                        continue;
                    }
                    
                    if let Some(parent2) = self.environment.agents.get(&parent2_id) {
                        if !parent2.can_reproduce {
                            continue;
                        }
                        
                        let dx = parent2.position.0 - parent1.position.0;
                        let dy = parent2.position.1 - parent1.position.1;
                        let dist = (dx*dx + dy*dy).sqrt();
                        
                        if dist < mate_range {
                            // Check population cap before breeding
                            let current_total = self.environment.agents.len() + offspring_to_spawn.len();
                            if current_total >= self.config.max_population {
                                continue; // Skip this reproduction
                            }
                            
                            // Limit offspring queue to prevent explosion
                            if offspring_to_spawn.len() > 50 {
                                continue; // Max 50 births per tick
                            }
                            
                            // REPRODUCE!
                            let child_genome = Genome::breed(&parent1.genome, &parent2.genome);
                            let child_generation = child_genome.generation;
                            let child_pos = (
                                (parent1.position.0 + parent2.position.0) / 2.0,
                                (parent1.position.1 + parent2.position.1) / 2.0,
                            );
                            
                            offspring_to_spawn.push((parent1_id, parent2_id, child_genome, child_pos));
                            info!("💕 MATING! {} + {} → offspring gen {}", 
                                parent1_id, parent2_id, child_generation);
                            println!("💕 REPRODUCTION! Gen {} + Gen {} → Gen {}",
                                parent1.generation, parent2.generation, child_generation);
                            break; // One offspring per tick
                        }
                    }
                }
            }
        }
        
        // Spawn offspring and deduct energy from parents (respecting max population)
        for (parent1_id, parent2_id, child_genome, child_pos) in offspring_to_spawn {
            // Check if we're at max population
            if self.environment.agents.len() >= self.config.max_population {
                info!("🚫 Max population reached ({}/{}), skipping reproduction", 
                    self.environment.agents.len(), self.config.max_population);
                break;
            }
            
            let energy_cost = child_genome.reproduction.offspring_energy_cost / 2.0; // Split cost
            
            // Deduct from parent 1
            if let Some(parent1) = self.environment.agents.get_mut(&parent1_id) {
                parent1.energy -= energy_cost;
                parent1.offspring_count += 1;
                parent1.reproduction_cooldown = parent1.genome.reproduction.gestation_time;
            }
            
            // Deduct from parent 2
            if let Some(parent2) = self.environment.agents.get_mut(&parent2_id) {
                parent2.energy -= energy_cost;
                parent2.offspring_count += 1;
                parent2.reproduction_cooldown = parent2.genome.reproduction.gestation_time;
            }
            
            // Create child
            if let Ok(child_agent) = AgentFactory::create_agent(child_genome, child_pos) {
                info!("👶 BIRTH! New agent {} at ({:.1}, {:.1})", child_agent.id, child_pos.0, child_pos.1);
                self.environment.add_agent(child_agent);
            }
        }
    }
    
    /// Phase 2: Environmental Hazards
    fn spawn_environmental_hazard(&mut self) {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        // Random hazard location
        let hazard_x = rng.gen_range(0.0..self.environment.width);
        let hazard_y = rng.gen_range(0.0..self.environment.height);
        let hazard_radius = rng.gen_range(30.0..80.0);
        
        println!("☢️  HAZARD SPAWNED at ({:.1}, {:.1}), radius {:.1}", hazard_x, hazard_y, hazard_radius);
        
        // Damage agents in radius
        let agent_ids: Vec<uuid::Uuid> = self.environment.agents.keys().cloned().collect();
        for agent_id in agent_ids {
            if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                let dx = agent.position.0 - hazard_x;
                let dy = agent.position.1 - hazard_y;
                let dist = (dx*dx + dy*dy).sqrt();
                
                if dist < hazard_radius {
                    let damage = (hazard_radius - dist) / hazard_radius * 20.0; // Max 20 damage at center
                    agent.health -= damage;
                    info!("☢️  Agent {} took {:.1} hazard damage! Health: {:.1}", agent_id, damage, agent.health);
                }
            }
        }
    }
    
    /// Phase 4: Pack Formation and Social Bonding
    fn update_social_structures(&mut self) {
        use tracing::info;
        let agent_ids: Vec<uuid::Uuid> = self.environment.agents.keys().cloned().collect();
        let mut new_packs = Vec::new(); // (agent_id, nearby_pack_id)
        
        for agent_id in &agent_ids {
            if let Some(agent) = self.environment.agents.get(agent_id) {
                if agent.pack_id.is_some() {
                    continue; // Already in pack
                }
                
                let pack_affinity = agent.genome.social.pack_affinity;
                if rand::random::<f32>() > pack_affinity {
                    continue; // Not interested in packs
                }
                
                // Look for nearby agents to form pack
                let social_range = agent.genome.social.communication_range;
                let query_rect = crate::spatial::Rect {
                    x: agent.position.0 - social_range,
                    y: agent.position.1 - social_range,
                    w: social_range * 2.0,
                    h: social_range * 2.0,
                };
                
                let nearby = self.environment.agent_tree.query(&query_rect);
                for item in nearby {
                    let other_id = item.data;
                    if other_id == *agent_id {
                        continue;
                    }
                    
                    if let Some(other) = self.environment.agents.get(&other_id) {
                        // Same diet type required for packing
                        if other.is_carnivore != agent.is_carnivore {
                            continue;
                        }
                        
                        if let Some(pack_id) = other.pack_id {
                            // Join existing pack
                            new_packs.push((*agent_id, pack_id));
                            info!("🤝 Agent {} joined pack {}", agent_id, pack_id);
                            println!("🤝 PACK FORMED! Agent joined existing pack");
                            break;
                        }
                    }
                }
            }
        }
        
        // Apply pack assignments
        for (agent_id, pack_id) in new_packs {
            if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                agent.pack_id = Some(pack_id);
            }
        }
        
        // Create new packs for lone compatible agents
        let lone_agents: Vec<uuid::Uuid> = self.environment.agents.iter()
            .filter(|(_, a)| a.pack_id.is_none() && a.genome.social.pack_affinity > 0.5)
            .map(|(id, _)| *id)
            .collect();
        
        if lone_agents.len() >= 2 {
            let new_pack_id = uuid::Uuid::new_v4();
            for agent_id in lone_agents.iter().take(4) {
                if let Some(agent) = self.environment.agents.get_mut(agent_id) {
                    agent.pack_id = Some(new_pack_id);
                }
            }
            if lone_agents.len() >= 2 {
                info!("🎉 NEW PACK CREATED! ID: {}, Size: {}", new_pack_id, lone_agents.len().min(4));
                println!("🎉 NEW PACK CREATED! {} members", lone_agents.len().min(4));
            }
        }
    }
    
    /// Phase 5: Adaptive Learning System
    fn update_agent_learning(&mut self) {
        for agent in self.environment.agents.values_mut() {
            // Learning improves food efficiency with age
            let age_experience = (agent.age as f32 / agent.max_age as f32).min(1.0);
            let learning_rate = agent.genome.memory.learning_speed;
            agent.learned_food_efficiency = 1.0 + (age_experience * learning_rate * 0.5);
            
            // Remember good food locations when energy > threshold
            if agent.energy > 400.0 {
                let current_tick = self.tick_count;
                agent.remembered_food_locations.push((agent.position.0, agent.position.1, current_tick));
                
                // Limit memory capacity
                let max_memories = agent.genome.memory.spatial_memory_capacity;
                if agent.remembered_food_locations.len() > max_memories {
                    agent.remembered_food_locations.remove(0);
                }
            }
            
            // Forget old memories based on retention
            let retention_ticks = (agent.genome.memory.memory_retention * 5000.0) as u64;
            agent.remembered_food_locations.retain(|(_, _, tick)| {
                self.tick_count - tick < retention_ticks
            });
            agent.remembered_danger_zones.retain(|(_, _, tick)| {
                self.tick_count - tick < retention_ticks
            });
            
            // Phase 7: Manage fat reserves
            if agent.energy > 350.0 {
                // Store excess energy as fat
                let max_fat = agent.body_size * 100.0;
                let excess = agent.energy - 350.0;
                let to_store = excess.min(max_fat - agent.fat_reserves);
                agent.energy -= to_store;
                agent.fat_reserves += to_store;
            } else if agent.energy < 200.0 && agent.fat_reserves > 0.0 {
                // Burn fat reserves
                let to_burn = agent.fat_reserves.min(100.0);
                agent.fat_reserves -= to_burn;
                agent.energy += to_burn * 0.8; // 80% efficiency
            }
            
            // Disease progression
            if agent.is_infected {
                let infection_duration = self.tick_count - agent.infection_tick;
                agent.health -= 0.1; // Disease damage
                
                // Recovery chance based on immunity
                if rand::random::<f32>() < agent.immunity_strength * 0.01 {
                    agent.is_infected = false;
                    agent.immunity_strength = (agent.immunity_strength + 0.1).min(1.0); // Acquired immunity
                    println!("✨ Agent RECOVERED from disease! Immunity: {:.1}", agent.immunity_strength);
                }
            }
        }
    }
    
    /// Phase 7: Disease Transmission
    fn transmit_disease(&mut self) {
        use tracing::info;
        let agent_ids: Vec<uuid::Uuid> = self.environment.agents.keys().cloned().collect();
        let mut new_infections = Vec::new();
        
        for agent_id in &agent_ids {
            if let Some(agent) = self.environment.agents.get(agent_id) {
                if !agent.is_infected {
                    continue;
                }
                
                // Infected agents spread disease in close proximity
                let infection_range = 15.0;
                let query_rect = crate::spatial::Rect {
                    x: agent.position.0 - infection_range,
                    y: agent.position.1 - infection_range,
                    w: infection_range * 2.0,
                    h: infection_range * 2.0,
                };
                
                let nearby = self.environment.agent_tree.query(&query_rect);
                for item in nearby {
                    let victim_id = item.data;
                    if victim_id == *agent_id {
                        continue;
                    }
                    
                    if let Some(victim) = self.environment.agents.get(&victim_id) {
                        if victim.is_infected {
                            continue;
                        }
                        
                        let dx = victim.position.0 - agent.position.0;
                        let dy = victim.position.1 - agent.position.1;
                        let dist = (dx*dx + dy*dy).sqrt();
                        
                        if dist < infection_range {
                            // Transmission chance based on immunity
                            let transmission_chance = 0.05 * (1.0 - victim.immunity_strength);
                            if rand::random::<f32>() < transmission_chance {
                                new_infections.push(victim_id);
                            }
                        }
                    }
                }
            }
        }
        
        // Apply infections
        for agent_id in new_infections {
            if let Some(agent) = self.environment.agents.get_mut(&agent_id) {
                agent.is_infected = true;
                agent.infection_tick = self.tick_count;
                info!("🦠 DISEASE SPREAD! Agent {} infected", agent_id);
                println!("🦠 DISEASE OUTBREAK! Agent infected");
            }
        }
        
        // Spontaneous outbreak (low chance)
        if rand::random::<f32>() < 0.01 {
            let random_agent_id = agent_ids.get(rand::random::<usize>() % agent_ids.len().max(1));
            if let Some(agent_id) = random_agent_id {
                if let Some(agent) = self.environment.agents.get_mut(agent_id) {
                    if !agent.is_infected {
                        agent.is_infected = true;
                        agent.infection_tick = self.tick_count;
                        println!("🦠 SPONTANEOUS OUTBREAK! Patient zero identified");
                    }
                }
            }
        }
    }
}
