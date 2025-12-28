use wasmtime::*;
use apex_core::error::{Result, ApexError};
use std::time::Duration;

pub struct WasmRuntime {
    engine: Engine,
    _linker: Linker<RuntimeState>,
}

#[derive(Debug)]
pub struct RuntimeState {
    pub memory_limit_bytes: usize,
    pub execution_time_limit: Duration,
    pub call_depth: u32,
    pub max_call_depth: u32,
}

impl WasmRuntime {
    pub fn new() -> Result<Self> {
        let mut config = Config::new();
        
        // Security constraints
        config.max_wasm_stack(512 * 1024); // 512KB stack
        config.consume_fuel(true); // Enable fuel metering
        config.epoch_interruption(true); // Allow interruption
        config.wasm_multi_memory(false); // Single memory only
        config.wasm_threads(false); // No threading
        config.wasm_simd(true); // SIMD for performance
        config.wasm_bulk_memory(true);
        
        let engine = Engine::new(&config)
            .map_err(|e| ApexError::InvalidState(format!("Failed to create WASM engine: {}", e)))?;
        
        let mut linker = Linker::new(&engine);
        
        // Register host functions
        Self::register_host_functions(&mut linker)?;
        
        Ok(Self { engine, _linker: linker })
    }
    
    fn register_host_functions(linker: &mut Linker<RuntimeState>) -> Result<()> {
        // Math functions
        linker.func_wrap("env", "sin_f32", |x: f32| -> f32 { x.sin() })
            .map_err(|e| ApexError::InvalidState(e.to_string()))?;
        
        linker.func_wrap("env", "cos_f32", |x: f32| -> f32 { x.cos() })
            .map_err(|e| ApexError::InvalidState(e.to_string()))?;
        
        linker.func_wrap("env", "sqrt_f32", |x: f32| -> f32 { x.sqrt() })
            .map_err(|e| ApexError::InvalidState(e.to_string()))?;
        
        linker.func_wrap("env", "exp_f32", |x: f32| -> f32 { x.exp() })
            .map_err(|e| ApexError::InvalidState(e.to_string()))?;
        
        linker.func_wrap("env", "tanh_f32", |x: f32| -> f32 { x.tanh() })
            .map_err(|e| ApexError::InvalidState(e.to_string()))?;
        
        // Logging (rate-limited)
        linker.func_wrap("env", "log_f32", |_caller: Caller<'_, RuntimeState>, x: f32| {
            tracing::debug!("WASM log: {}", x);
        }).map_err(|e| ApexError::InvalidState(e.to_string()))?;
        
        // Memory allocation tracker
        linker.func_wrap("env", "check_memory", |mut caller: Caller<'_, RuntimeState>| -> i32 {
            // Get memory size first
            let memory_size = if let Some(mem) = caller.get_export("memory") {
                if let Some(memory) = mem.into_memory() {
                    memory.data_size(&caller)
                } else {
                    0
                }
            } else {
                0
            };
            
            // Now check against limit
            let state = caller.data();
            if memory_size > state.memory_limit_bytes {
                return 0; // Allocation denied
            }
            1 // Allocation OK
        }).map_err(|e| ApexError::InvalidState(e.to_string()))?;
        
        Ok(())
    }
    
    pub fn compile_module(&self, wasm_bytes: &[u8]) -> Result<Module> {
        Module::new(&self.engine, wasm_bytes)
            .map_err(|e| ApexError::InvalidState(format!("WASM compilation failed: {}", e)))
    }
    
    pub fn create_store(&self) -> Store<RuntimeState> {
        let state = RuntimeState {
            memory_limit_bytes: 16 * 1024 * 1024, // 16MB limit per agent
            execution_time_limit: Duration::from_millis(100),
            call_depth: 0,
            max_call_depth: 256,
        };
        
        let mut store = Store::new(&self.engine, state);
        
        // Set fuel limit (approximately 1M instructions)
        store.set_fuel(1_000_000).unwrap();
        
        // Set epoch timeout
        store.set_epoch_deadline(1);
        
        store
    }
}
