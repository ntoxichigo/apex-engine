pub mod central;
pub mod peripheral;
pub mod signals;

pub use central::{CentralNervousSystem, ExecutiveCommand};
pub use peripheral::{PeripheralNervousSystem, AutonomicResponse};
pub use signals::{NeuralSignal, SignalPriority};
