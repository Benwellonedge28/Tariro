//! Public path guardrail.
//!
//! The restructure moves files around inside `src/`. Rust resolves a module
//! declaration to `foo.rs` or `foo/mod.rs`, so most moves are
//! path-preserving by construction -- but only if somebody checks. This test
//! pins the public module paths of every cluster: if a move silently renames
//! one, it fails here instead of downstream.

use std::sync::{Arc, RwLock};

/// The compiler front ends, the AST and the IR.
#[test]
fn compiler_paths_are_stable() {
    let _ = tariro::tumc_compiler::frontend::Program::default();
    let _ = tariro::tumc_compiler::ast::Program::default();
    let _ = tariro::tumc_compiler::ir::ValueId(0);

    let tokens = tariro::tumc_compiler::lexer::Lexer::new("fn main() {}")
        .tokenize()
        .expect("the lexer should tokenize");
    let _ = tariro::tumc_compiler::parser::Parser::new(tokens);
}

/// The knowledge layer.
#[test]
fn knowledge_paths_are_stable() {
    let _ = tariro::knowledge::knowledge_graph::KnowledgeGraph::new();
    let _ = tariro::knowledge::mind::TariroMind::new();

    let kb = Arc::new(RwLock::new(
        tariro::knowledge::knowledge_graph::KnowledgeGraph::new(),
    ));
    let _ = tariro::knowledge::reasoning::ReasoningEngine::new(kb.clone());
    let _ = tariro::knowledge::logic::LogicEngine::new(kb.clone());
    let _ = tariro::knowledge::causal::CausalReasoningEngine::new(kb.clone());
    let _ = tariro::knowledge::commonsense::CommonSenseEngine::new(kb);
}

/// The cognition layer.
#[test]
fn cognition_paths_are_stable() {
    let _ = tariro::cognition::world_model::WorldModel::new();
    let _ = tariro::cognition::working_memory::WorkingMemory::new();
    let _ = tariro::cognition::motivation::MotivationSystem::new();
    let _ = tariro::cognition::consciousness::Consciousness::new();
    let _ = tariro::cognition::cognition_engine::CognitionEngine::new();
}

/// The memory modules, at the crate root and under cognition.
#[test]
fn memory_paths_are_stable() {
    let _: Option<&tariro::working_memory::WorkingMemoryItem> = None;
    let _ = tariro::episodic_memory::EpisodicMemoryStore::new();
    let _ = tariro::semantic_memory::SemanticMemoryStore::new();
    let _ = tariro::memory::MemorySystem::new();
    let _ = tariro::unified_memory::UnifiedMemory::default();
}

/// The autonomy and agency layer.
#[test]
fn agency_paths_are_stable() {
    use tariro::autonomy::policy_engine::AutonomyPolicyEngineTrait;

    let _ = tariro::autonomy::AutonomyLevel::FullAuto;

    let config = tariro::config::AGIConfig::default();
    let logger = tariro::telemetry::TelemetryLogger::new(10);
    let db = Arc::new(tariro::database::DatabaseService::new_in_memory());

    let engine = tariro::autonomy::policy_engine::AutonomyPolicyEngine::new(
        config.clone(),
        logger.clone(),
        db,
    );
    let _ = tariro::autonomy::governance::GovernanceService::new(config, logger, engine);
}

/// The scaling layer.
#[test]
fn scaling_paths_are_stable() {
    let _ = tariro::scaling::FederatedProtocol::default();
    let _ = tariro::scaling::CapabilityProfile::default();
    let _ = tariro::scaling::TieredMemory::default();
}

/// The infrastructure layer.
#[test]
fn infrastructure_paths_are_stable() {
    let _ = tariro::config::AGIConfig::default();
    let _ = tariro::event_bus::EventBus::new(16);
    let _ = tariro::telemetry::TelemetryLogger::new(10);
    let _ = tariro::database::DatabaseService::new_in_memory();
    let _ = tariro::quantum_security::QuantumSecurityManager::new();
}

/// The unified engine registry, whose duplicate was consolidated in phase 1.
#[test]
fn unified_paths_are_stable() {
    let _ = tariro::unified::EngineRegistry::new();
    let _ =
        tariro::unified::TariroUnifiedOrchestrator::new(tariro::unified::UnifiedConfig::default());
}

/// The crate root itself.
#[test]
fn crate_root_paths_are_stable() {
    let _ = tariro::AGIConfig::default();
    let _ = tariro::TariroAGI::new();
    let _ = tariro::generate_id();
    let _ = tariro::prelude::Utc::now();
    let _: tariro::TariroError = tariro::TariroError::Runtime("test".to_string());
}
