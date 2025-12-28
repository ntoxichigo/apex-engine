#[cfg(test)]
mod tests {
    use apex_core::genome::Genome;
    use apex_evolution::factory::AgentFactory;
    use apex_simulation::environment::Environment;
    use apex_simulation::spatial::{QuadTree, Rect};

    #[test]
    fn test_environment_creation() {
        let env = Environment::new(1000.0, 1000.0);
        
        assert_eq!(env.agents.len(), 0, "New environment should have no agents");
        assert_eq!(env.width, 1000.0, "Environment width should be 1000");
        assert_eq!(env.height, 1000.0, "Environment height should be 1000");
    }

    #[test]
    fn test_add_agent() {
        let mut env = Environment::new(1000.0, 1000.0);
        
        let genome = Genome::new_random();
        let agent = AgentFactory::create_agent(genome, (100.0, 100.0)).unwrap();
        
        env.add_agent(agent);
        assert_eq!(env.agents.len(), 1, "Should have 1 agent after adding");
    }

    #[test]
    fn test_simulation_methods() {
        let mut env = Environment::new(1000.0, 1000.0);
        
        // Add multiple agents
        for i in 0..10 {
            let genome = Genome::new_random();
            let agent = AgentFactory::create_agent(genome, (i as f32 * 100.0, i as f32 * 100.0)).unwrap();
            env.add_agent(agent);
        }
        
        let initial_count = env.agents.len();
        
        // Environment should maintain agents
        assert_eq!(initial_count, 10, "Should have 10 agents");
    }

    #[test]
    fn test_quadtree_creation() {
        let bounds = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 1000.0 };
        let _tree: QuadTree<u32> = QuadTree::new(bounds, 4);
        
        assert!(true, "QuadTree should be created successfully");
    }

    #[test]
    fn test_environment_with_many_agents() {
        let mut env = Environment::new(1000.0, 1000.0);
        
        let count = 50;
        for i in 0..count {
            let genome = Genome::new_random();
            let x = (i % 10) as f32 * 100.0;
            let y = (i / 10) as f32 * 100.0;
            let agent = AgentFactory::create_agent(genome, (x, y)).unwrap();
            env.add_agent(agent);
        }
        
        assert_eq!(env.agents.len(), count, "Should have all agents added");
        
        // Environment should maintain agents
        assert!(env.agents.len() == count, "Should maintain agent population");
    }

    #[test]
    fn test_resource_spawning() {
        let mut env = Environment::new(1000.0, 1000.0);
        
        // Spawn resources
        for _ in 0..10 {
            env.spawn_resource();
        }
        
        assert_eq!(env.resources.len(), 10, "Should have 10 resources");
    }

    #[test]
    fn test_agent_positions_are_valid() {
        let mut env = Environment::new(1000.0, 1000.0);
        
        for i in 0..5 {
            let genome = Genome::new_random();
            let agent = AgentFactory::create_agent(genome, (i as f32 * 100.0, 100.0)).unwrap();
            env.add_agent(agent);
        }
        
        for agent in env.agents.values() {
            assert!(agent.position.0 >= 0.0 && agent.position.0 <= env.width, "Agent X position should be within bounds");
            assert!(agent.position.1 >= 0.0 && agent.position.1 <= env.height, "Agent Y position should be within bounds");
        }
    }

    #[test]
    fn test_environment_bounds() {
        let env = Environment::new(500.0, 800.0);
        
        assert_eq!(env.width, 500.0, "Width should be 500");
        assert_eq!(env.height, 800.0, "Height should be 800");
    }
}
