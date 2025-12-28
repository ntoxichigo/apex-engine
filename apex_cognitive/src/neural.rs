use apex_core::cognitive::{CognitiveCore, SensorData, WorkingMemory, Decision, Experience, ActionType};
use apex_core::error::{Result, ApexError};
use apex_core::genome::{NeuralArchitecture, ActivationFunction};
use serde::{Deserialize, Serialize};
use ndarray::{Array1, Array2};
use rand_distr::{Normal, Distribution};

#[derive(Debug, Serialize, Deserialize)]
pub struct NeuralBrain {
    architecture: NeuralArchitecture,
    layers: Vec<Layer>,
    learning_rate: f32,
    // Cache for backpropagation
    #[serde(skip)]
    last_activations: Vec<Array1<f32>>,
    #[serde(skip)]
    last_input: Option<Array1<f32>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Layer {
    weights: Array2<f32>,
    biases: Array1<f32>,
    activation: ActivationFunction,
}

impl NeuralBrain {
    pub fn new(architecture: NeuralArchitecture) -> Result<Self> {
        let mut layers = Vec::new();
        let mut rng = rand::thread_rng();

        // Input size is fixed based on SensorData flattening
        let mut prev_size = 64; 

        for (_idx, layer_gene) in architecture.layers.iter().enumerate() {
            let current_size = layer_gene.size;
            
            // He initialization for ReLU, Xavier for others
            let init_scale = match layer_gene.activation {
                ActivationFunction::ReLU | ActivationFunction::GELU => {
                    (2.0 / prev_size as f32).sqrt()
                },
                _ => {
                    (1.0 / prev_size as f32).sqrt()
                }
            };
            
            let normal = Normal::new(0.0, init_scale)
                .map_err(|e| ApexError::GeneticError(e.to_string()))?;
            
            let weights_data: Vec<f32> = (0..prev_size * current_size)
                .map(|_| normal.sample(&mut rng))
                .collect();
            
            let weights = Array2::from_shape_vec((current_size, prev_size), weights_data)
                .map_err(|e| ApexError::GeneticError(format!("Weight shape error: {}", e)))?;
                
            // Initialize biases to small positive values for ReLU (dead neuron prevention)
            let biases_data: Vec<f32> = (0..current_size)
                .map(|_| match layer_gene.activation {
                    ActivationFunction::ReLU => 0.01,
                    _ => 0.0,
                })
                .collect();
                
            let biases = Array1::from_vec(biases_data);

            layers.push(Layer {
                weights,
                biases,
                activation: layer_gene.activation.clone(),
            });

            prev_size = current_size;
        }

        Ok(Self {
            architecture,
            layers,
            learning_rate: 0.001, // Default learning rate
            last_activations: Vec::new(),
            last_input: None,
        })
    }

    fn activate(x: &Array1<f32>, func: &ActivationFunction) -> Array1<f32> {
        x.mapv(|v| match func {
            ActivationFunction::ReLU => v.max(0.0),
            ActivationFunction::Tanh => v.tanh(),
            ActivationFunction::Sigmoid => 1.0 / (1.0 + (-v).exp()),
            ActivationFunction::Linear => v,
            ActivationFunction::GELU => 0.5 * v * (1.0 + (0.797885 * (v + 0.044715 * v.powi(3))).tanh()),
        })
    }

    fn forward(&self, input: &Array1<f32>) -> Result<Array1<f32>> {
        let mut current = input.clone();

        for (i, layer) in self.layers.iter().enumerate() {
            // Linear transformation: Wx + b
            let z = layer.weights.dot(&current) + &layer.biases;
            
            // Activation
            current = Self::activate(&z, &layer.activation);
            
            // Safety check for NaNs
            if current.iter().any(|&x| x.is_nan()) {
                return Err(ApexError::CognitiveError(format!("NaN detected in layer {}", i)));
            }
        }

        Ok(current)
    }
    
    fn forward_with_cache(&mut self, input: &Array1<f32>) -> Result<Array1<f32>> {
        self.last_activations.clear();
        self.last_input = Some(input.clone());
        let mut current = input.clone();
        self.last_activations.push(current.clone());

        for (i, layer) in self.layers.iter().enumerate() {
            let z = layer.weights.dot(&current) + &layer.biases;
            current = Self::activate(&z, &layer.activation);
            self.last_activations.push(current.clone());
            
            if current.iter().any(|&x| x.is_nan()) {
                return Err(ApexError::CognitiveError(format!("NaN detected in layer {}", i)));
            }
        }

        Ok(current)
    }
    
