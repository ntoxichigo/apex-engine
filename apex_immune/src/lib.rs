pub mod detector;
pub mod patterns;
pub mod quarantine;

pub use detector::{ThreatDetector, ThreatLevel, Threat};
pub use patterns::{PatternMatcher, BehaviorPattern};
pub use quarantine::{QuarantineSystem, QuarantineReason};
