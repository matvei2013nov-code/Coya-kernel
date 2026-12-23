//! Система capabilities

mod manager;
mod token;

pub use manager::CapabilityManager;
pub use token::{Capability, CapabilityId, Permissions, ResourceType};