    fn activation_derivative(x: f32, func: &ActivationFunction) -> f32 {
        match func {
            ActivationFunction::ReLU => if x > 0.0 { 1.0 } else { 0.0 },
            ActivationFunction::Tanh => {
                let t = x.tanh();
                1.0 - t * t
            },
            ActivationFunction::Sigmoid => {
                let s = 1.0 / (1.0 + (-x).exp());
                s * (1.0 - s)
            },
            ActivationFunction::Linear => 1.0,
            ActivationFunction::GELU => {
                // Approximate GELU derivative
                let cdf = 0.5 * (1.0 + (0.797885 * x).tanh());
                let pdf = 0.797885 * (1.0 - (0.797885 * x).tanh().powi(2));
                cdf + x * pdf
            },
        }
    }
    
    fn backpropagate(&mut self, target_output: &Array1<f32>, actual_output: &Array1<f32>) -> Result<()> {
        if self.last_activations.is_empty() {
            return Ok(()); // No forward pass cached, skip training
        }
        
        // Compute output error: (actual - target)
        let mut delta = actual_output - target_output;
        
        // Backpropagate through layers in reverse
        for i in (0..self.layers.len()).rev() {
            let activation_input = self.last_activations[i].clone(); // Input to this layer
            let activation_output = self.last_activations[i + 1].clone(); // Output of this layer
            let activation_fn = self.layers[i].activation.clone();
            
            // Compute gradient with respect to pre-activation
            let grad = delta.iter().zip(activation_output.iter())
                .map(|(d, a)| d * Self::activation_derivative(*a, &activation_fn))
                .collect::<Vec<f32>>();
            let grad_array = Array1::from_vec(grad);
            
            // Compute weight gradients: outer product of grad and input
            let weight_grad = grad_array.clone().insert_axis(ndarray::Axis(1))
                .dot(&activation_input.insert_axis(ndarray::Axis(0)));
            
            // Clone weights before mutating for delta computation
            let weights_clone = self.layers[i].weights.clone();
            
            // Update weights and biases
            let layer_mut = &mut self.layers[i];
            layer_mut.weights = &layer_mut.weights - &(&weight_grad * self.learning_rate);
            layer_mut.biases = &layer_mut.biases - &(&grad_array * self.learning_rate);
            
            // Propagate error to previous layer using cloned weights
            delta = weights_clone.t().dot(&grad_array);
        }
        
        Ok(())
    }
    
