use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationConfig {
    pub world_width: f32,
    pub world_height: f32,
    pub initial_population: usize,
    pub max_population: usize,
    pub resource_regeneration_rate: f32,
    pub tick_rate_ms: u64,
    pub hunger_games_mode: bool,
    pub arena_radius: f32,
    pub arena_shrink_rate: f32,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            world_width: 1000.0,
            world_height: 1000.0,
            initial_population: 100,
            max_population: 1000,
            resource_regeneration_rate: 1.0,
            tick_rate_ms: 100,
            hunger_games_mode: false,
            arena_radius: 1000.0,
            arena_shrink_rate: 0.1,
        }
    }
}
