#[cfg(test)]
mod tests {
    use apex_core::genome::Genome;
    use apex_evolution::factory::AgentFactory;
    use apex_evolution::reproduction::ReproductionEngine;

    #[test]
    fn test_agent_factory_creation() {
        let genome = Genome::new_random();
        let position = (10.0, 20.0);
        
        let result = AgentFactory::create_agent(genome, position);
        assert!(result.is_ok(), "Agent creation should succeed");
        
        let agent = result.unwrap();
        assert_eq!(agent.position, position, "Agent should be at specified position");
        assert_eq!(agent.energy, 100.0, "Agent should start with full energy");
        assert!(agent.is_alive, "Agent should be alive");
    }

    #[test]
    fn test_reproduction_crossover() {
        let genome1 = Genome::new_random();
        let genome2 = Genome::new_random();
        
        let agent1 = AgentFactory::create_agent(genome1, (0.0, 0.0)).unwrap();
        let agent2 = AgentFactory::create_agent(genome2, (10.0, 10.0)).unwrap();
        
        let result = ReproductionEngine::crossover(&agent1, &agent2);
        assert!(result.is_ok(), "Crossover should succeed");
        
        let child = result.unwrap();
        
        // Child should have both parents
        assert_eq!(child.parents.len(), 2, "Child should have 2 parents");
        assert_eq!(child.generation, agent1.generation.max(agent2.generation) + 1, "Child should be next generation");
    }

    #[test]
    fn test_mutation() {
        let mut genome = Genome::new_random();
        let original_generation = genome.generation;
        
        // Apply mutation
        ReproductionEngine::mutate(&mut genome);
        
        // Genome should still be valid
        assert_eq!(genome.generation, original_generation, "Generation should not change from mutation");
        assert!(genome.learning.learning_rate > 0.0, "Learning rate should still be valid");
    }

    #[test]
    fn test_multiple_mutations() {
        let mut genome = Genome::new_random();
        
        // Apply multiple mutations
        for _ in 0..10 {
            ReproductionEngine::mutate(&mut genome);
        }
        
        // Genome should still be valid after many mutations
        assert!(genome.metabolism.base_metabolic_rate > 0.0, "Metabolism should be valid");
        assert!(genome.learning.learning_rate > 0.0, "Learning should be valid");
    }

    #[test]
    fn test_batch_agent_creation() {
        let count = 50;
        let mut agents = Vec::new();
        
        for i in 0..count {
            let genome = Genome::new_random();
            let position = (i as f32 * 10.0, i as f32 * 10.0);
            
            match AgentFactory::create_agent(genome, position) {
                Ok(agent) => agents.push(agent),
                Err(e) => panic!("Failed to create agent {}: {}", i, e),
            }
        }
        
        assert_eq!(agents.len(), count, "Should create all agents successfully");
        
        // All agents should have unique IDs
        let unique_ids: std::collections::HashSet<_> = agents.iter().map(|a| a.id).collect();
        assert_eq!(unique_ids.len(), count, "All agents should have unique IDs");
    }

    #[test]
    fn test_genome_diversity() {
        let genome1 = Genome::new_random();
        let genome2 = Genome::new_random();
        
        // Different random genomes should have different IDs
        assert_ne!(genome1.id, genome2.id, "Random genomes should have different IDs");
    }

    #[test]
    fn test_crossover_inheritance() {
        let genome1 = Genome::new_random();
        let genome2 = Genome::new_random();
        
        let agent1 = AgentFactory::create_agent(genome1, (0.0, 0.0)).unwrap();
        let agent2 = AgentFactory::create_agent(genome2, (10.0, 10.0)).unwrap();
        
        let child_genome = ReproductionEngine::crossover(&agent1, &agent2).unwrap();
        
        // Check that child inherits from parents
        assert!(child_genome.parents.contains(&agent1.id) && child_genome.parents.contains(&agent2.id), 
                "Child should list both parents");
    }
}
