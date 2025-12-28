use apex_core::agent::{Agent, AgentId, AgentState};
use apex_core::cognitive::{SensorData, Signal};
use crate::spatial::{QuadTree, Rect, Point, SpatialItem};
use std::collections::HashMap;
use uuid::Uuid;
use rand::Rng;
use serde::{Serialize, Deserialize};

#[derive(Debug)]
pub struct Environment {
    pub width: f32,
    pub height: f32,
    pub agents: HashMap<AgentId, Agent>,
    pub resources: HashMap<Uuid, Resource>,
    pub signals: Vec<SignalPacket>,
    pub walls: Vec<Rect>,
    
    // Spatial Indices
    pub resource_tree: QuadTree<Uuid>,
    pub agent_tree: QuadTree<AgentId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: Uuid,
    pub position: (f32, f32),
    pub amount: f32,
    pub resource_type: ResourceType,
    pub quality: f32, // Phase 1: 0.0 to 1.0 (affects energy gain)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ResourceType {
    Plant,      // Herbivore food
    Meat,       // Carnivore food (from dead agents)
    Water,      // Universal need
    Toxin,      // Damages health
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalPacket {
    pub signal: Signal,
    pub position: (f32, f32),
    pub radius: f32,
    pub decay: f32,
}

#[derive(Serialize, Deserialize)]
pub struct EnvironmentState {
    pub width: f32,
    pub height: f32,
    pub agents: Vec<AgentState>,
    pub resources: Vec<Resource>,
    pub signals: Vec<SignalPacket>,
    pub walls: Vec<Rect>,
}

impl Environment {
    pub fn to_state(&self) -> Result<EnvironmentState, apex_core::error::ApexError> {
        let mut agent_states = Vec::new();
        for agent in self.agents.values() {
            agent_states.push(agent.to_state()?);
        }

        Ok(EnvironmentState {
            width: self.width,
            height: self.height,
            agents: agent_states,
            resources: self.resources.values().cloned().collect(),
            signals: self.signals.clone(),
            walls: self.walls.clone(),
        })
    }

    pub fn from_state(state: EnvironmentState) -> Result<Self, apex_core::error::ApexError> {
        let mut env = Self::new(state.width, state.height);
        
        for agent_state in state.agents {
            let agent = apex_evolution::factory::AgentFactory::from_state(agent_state)?;
            env.agents.insert(agent.id, agent);
        }

        for resource in state.resources {
            env.resources.insert(resource.id, resource);
        }

        env.signals = state.signals;
        env.walls = state.walls;
        
        env.rebuild_agent_tree();
        env.rebuild_resource_tree();

        Ok(env)
    }
    pub fn new(width: f32, height: f32) -> Self {
        let boundary = Rect { x: 0.0, y: 0.0, w: width, h: height };
        Self {
            width,
            height,
            agents: HashMap::new(),
            resources: HashMap::new(),
            signals: Vec::new(),
            walls: Vec::new(),
            resource_tree: QuadTree::new(boundary.clone(), 16),
            agent_tree: QuadTree::new(boundary, 16),
        }
    }

    pub fn add_agent(&mut self, agent: Agent) {
        use tracing::info;
        let item = SpatialItem {
            id: Uuid::new_v4(), // SpatialItem ID, not Agent ID (though we could match them)
            position: Point { x: agent.position.0, y: agent.position.1 },
            data: agent.id,
        };
        self.agent_tree.insert(item);
        info!("📍 Adding agent {} to environment at ({:.1}, {:.1}). Total agents: {}", 
            agent.id, agent.position.0, agent.position.1, self.agents.len() + 1);
        self.agents.insert(agent.id, agent);
    }

    pub fn spawn_resource(&mut self) {
        use tracing::debug;
        let mut rng = rand::thread_rng();
        let x = rng.gen_range(0.0..self.width);
        let y = rng.gen_range(0.0..self.height);
        let id = Uuid::new_v4();
        
        // Phase 1: Diverse resource types
        let resource_type = match rng.gen_range(0..10) {
            0..=6 => ResourceType::Plant,  // 70% plants
            7..=8 => ResourceType::Water,  // 20% water
            _ => ResourceType::Toxin,      // 10% toxins
        };
        
        let amount = rng.gen_range(20.0..80.0); // INCREASED resource value
        let quality = rng.gen_range(0.5..1.0);  // Phase 1: quality variation
        
        let resource = Resource {
            id,
            position: (x, y),
            amount,
            resource_type,
            quality,
        };
        
        debug!("🍃 Spawned {:?} at ({:.1}, {:.1}) with amount {:.1}, quality {:.2}. Total: {}", 
            resource.resource_type, x, y, amount, quality, self.resources.len() + 1);
        
        self.resources.insert(id, resource);
        self.resource_tree.insert(SpatialItem {
            id: Uuid::new_v4(),
            position: Point { x, y },
            data: id,
        });
    }
    
