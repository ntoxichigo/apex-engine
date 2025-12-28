use apex_simulation::config::SimulationConfig;
use apex_simulation::simulation::Simulation;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // 1. Initialize Logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("setting default subscriber failed");

    info!("Starting Project Apex Simulation Engine...");

    // 2. Load Configuration
    // In a real app, this would load from a file or env vars
    let config = SimulationConfig::default();
    info!("Configuration loaded: {:?}", config);

    // 3. Initialize Simulation
    let mut sim = Simulation::new(config);
    sim.initialize()?;

    // 4. Run Loop
    info!("Entering main simulation loop. Press Ctrl+C to stop.");
    
    tokio::select! {
        _ = sim.run() => {
            info!("Simulation finished.");
        }
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received.");
        }
    }

    Ok(())
}