    fn flatten_sensors(sensors: &SensorData) -> Array1<f32> {
        // Contract: Must produce exactly 64 floats.
        let mut input = Vec::with_capacity(64);
        
        // 1. Visual Input (Take first 32 or pad)
        let visual_len = sensors.visual_input.len().min(32);
        input.extend_from_slice(&sensors.visual_input[..visual_len]);
        input.resize(32, 0.0);
        
        // 2. Internal State (2 floats)
        input.push(sensors.energy_level);
        input.push(sensors.health_level);
        
        // 3. Signals (Take first 5 signals, strength only -> 5 floats)
        for i in 0..5 {
            if let Some(sig) = sensors.signals.get(i) {
                input.push(sig.strength);
            } else {
                input.push(0.0);
            }
        }
        
        // 4. Gradients (Take first 5 values -> 5 floats)
        let mut gradient_vals: Vec<f32> = sensors.gradients.values().cloned().collect();
        gradient_vals.resize(5, 0.0);
        input.extend(gradient_vals);
        
        // 5. Memory Attention (Take first 10 -> 10 floats)
        // (Assuming we pass memory in, but here we just pad for now as this function is static)
        // We need to access memory in think(), so we'll handle it there.
        // For now, pad the rest to 64.
        input.resize(64, 0.0);
        
        Array1::from_vec(input)
    }
}

impl CognitiveCore for NeuralBrain {
    fn think(&mut self, sensors: &SensorData, memory: &mut WorkingMemory) -> Result<Decision> {
        // 1. Preprocess inputs
        let mut input_vec = Self::flatten_sensors(sensors);
        
        // Inject memory attention into the last 20 slots (overwriting padding)
        let mem_len = memory.attention_buffer.len().min(20);
        for i in 0..mem_len {
            if 44 + i < input_vec.len() {
                input_vec[44 + i] = memory.attention_buffer[i];
            }
        }

        // 2. Forward pass WITH CACHING for training
        let output = self.forward_with_cache(&input_vec)?;

        // 3. Interpret outputs
        // We expect at least 6 outputs:
        // 0: Move X (-1 to 1)
        // 1: Move Y (-1 to 1)
        // 2: Action Prob (Sigmoid -> 0 to 1)
        // 3: Action Type Selector (Linear -> mapped to enum)
        // 4: Focus X
        // 5: Focus Y
        // 6..N: Memory Write
        
        if output.len() < 6 {
            return Err(ApexError::CognitiveError("Network output too small".to_string()));
        }

        let move_x = output[0].clamp(-1.0, 1.0);
        let move_y = output[1].clamp(-1.0, 1.0);
        
        let action_prob = output[2].clamp(0.0, 1.0);
        let action_selector = output[3];
        
        let action = if action_prob > 0.5 {
            // Map continuous value to discrete enum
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

        // Update memory buffer from output
        if output.len() > 6 {
            let mem_out = output.slice(ndarray::s![6..]);
            memory.attention_buffer = mem_out.to_vec();
        }

        Ok(Decision {
            movement: (move_x, move_y),
            action,
            communication: None, // TODO: Add communication output head
            focus_point: (output[4], output[5]),
        })
    }

    fn learn(&mut self, experience: &Experience) {
        // Reinforcement learning via policy gradient
        // We use the reward signal to create a target output that reinforces successful actions
        
        if self.last_activations.is_empty() || self.last_input.is_none() {
            return; // No cached forward pass
        }
        
        let reward = experience.outcome.raw_reward;
        
        // Only learn from significant experiences
        if reward.abs() < 0.01 {
            return;
        }
        
        // Create target output based on reward
        // If reward > 0, we want to reinforce the action we took
        // If reward < 0, we want to discourage it
        let last_output = self.last_activations.last().unwrap().clone();
        let mut target = last_output.clone();
        
        // Adjust target based on the action taken and reward
        match &experience.decision_taken.action {
            ActionType::Attack => {
                // If attack was good, increase action selector toward attack range
                if reward > 0.0 {
                    target[2] = (target[2] + 0.1).min(1.0); // Increase action probability
                    target[3] = (target[3] + 0.2).min(1.0); // Push toward attack
                }
            },
            ActionType::Consume => {
                if reward > 0.0 {
                    target[2] = (target[2] + 0.1).min(1.0);
                    target[3] = (target[3] * 0.9).clamp(-1.0, 1.0); // Keep in consume range
                }
            },
            ActionType::Reproduce => {
                if reward > 0.0 {
                    target[2] = (target[2] + 0.1).min(1.0);
                    target[3] = (target[3] - 0.3).max(-1.0); // Push toward reproduce
                }
            },
            ActionType::Idle => {
                // If idling was bad, encourage action
                if reward < 0.0 {
                    target[2] = (target[2] + 0.1).min(1.0);
                }
            },
            _ => {}
        }
        
        // Scale target adjustment by reward magnitude
        let reward_scale = reward.abs().min(1.0);
        for i in 0..target.len() {
            target[i] = last_output[i] + (target[i] - last_output[i]) * reward_scale;
        }
        
        // Backpropagate to update weights
        if let Err(e) = self.backpropagate(&target, &last_output) {
            tracing::debug!("Backpropagation error: {}", e);
        }
    }

    fn serialize_state(&self) -> Result<Vec<u8>> {
        bincode::serialize(self).map_err(|e| ApexError::SerializationError(e.to_string()))
    }

    fn load_state(&mut self, data: &[u8]) -> Result<()> {
        let state: NeuralBrain = bincode::deserialize(data)
            .map_err(|e| ApexError::SerializationError(e.to_string()))?;
        self.architecture = state.architecture;
        self.layers = state.layers;
        Ok(())
    }

    fn complexity(&self) -> f64 {
        self.layers.iter().map(|l| l.weights.len() as f64).sum()
    }

    fn brain_type(&self) -> String {
        "neural".to_string()
    }
}
