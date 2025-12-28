pub mod cognitive;
pub mod genome;
pub mod agent;
pub mod error;

pub use error::ApexError;

#[cfg(test)]
mod tests {
    use super::*;
    use genome::{Genome, NeuralArchitecture, LayerGene, LayerType, ActivationFunction, ArchitectureChromosome};
    use agent::Agent;
    use cognitive::{CognitiveCore, SensorData, Decision, ActionType};
    use std::collections::HashMap;

    #[test]
    fn test_genome_creation() {
        let genome = Genome::new_random();
        assert_eq!(genome.generation, 0, "Initial generation should be 0");
        assert_eq!(genome.parents.len(), 0, "Random genome should have no parents");
        
        // Check that architecture is valid
        match &genome.architecture {
            ArchitectureChromosome::Neural(arch) => {
                assert!(arch.layers.len() > 0, "Neural architecture should have layers");
            },
            ArchitectureChromosome::Symbolic(arch) => {
                assert!(arch.max_rules > 0, "Symbolic architecture should have rules");
            },
            ArchitectureChromosome::Hybrid(arch) => {
                assert!(arch.neural_component.layers.len() > 0, "Hybrid should have neural layers");
            },
        }
    }

    #[test]
    fn test_genome_fields() {
        let genome = Genome::new_random();
        
        // Check metabolism chromosome
        assert!(genome.metabolism.base_metabolic_rate > 0.0);
        assert!(genome.metabolism.movement_speed > 0.0);
        
        // Check learning chromosome
        assert!(genome.learning.learning_rate > 0.0);
    }

    #[test]
    fn test_neural_architecture() {
        let layers = vec![
            LayerGene {
                layer_type: LayerType::Dense,
                size: 64,
                activation: ActivationFunction::ReLU,
            },
            LayerGene {
                layer_type: LayerType::Dense,
                size: 32,
                activation: ActivationFunction::Tanh,
            },
        ];
        
        let arch = NeuralArchitecture {
            layers: layers.clone(),
            connections: vec![],
        };
        
        assert_eq!(arch.layers.len(), 2, "Should have 2 layers");
        assert_eq!(arch.layers[0].size, 64, "First layer should have size 64");
    }

    #[test]
    fn test_sensor_data_creation() {
        let data = SensorData {
            visual_input: vec![0.0, 0.5, 1.0],
            signals: vec![],
            energy_level: 0.8,
            health_level: 1.0,
            gradients: HashMap::new(),
        };
        
        assert_eq!(data.visual_input.len(), 3, "Should have 3 visual inputs");
        assert_eq!(data.energy_level, 0.8, "Energy level should be 0.8");
        assert!(data.signals.is_empty(), "Should have no signals");
    }

    #[test]
    fn test_decision_creation() {
        let decision = Decision {
            movement: (1.0, 0.5),
            action: ActionType::Idle,
            communication: None,
            focus_point: (0.0, 0.0),
        };
        
        assert_eq!(decision.movement, (1.0, 0.5), "Movement should be (1.0, 0.5)");
        assert_eq!(decision.action, ActionType::Idle, "Action should be Idle");
    }

    #[test]
    fn test_action_types() {
        use uuid::Uuid;
        
        let idle = ActionType::Idle;
        let consume = ActionType::Consume;
        let _attack = ActionType::Attack(Uuid::new_v4());
        let _reproduce = ActionType::Reproduce;
        
        assert_eq!(idle, ActionType::Idle, "Idle should equal Idle");
        assert_eq!(consume, ActionType::Consume, "Consume should equal Consume");
    }

    #[test]
    fn test_genome_cloning() {
        let genome1 = Genome::new_random();
        let genome2 = genome1.clone();
        
        assert_eq!(genome1.id, genome2.id, "Cloned genome should have same ID");
        assert_eq!(genome1.generation, genome2.generation, "Cloned genome should have same generation");
    }
}
