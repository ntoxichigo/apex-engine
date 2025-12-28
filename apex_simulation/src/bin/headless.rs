/// HEADLESS MODE - No GUI, maximum performance
/// Run with: cargo run --bin headless --release
use apex_simulation::simulation::Simulation;
use apex_simulation::config::SimulationConfig;
use std::time::{Instant, Duration};

fn main() {
    // Setup logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    println!("🚀 PROJECT APEX - HEADLESS MODE");
    println!("================================================");
    println!("Running WITHOUT GUI for maximum performance");
    println!("Press Ctrl+C to stop\n");

    let mut config = SimulationConfig::default();
    config.max_population = 1000;
    config.initial_population = 100;
    
    let mut sim = Simulation::new(config);
    
    match sim.initialize() {
        Ok(_) => {
            println!("✅ Simulation initialized with {} agents\n", sim.environment.agents.len());
        },
        Err(e) => {
            eprintln!("❌ Initialization failed: {}", e);
            return;
        }
    }

    let mut tick_times = Vec::new();
    let mut last_report = Instant::now();
    let report_interval = Duration::from_secs(5);
    
    loop {
        let tick_start = Instant::now();
        
        match sim.step() {
            Ok(_) => {
                let tick_duration = tick_start.elapsed();
                tick_times.push(tick_duration);
                
                // Report every 5 seconds
                if last_report.elapsed() >= report_interval {
                    let avg_tick_ms = tick_times.iter().sum::<Duration>().as_millis() as f64 / tick_times.len() as f64;
                    let tps = 1000.0 / avg_tick_ms; // Ticks per second
                    
                    let carnivores = sim.environment.agents.values().filter(|a| a.is_carnivore).count();
                    let herbivores = sim.environment.agents.len() - carnivores;
                    
                    let avg_gen = sim.environment.agents.values()
                        .map(|a| a.generation as f64)
                        .sum::<f64>() / sim.environment.agents.len().max(1) as f64;
                    
                    println!("\n📊 PERFORMANCE REPORT (Tick {})", sim.tick_count);
                    println!("   Population: {} ({} 🦁 / {} 🌿)", 
                        sim.environment.agents.len(), carnivores, herbivores);
                    println!("   Resources: {}", sim.environment.resources.len());
                    println!("   Avg Generation: {:.1}", avg_gen);
                    println!("   Tick Time: {:.2}ms (avg over {} ticks)", avg_tick_ms, tick_times.len());
                    println!("   TPS (Ticks/sec): {:.1}", tps);
                    println!("   Estimated time for 1000 ticks: {:.1} seconds\n", 1000.0 / tps);
                    
                    tick_times.clear();
                    last_report = Instant::now();
                }
                
                // Auto-save every 1000 ticks
                if sim.tick_count % 1000 == 0 && sim.tick_count > 0 {
                    let filename = format!("headless_save_tick_{}.bin", sim.tick_count);
                    if let Err(e) = sim.save_to_file(&filename) {
                        eprintln!("⚠️  Auto-save failed: {}", e);
                    } else {
                        println!("💾 Auto-saved to {}", filename);
                    }
                }
                
                // Check for extinction
                if sim.environment.agents.is_empty() {
                    println!("\n💀 EXTINCTION! All agents died at tick {}", sim.tick_count);
                    break;
                }
            },
            Err(e) => {
                eprintln!("❌ Simulation error: {}", e);
                break;
            }
        }
    }
    
    println!("\n🏁 Simulation ended at tick {}", sim.tick_count);
    
    // Final save
    if let Err(e) = sim.save_to_file("headless_final.bin") {
        eprintln!("⚠️  Final save failed: {}", e);
    } else {
        println!("💾 Final state saved to headless_final.bin");
    }
}
