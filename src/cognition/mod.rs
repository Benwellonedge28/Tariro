//! Tariro Cognition - The Mind Architecture
//!
//! This module implements the core cognitive architecture of Tariro AGI,
//! including consciousness, working memory, world model, and motivation.

pub mod cognition_engine;
pub mod consciousness;
pub mod motivation;
pub mod working_memory;
pub mod world_model;

#[cfg(test)]
mod tests;

pub use cognition_engine::CognitionEngine;
pub use consciousness::Consciousness;
pub use motivation::MotivationSystem;
pub use working_memory::WorkingMemory;
pub use world_model::WorldModel;
pub mod awareness;
pub mod counterfactual_reasoning;
pub mod deep_language_understanding;
pub mod emotional_architecture;
pub mod intrinsic_motivation;
pub mod memory;
pub mod meta_cognition;
pub mod neural_symbolic_integration;
pub mod perceptual_processing;
pub mod theory_of_mind;
pub mod world_simulation;
