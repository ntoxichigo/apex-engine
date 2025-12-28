#[cfg(test)]
mod tests {
    use apex_core::genome::{NeuralArchitecture, SymbolicArchitecture, LayerGene, LayerType, ActivationFunction};
    use apex_core::cognitive::{SensorData, WorkingMemory, CognitiveCore};
    use apex_cognitive::{NeuralBrain, SymbolicBrain};
    use std::collections::HashMap;

    #[test]
    fn test_neural_brain_creation() {
        let arch = NeuralArchitecture {
            layers: vec![
                LayerGene {
                    layer_type: LayerType::Dense,
                    size: 20,
                    activation: ActivationFunction::ReLU,
                },
                LayerGene {
                    layer_type: LayerType::Dense,
                    size: 10,
                    activation: ActivationFunction::Sigmoid,
                },
            ],
            connections: vec![],
        };
        
        let result = NeuralBrain::new(arch.clone());
        assert!(result.is_ok(), "Neural brain should be created successfully");
    }

    #[test]
    fn test_symbolic_brain_creation() {
        let arch = SymbolicArchitecture {
            max_rules: 10,
            working_memory_capacity: 20,
            inference_depth: 5,
        };
        
        let _brain = SymbolicBrain::new(arch.clone());
        assert!(true, "Symbolic brain should be created successfully");
    }

    #[test]
    fn test_neural_brain_decision() {
        let arch = NeuralArchitecture {
            layers: vec![
                LayerGene {
                    layer_type: LayerType::Dense,
                    size: 15,
                    activation: ActivationFunction::ReLU,
                },
                LayerGene {
                    layer_type: LayerType::Dense,
                    size: 8,
                    activation: ActivationFunction::Tanh,
                },
            ],
            connections: vec![],
        };
        
        let mut brain = NeuralBrain::new(arch).expect("Failed to create neural brain");
        let mut memory = WorkingMemory::default();
        
        let sensors = SensorData {
            visual_input: vec![0.5, 0.3, 0.8],
            signals: vec![],
            energy_level: 0.7,
            health_level: 1.0,
            gradients: HashMap::new(),
        };
        
        let result = brain.think(&sensors, &mut memory);
        assert!(result.is_ok(), "Neural brain should make a decision");
        
        let decision = result.unwrap();
        // Decision should be valid
        assert!(decision.movement.0.is_finite() && decision.movement.1.is_finite(), 
                "Movement should be finite");
    }

    #[test]
    fn test_symbolic_brain_decision() {
        let arch = SymbolicArchitecture {
            max_rules: 10,
            working_memory_capacity: 20,
            inference_depth: 5,
        };
        
        let mut brain = SymbolicBrain::new(arch);
        let mut memory = WorkingMemory::default();
        
        let sensors = SensorData {
            visual_input: vec![0.5, 0.3, 0.8],
            signals: vec![],
            energy_level: 0.7,
            health_level: 1.0,
            gradients: HashMap::new(),
        };
        
        let result = brain.think(&sensors, &mut memory);
        assert!(result.is_ok(), "Symbolic brain should make a decision");
    }

    #[test]
    fn test_multiple_decisions() {
        let arch = NeuralArchitecture {
            layers: vec![
                LayerGene {
                    layer_type: LayerType::Dense,
                    size: 10,
                    activation: ActivationFunction::ReLU,
                },
            ],
            connections: vec![],
        };
        
        let mut brain = NeuralBrain::new(arch).expect("Failed to create neural brain");
        let mut memory = WorkingMemory::default();
        
        // Make multiple decisions
        for i in 0..10 {
            let sensors = SensorData {
                visual_input: vec![i as f32 * 0.1],
                signals: vec![],
                energy_level: 0.5,
                health_level: 1.0,
                gradients: HashMap::new(),
            };
            
            let result = brain.think(&sensors, &mut memory);
            assert!(result.is_ok(), "Decision {} should succeed", i);
        }
    }

    #[test]
    fn test_brain_types() {
        // Test that both brain types can be created
        let neural_arch = NeuralArchitecture {
            layers: vec![
                LayerGene {
                    layer_type: LayerType::Dense,
                    size: 10,
                    activation: ActivationFunction::ReLU,
                },
            ],
            connections: vec![],
        };
        
        let symbolic_arch = SymbolicArchitecture {
            max_rules: 5,
            working_memory_capacity: 10,
            inference_depth: 3,
        };
        
        let neural_result = NeuralBrain::new(neural_arch);
        assert!(neural_result.is_ok(), "Neural brain should be created");
        
        let _symbolic_brain = SymbolicBrain::new(symbolic_arch);
        assert!(true, "Symbolic brain should be created");
    }
}
