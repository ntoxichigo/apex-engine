use apex_core::cognitive::{CognitiveCore, SensorData, WorkingMemory, Decision, Experience, ActionType};
use apex_core::error::{Result, ApexError};
use apex_core::genome::{NeuralArchitecture, ActivationFunction};
use candle_core::{Device, Tensor, DType};
use candle_nn::{Linear, VarBuilder, Module};

#[derive(Debug)]
pub struct GpuNeuralBrain {
    _architecture: NeuralArchitecture,
    device: Device,
    layers: Vec<GpuLayer>,
}

#[derive(Debug)]
struct GpuLayer {
    linear: Linear,
    activation: ActivationFunction,
}

impl GpuNeuralBrain {
    pub fn new(architecture: NeuralArchitecture, device: Device) -> Result<Self> {
        let mut layers = Vec::new();
        let mut prev_size = 64;

        // Create variable store
        let varmap = candle_nn::VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &device);

        for (idx, layer_gene) in architecture.layers.iter().enumerate() {
            let current_size = layer_gene.size;
            
            // Create linear layer
            let linear = candle_nn::linear(prev_size, current_size, vb.pp(&format!("layer_{}", idx)))
                .map_err(|e| ApexError::GeneticError(format!("Failed to create layer: {}", e)))?;

            layers.push(GpuLayer {
                linear,
                activation: layer_gene.activation.clone(),
            });

            prev_size = current_size;
        }

        Ok(Self {
            _architecture: architecture,
            device,
            layers,
        })
    }

    fn activate(&self, x: &Tensor, func: &ActivationFunction) -> Result<Tensor> {
        match func {
            ActivationFunction::ReLU => {
                candle_nn::ops::sigmoid(x).map_err(|e: candle_core::Error| ApexError::CognitiveError(e.to_string()))
            },
            ActivationFunction::Tanh => {
                x.tanh().map_err(|e: candle_core::Error| ApexError::CognitiveError(e.to_string()))
            },
            ActivationFunction::Sigmoid => {
                candle_nn::ops::sigmoid(x).map_err(|e: candle_core::Error| ApexError::CognitiveError(e.to_string()))
            },
            ActivationFunction::Linear => Ok(x.clone()),
            ActivationFunction::GELU => {
                x.gelu().map_err(|e: candle_core::Error| ApexError::CognitiveError(e.to_string()))
            },
        }
    }

    fn forward(&self, input: &Tensor) -> Result<Tensor> {
        let mut current = input.clone();

        for layer in &self.layers {
            // Linear: Wx + b
            current = layer.linear.forward(&current)
                .map_err(|e| ApexError::CognitiveError(e.to_string()))?;
            
            // Activation
            current = self.activate(&current, &layer.activation)?;
        }

        Ok(current)
    }

    fn flatten_sensors(sensors: &SensorData, device: &Device) -> Result<Tensor> {
        let mut input = Vec::with_capacity(64);
        
        let visual_len = sensors.visual_input.len().min(32);
        input.extend_from_slice(&sensors.visual_input[..visual_len]);
        input.resize(32, 0.0);
        
        input.push(sensors.energy_level);
        input.push(sensors.health_level);
        
        for i in 0..5 {
            if let Some(sig) = sensors.signals.get(i) {
                input.push(sig.strength);
            } else {
                input.push(0.0);
            }
        }
        
        let mut gradient_vals: Vec<f32> = sensors.gradients.values().cloned().collect();
        gradient_vals.resize(5, 0.0);
        input.extend(gradient_vals);
        
        input.resize(64, 0.0);
        
        Tensor::new(input.as_slice(), device)
            .map_err(|e| ApexError::CognitiveError(e.to_string()))
    }
}

impl CognitiveCore for GpuNeuralBrain {
    fn think(&mut self, sensors: &SensorData, memory: &mut WorkingMemory) -> Result<Decision> {
        let input_tensor = Self::flatten_sensors(sensors, &self.device)?;
        
        // Inject memory
        let mem_len = memory.attention_buffer.len().min(20);
        if mem_len > 0 {
            let mem_slice = &memory.attention_buffer[..mem_len];
            let _mem_tensor = Tensor::new(mem_slice, &self.device)
                .map_err(|e| ApexError::CognitiveError(e.to_string()))?;
            // Concatenate would go here (simplified)
        }

        let output = self.forward(&input_tensor)?;
        
        // Convert back to CPU for decision making
        let output_vec: Vec<f32> = output.to_vec1()
            .map_err(|e| ApexError::CognitiveError(e.to_string()))?;

        if output_vec.len() < 6 {
            return Err(ApexError::CognitiveError("Network output too small".to_string()));
        }

        let move_x = output_vec[0].clamp(-1.0, 1.0);
        let move_y = output_vec[1].clamp(-1.0, 1.0);
        let action_prob = output_vec[2].clamp(0.0, 1.0);
        let action_selector = output_vec[3];
        
        let action = if action_prob > 0.5 {
            match action_selector {
                x if x < -0.6 => ActionType::Communicate,
                x if x < -0.2 => ActionType::Reproduce,
                x if x < 0.2 => ActionType::Consume,
                x if x < 0.6 => ActionType::Attack,
                _ => ActionType::Special,
            }
        } else {
            ActionType::Idle
        };

        if output_vec.len() > 6 {
            memory.attention_buffer = output_vec[6..].to_vec();
        }

        Ok(Decision {
            movement: (move_x, move_y),
            action,
            communication: None,
            focus_point: (output_vec[4], output_vec[5]),
        })
    }

    fn learn(&mut self, _experience: &Experience) {
        // GPU backprop would go here
    }

    fn serialize_state(&self) -> Result<Vec<u8>> {
        // Serialize tensors to bytes
        Ok(vec![]) // Placeholder
    }

    fn load_state(&mut self, _data: &[u8]) -> Result<()> {
        Ok(())
    }

    fn complexity(&self) -> f64 {
        self.layers.len() as f64 * 100.0
    }

    fn brain_type(&self) -> String {
        "gpu_neural".to_string()
    }
}
