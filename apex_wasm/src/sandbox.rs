use apex_core::cognitive::{CognitiveCore, SensorData, WorkingMemory, Decision, Experience, ActionType};
use apex_core::error::{Result, ApexError};
use crate::runtime::{WasmRuntime, RuntimeState};
use wasmtime::*;

pub struct WasmSandbox {
    runtime: WasmRuntime,
    module: Module,
    _instance_count: u64,
}

impl WasmSandbox {
    pub fn new(wasm_bytes: &[u8]) -> Result<Self> {
        let runtime = WasmRuntime::new()?;
        let module = runtime.compile_module(wasm_bytes)?;
        
        Ok(Self {
            runtime,
            module,
            _instance_count: 0,
        })
    }
    
    pub fn create_brain(&self) -> Result<WasmBrain> {
        let store = self.runtime.create_store();
        
        Ok(WasmBrain {
            module: self.module.clone(),
            store,
            instance: None,
        })
    }
}

#[derive(Debug)]
pub struct WasmBrain {
    module: Module,
    store: Store<RuntimeState>,
    instance: Option<Instance>,
}

impl WasmBrain {
    fn ensure_instance(&mut self) -> Result<()> {
        if self.instance.is_none() {
            let linker = Linker::new(self.store.engine());
            let instance = linker.instantiate(&mut self.store, &self.module)
                .map_err(|e| ApexError::InvalidState(format!("Failed to instantiate: {}", e)))?;
            self.instance = Some(instance);
        }
        Ok(())
    }
    
    fn serialize_sensors(&self, sensors: &SensorData) -> Vec<f32> {
        let mut data = Vec::with_capacity(64);
        data.extend(&sensors.visual_input);
        data.resize(32, 0.0);
        data.push(sensors.energy_level);
        data.push(sensors.health_level);
        
        for i in 0..5 {
            data.push(sensors.signals.get(i).map(|s| s.strength).unwrap_or(0.0));
        }
        
        let gradients: Vec<f32> = sensors.gradients.values().cloned().collect();
        data.extend(gradients.iter().take(5));
        data.resize(64, 0.0);
        
        data
    }
    
    fn write_to_wasm_memory(&mut self, data: &[f32]) -> Result<(i32, i32)> {
        self.ensure_instance()?;
        
        let instance = self.instance.as_ref().unwrap();
        let memory = instance.get_memory(&mut self.store, "memory")
            .ok_or_else(|| ApexError::InvalidState("No memory export".to_string()))?;
        
        let offset = 0;
        let _byte_len = data.len() * 4;
        
        // Convert f32 slice to bytes
        let bytes: Vec<u8> = data.iter()
            .flat_map(|f| f.to_le_bytes())
            .collect();
        
        memory.write(&mut self.store, offset, &bytes)
            .map_err(|e| ApexError::InvalidState(format!("Memory write failed: {}", e)))?;
        
        Ok((offset as i32, data.len() as i32))
    }
    
    fn read_from_wasm_memory(&mut self, offset: i32, count: i32) -> Result<Vec<f32>> {
        self.ensure_instance()?;
        
        let instance = self.instance.as_ref().unwrap();
        let memory = instance.get_memory(&mut self.store, "memory")
            .ok_or_else(|| ApexError::InvalidState("No memory export".to_string()))?;
        
        let byte_len = (count * 4) as usize;
        let mut bytes = vec![0u8; byte_len];
        
        memory.read(&self.store, offset as usize, &mut bytes)
            .map_err(|e| ApexError::InvalidState(format!("Memory read failed: {}", e)))?;
        
        let floats = bytes.chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect();
        
        Ok(floats)
    }
}