    /// Phase 2: Spawn meat from dead agent
    pub fn spawn_meat(&mut self, position: (f32, f32), amount: f32) {
        use tracing::info;
        let id = Uuid::new_v4();
        let resource = Resource {
            id,
            position,
            amount,
            resource_type: ResourceType::Meat,
            quality: 0.8, // Good quality
        };
        
        info!("🍖 Spawned MEAT at ({:.1}, {:.1}) with amount {:.1}", 
            position.0, position.1, amount);
        println!("🍖 MEAT spawned from corpse! Amount: {:.1}", amount);
        
        self.resources.insert(id, resource);
        self.resource_tree.insert(SpatialItem {
            id: Uuid::new_v4(),
            position: Point { x: position.0, y: position.1 },
            data: id,
        });
    }

    pub fn rebuild_agent_tree(&mut self) {
        self.agent_tree.clear();
        for agent in self.agents.values() {
            self.agent_tree.insert(SpatialItem {
                id: Uuid::new_v4(),
                position: Point { x: agent.position.0, y: agent.position.1 },
                data: agent.id,
            });
        }
    }
    
    pub fn rebuild_resource_tree(&mut self) {
        self.resource_tree.clear();
        for res in self.resources.values() {
            self.resource_tree.insert(SpatialItem {
                id: Uuid::new_v4(),
                position: Point { x: res.position.0, y: res.position.1 },
                data: res.id,
            });
        }
    }

    pub fn get_sensor_data(&self, agent_id: &AgentId) -> Option<SensorData> {
        let agent = self.agents.get(agent_id)?;
        let (ax, ay) = agent.position;
        let sensor_range = agent.genome.metabolism.sensor_range;

        // 1. Visual Input (Optimized with QuadTree)
        let mut visual_input = Vec::new();
        
        let query_rect = Rect {
            x: ax - sensor_range,
            y: ay - sensor_range,
            w: sensor_range * 2.0,
            h: sensor_range * 2.0,
        };
        
        let nearby_resource_ids = self.resource_tree.query(&query_rect);
        
        let mut nearest_resource_dist = f32::MAX;
        let mut nearest_resource_angle = 0.0;
        
        for item in nearby_resource_ids {
            if let Some(res) = self.resources.get(&item.data) {
                let dx = res.position.0 - ax;
                let dy = res.position.1 - ay;
                let dist = (dx*dx + dy*dy).sqrt();
                
                if dist < sensor_range && dist < nearest_resource_dist {
                    nearest_resource_dist = dist;
                    nearest_resource_angle = dy.atan2(dx);
                }
            }
        }
        
        // Normalize and push
        if nearest_resource_dist < f32::MAX {
            visual_input.push(nearest_resource_dist / sensor_range);
            visual_input.push(nearest_resource_angle / std::f32::consts::PI);
        } else {
            visual_input.push(1.0); // Max distance
            visual_input.push(0.0);
        }

        // 2. Signals (Still O(S) where S is signal count, could be optimized too)
        let mut detected_signals = Vec::new();
        for packet in &self.signals {
            let dx = packet.position.0 - ax;
            let dy = packet.position.1 - ay;
            let dist = (dx*dx + dy*dy).sqrt();
            
            if dist < packet.radius {
                let strength = packet.signal.strength * (1.0 - dist / packet.radius);
                if strength > 0.1 {
                    let mut sig = packet.signal.clone();
                    sig.strength = strength;
                    detected_signals.push(sig);
                }
            }
        }

        // 3. Gradients
        let mut gradients = HashMap::new();
        gradients.insert("energy".to_string(), 0.5);

        Some(SensorData {
            visual_input,
            signals: detected_signals,
            energy_level: agent.energy / 100.0,
            health_level: agent.health / 100.0,
            gradients,
        })
    }

    pub fn update_physics(&mut self) {
        self.signals.retain_mut(|s| {
            s.signal.strength -= s.decay;
            s.signal.strength > 0.0
        });
        
        // Rebuild trees after movement/changes
        // We do this in simulation step usually, but here is fine for signals
    }
}
