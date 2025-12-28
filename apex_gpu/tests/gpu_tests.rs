#[cfg(test)]
mod tests {
    use apex_core::genome::{NeuralArchitecture, LayerGene, LayerType, ActivationFunction};
    use apex_gpu::neural_gpu::GpuNeuralBrain;
    use candle_core::Device;

    #[test]
    fn test_gpu_neural_brain_creation() {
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
        
        let device = Device::Cpu;
        let result = GpuNeuralBrain::new(arch.clone(), device);
        assert!(result.is_ok(), "GpuNeuralBrain should be created successfully");
    }

    #[test]
    fn test_different_architectures() {
        let architectures = vec![
            vec![(20, ActivationFunction::ReLU), (10, ActivationFunction::Sigmoid)],
            vec![(30, ActivationFunction::Tanh), (15, ActivationFunction::GELU)],
            vec![(50, ActivationFunction::ReLU), (25, ActivationFunction::ReLU), (10, ActivationFunction::Tanh)],
        ];
        
        let device = Device::Cpu;
        
        for arch_spec in architectures {
            let layers: Vec<LayerGene> = arch_spec
                .iter()
                .map(|(size, activation)| LayerGene {
                    layer_type: LayerType::Dense,
                    size: *size,
                    activation: activation.clone(),
                })
                .collect();
            
            let arch = NeuralArchitecture {
                layers,
                connections: vec![],
            };
            
            let result = GpuNeuralBrain::new(arch, device.clone());
            assert!(result.is_ok(), "Should create brain with various architectures");
        }
    }

    #[test]
    fn test_multiple_brains() {
        let device = Device::Cpu;
        
        // Create multiple brains
        for i in 1..=5 {
            let arch = NeuralArchitecture {
                layers: vec![
                    LayerGene {
                        layer_type: LayerType::Dense,
                        size: 10 + i * 5,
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
            
            let result = GpuNeuralBrain::new(arch, device.clone());
            assert!(result.is_ok(), "Should create brain {}", i);
        }
    }

    #[test]
    fn test_activation_functions() {
        let device = Device::Cpu;
        let activations = vec![
            ActivationFunction::ReLU,
            ActivationFunction::Tanh,
            ActivationFunction::Sigmoid,
            ActivationFunction::GELU,
        ];
        
        for activation in activations {
            let arch = NeuralArchitecture {
                layers: vec![
                    LayerGene {
                        layer_type: LayerType::Dense,
                        size: 15,
                        activation: activation.clone(),
                    },
                ],
                connections: vec![],
            };
            
            let result = GpuNeuralBrain::new(arch, device.clone());
            assert!(result.is_ok(), "Should support activation function: {:?}", activation);
        }
    }

    #[test]
    fn test_device_compatibility() {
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
        
        // Test CPU device
        let cpu_device = Device::Cpu;
        let result = GpuNeuralBrain::new(arch.clone(), cpu_device);
        assert!(result.is_ok(), "Should work with CPU device");
        
        // GPU device would be tested here if available
        // let gpu_device = Device::new_cuda(0);
        // if let Ok(gpu) = gpu_device {
        //     let result = GpuNeuralBrain::new(arch.clone(), gpu);
        //     assert!(result.is_ok(), "Should work with GPU device");
        // }
    }

    #[test]
    fn test_layer_sizes() {
        let device = Device::Cpu;
        let sizes = vec![5, 10, 20, 50, 100];
        
        for size in sizes {
            let arch = NeuralArchitecture {
                layers: vec![
                    LayerGene {
                        layer_type: LayerType::Dense,
                        size,
                        activation: ActivationFunction::ReLU,
                    },
                ],
                connections: vec![],
            };
            
            let result = GpuNeuralBrain::new(arch, device.clone());
            assert!(result.is_ok(), "Should handle layer size: {}", size);
        }
    }
}