impl CognitiveCore for WasmBrain {
    fn think(&mut self, sensors: &SensorData, _memory: &mut WorkingMemory) -> Result<Decision> {
        // Reset fuel for this execution
        self.store.set_fuel(1_000_000)
            .map_err(|e| ApexError::CognitiveError(e.to_string()))?;
        
        // Serialize input
        let input_data = self.serialize_sensors(sensors);
        let (input_ptr, input_len) = self.write_to_wasm_memory(&input_data)?;
        
        // Call think function
        self.ensure_instance()?;
        
        let instance = self.instance.as_ref().unwrap();
        let think_func = instance.get_typed_func::<(i32, i32), i32>(&mut self.store, "think")
            .map_err(|e| ApexError::CognitiveError(format!("No think export: {}", e)))?;
        
        let output_ptr = think_func.call(&mut self.store, (input_ptr, input_len))
            .map_err(|e| ApexError::CognitiveError(format!("WASM execution failed: {}", e)))?;
        
        // Read output (expect 6 floats minimum)
        let output = self.read_from_wasm_memory(output_ptr, 6)?;
        
        if output.len() < 6 {
            return Err(ApexError::CognitiveError("Insufficient output".to_string()));
        }
        
        let move_x = output[0].clamp(-1.0, 1.0);
        let move_y = output[1].clamp(-1.0, 1.0);
        let action_prob = output[2];
        let action_selector = output[3];
        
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
        
        Ok(Decision {
            movement: (move_x, move_y),
            action,
            communication: None,
            focus_point: (output[4], output[5]),
        })
    }
    
    fn learn(&mut self, experience: &Experience) {
        // Call learn function if exported
        if self.ensure_instance().is_ok() {
            let instance = self.instance.as_ref().unwrap();
            if let Ok(learn_func) = instance.get_typed_func::<f32, ()>(&mut self.store, "learn") {
                let _ = learn_func.call(&mut self.store, experience.outcome.raw_reward);
            }
        }
    }
    
    fn serialize_state(&self) -> Result<Vec<u8>> {
        // Serialize module + memory snapshot
        Ok(self.module.serialize().map_err(|e| ApexError::SerializationError(e.to_string()))?)
    }
    
    fn load_state(&mut self, data: &[u8]) -> Result<()> {
        // Deserialize module
        unsafe {
            self.module = Module::deserialize(self.store.engine(), data)
                .map_err(|e| ApexError::SerializationError(e.to_string()))?;
        }
        self.instance = None; // Force re-instantiation
        Ok(())
    }
    
    fn complexity(&self) -> f64 {
        // Measure by module size
        self.module.serialize().map(|b| b.len() as f64).unwrap_or(1000.0)
    }

    fn brain_type(&self) -> String {
        "wasm".to_string()
    }
}

// Example WASM module generator
pub fn generate_simple_brain_wasm() -> Vec<u8> {
    let wat = r#"
    (module
        (memory (export "memory") 1)
        
        (func (export "think") (param $input_ptr i32) (param $input_len i32) (result i32)
            (local $i i32)
            (local $sum f32)
            
            ;; Simple feedforward: sum inputs and apply tanh-like
            (loop $loop
                (local.set $sum
                    (f32.add
                        (local.get $sum)
                        (f32.load (i32.add (local.get $input_ptr) (i32.mul (local.get $i) (i32.const 4))))
                    )
                )
                (local.set $i (i32.add (local.get $i) (i32.const 1)))
                (br_if $loop (i32.lt_u (local.get $i) (local.get $input_len)))
            )
            
            ;; Normalize and write outputs
            (f32.store (i32.const 256) (f32.mul (local.get $sum) (f32.const 0.01)))
            (f32.store (i32.const 260) (f32.mul (local.get $sum) (f32.const 0.01)))
            (f32.store (i32.const 264) (f32.const 0.3))
            (f32.store (i32.const 268) (f32.const 0.0))
            (f32.store (i32.const 272) (f32.const 0.0))
            (f32.store (i32.const 276) (f32.const 0.0))
            
            (i32.const 256)
        )
        
        (func (export "learn") (param $reward f32)
            ;; Placeholder for learning
        )
    )
    "#;
    
    wat::parse_str(wat).expect("Failed to parse WAT")
}
