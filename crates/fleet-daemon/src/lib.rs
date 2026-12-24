//! fleet-daemon's contract library: the daemon's bus integration
//! (health signals as eventbus events). The binary (main.rs) owns the
//! clock and IO; the signal envelope contract lives in fleet-kit
//! (`fleet_kit::HealthSignal`) and is re-exported here for the
//! daemon's consumers.
#![forbid(unsafe_code)]

extern crate alloc;

pub mod fleet_bus;

pub use fleet_bus::{health_topic, HealthSignalEvent};
pub use fleet_kit::HealthSignal;
