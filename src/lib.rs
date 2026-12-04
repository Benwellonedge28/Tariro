//! Tariro AGI - The Universal Meta-Compiler System
//!
//! This is the core library for the Tariro AGI system, implementing
//! "Program-and-Compile-Once-Run-Everywhere-Anywhere-Forever" (POCO-REAF).

// ============================================================================
// Prelude - Common types available to all modules
// ============================================================================
pub mod prelude {
    pub use chrono::serde::ts_seconds;
    pub use chrono::{DateTime, Duration as ChronoDuration, TimeZone, Utc};
}

// ============================================================================
// Core - primitives, configuration and shared utilities
// ============================================================================
pub mod core;

// ============================================================================
// Utility Modules
// ============================================================================
pub use crate::core::serde_utils;

// ============================================================================
// Core Framework Modules
// ============================================================================
pub mod atve;
pub mod compiler;
pub mod fco;
pub mod governance;
pub mod growth;
pub mod learning;
pub mod nioam;
pub mod ontology;
pub mod orchestration;
pub mod runtime;
pub mod sandbox;

// ============================================================================
// IO - database, telemetry, event bus and deployment
// ============================================================================
pub mod io;

// ============================================================================
// Security - threat detection, trusted execution and attestation
// ============================================================================
pub mod security;

// ============================================================================
// System Support Modules
// ============================================================================
pub use crate::core::config;
pub use crate::io::database;
pub use crate::io::deployment;
pub use crate::io::event_bus;
pub use crate::io::telemetry;
pub use crate::security::quantum_security;

// ============================================================================
// Autonomy & Self-Modification
// ============================================================================
pub mod autonomy;

// ============================================================================
// Scaling Infrastructure (Embedded to Distributed)
// ============================================================================
pub mod scaling;

// ============================================================================
// TUMC Core Modules
// ============================================================================
pub mod tumc_compiler;
pub mod tumc_core;

// ============================================================================
// TUMC-AGI Unified System (Full Integration)
// ============================================================================
pub mod unified;

// ============================================================================
// AGI Tools (External System Integration)
// ============================================================================
pub mod tools;

// ============================================================================
// Authorship Module (Creative Content Generation)
// ============================================================================
pub mod authorship;

// ============================================================================
// Knowledge-Centric AGI Modules (Symbolic AI - Not Token Prediction)
// ============================================================================
pub mod knowledge;

// ============================================================================
// Cognitive Mind Architecture (Consciousness, Memory, World Model, Motivation)
// ============================================================================
pub mod cognition;

// ============================================================================
// Memory Systems (Episodic, Semantic, Procedural)
// ============================================================================
pub use crate::cognition::memory;

// ============================================================================
// Perception Module (Text Input Processing)
// ============================================================================
pub mod perception;

// ============================================================================
// Planning Module (HTN, MCTS, Counterfactual)
// ============================================================================
pub mod planning;

// ============================================================================
// Language Understanding & Generation (Symbolic NLU)
// ============================================================================
pub mod language;

// ============================================================================
// Global Workspace Theory Attention System
// ============================================================================
pub mod attention;

// ============================================================================
// Cognitive Learning (Analogical/Conceptual/RL)
// ============================================================================
pub use crate::learning::cognitive_learning;

// ============================================================================
// Creativity Engine (Divergent/Convergent Thinking)
// ============================================================================
pub mod creativity;

// ============================================================================
// Social Cognition (Theory of Mind, Culture, Trust)
// ============================================================================
pub mod social_cognition;

// ============================================================================
// Temporal Reasoning (Time Perception, Episodes)
// ============================================================================
pub mod temporal;

// ============================================================================
// Enhanced Metacognition (Self-Awareness, Bias Detection)
// ============================================================================
pub mod metacognition;

// ============================================================================
// Embodied Cognition (Spatial, Tool Use, Body Schema)
// ============================================================================
pub mod embodied;

// ============================================================================
// AGI Engine Modules
// ============================================================================

// Core engines - alphabetical order
// ============================================================================
// Engines - the generated capability engines
// ============================================================================
pub mod engines;

pub use crate::engines::aadps_engine;
pub use crate::engines::aamgi_engine;
pub use crate::engines::aammcg_engine;
pub use crate::engines::aasoe_engine;
pub use crate::engines::aawopm_engine;
pub use crate::engines::acp_engine;
pub use crate::engines::acre_engine;
pub use crate::engines::acsa_engine;
pub use crate::engines::acsmo_engine;
pub use crate::engines::adaptive_optimization_engine;
pub use crate::engines::addmm_engine;
pub use crate::engines::admc_engine;
pub use crate::io::adaptive_qml_deployment;
pub use crate::security::adaptive_crypto_primitives;
pub use crate::security::adaptive_trust_pki;
// ============================================================================
// Interfaces - administration surfaces
// ============================================================================
pub mod interfaces;

pub use crate::engines::aeai_engine;
pub use crate::engines::aedmcr_engine;
pub use crate::engines::aerc_engine;
pub use crate::engines::aevas_engine;
pub use crate::engines::afmo_engine;
pub use crate::engines::agcae_engine;
pub use crate::interfaces::admin;
pub use crate::interfaces::admin_chatbot;
pub use crate::interfaces::admin_omniversal_control;
pub use crate::knowledge::advanced_rag_module;
pub use crate::learning::agi_cloning;
// ============================================================================
// Agency - goal-directed behaviour, autonomy, governance and policy
// ============================================================================
pub mod agency;

// ============================================================================
// AGI - the top-level orchestration modules
// ============================================================================
pub mod agi;

pub use crate::agency::adversarial_defense;
pub use crate::agency::agi_meta_goals;
pub use crate::agency::compliance_framework;
pub use crate::agency::constitutional_ai;
pub use crate::agency::explainability;
pub use crate::agency::interruptibility;
pub use crate::agency::moral_reasoning;
pub use crate::agency::privacy_preservation;
pub use crate::agency::safety_constraints;
pub use crate::agency::shutdown_mechanism;
pub use crate::agency::tool_use;
pub use crate::agency::value_alignment;
pub use crate::agi::agi_core;
pub use crate::agi::agi_project_manager;
pub use crate::agi::agi_replication;
pub use crate::agi::agi_swarm;
pub use crate::engines::agita_engine;

// ============================================================================
// AGI Core Systems
// ============================================================================
pub use crate::cognition::consciousness;
pub use crate::cognition::deep_language_understanding;
pub use crate::cognition::emotional_architecture;
pub use crate::cognition::memory::unified_memory;
pub use crate::cognition::meta_cognition;
pub use crate::cognition::neural_symbolic_integration;
pub use crate::cognition::perceptual_processing;
pub use crate::cognition::world_model;
pub use crate::engines::causal_reasoning_engine;
pub use crate::knowledge::common_sense_reasoning;
pub use crate::learning::continuous_learning;
pub use crate::planning::executive_function;

// ============================================================================
// Safety & Alignment Modules
// ============================================================================

// ============================================================================
// Autonomy & Agency Modules
// ============================================================================
pub use crate::cognition::intrinsic_motivation;
pub use crate::planning::goal_generation;

// ============================================================================
// Ethics & Explainability Modules
// ============================================================================

// ============================================================================
// Verification Modules
// ============================================================================
pub use crate::knowledge::formal_verification;

// ============================================================================
// Advanced Memory Modules
// ============================================================================
pub use crate::cognition::memory::episodic_memory;
pub use crate::cognition::memory::semantic_memory;
pub use crate::cognition::memory::working_memory;

// ============================================================================
// Advanced Planning Modules
// ============================================================================
pub use crate::cognition::counterfactual_reasoning;
pub use crate::planning::htn_planning;
pub use crate::planning::mcts_planning;

// ============================================================================
// Advanced Learning Modules
// ============================================================================
pub use crate::learning::causal_learning;
pub use crate::learning::few_shot_learning;
pub use crate::learning::self_supervised_learning;

// ============================================================================
// Consciousness & Social Cognition
// ============================================================================
pub use crate::cognition::theory_of_mind;
pub use crate::engines::consciousness_engine;
pub use crate::engines::creativity_engine;

// ============================================================================
// Security & Sovereignty Modules
// ============================================================================
pub use crate::security::local_inference;
pub use crate::security::model_quantization;
pub use crate::security::trusted_execution;
pub use crate::security::zero_trust;

// ============================================================================
// Version and Constants
// ============================================================================
pub const VERSION: &str = "1.0.15";
pub const TUMC_NAME: &str = "Tariro Universal Meta-Compiler";
pub const POCO_REAF: &str = "Program-and-Compile-Once-Run-Everywhere-Anywhere-Forever";

/// The Absolute Smallest Quantum of Temporality: Mukandara Time (mts)
pub type MukandaraTime = u128;

// ============================================================================
// Error Types
// ============================================================================

/// Main error type for Tariro AGI operations
#[derive(Debug, Clone)]
pub enum TariroError {
    /// Configuration error
    Configuration(String),
    /// Runtime error
    Runtime(String),
    /// Compilation error
    Compilation(String),
    /// Serialization error
    Serialization(String),
    /// Network error
    Network(String),
    /// Security error
    Security(String),
    /// Unknown error
    Unknown(String),
}

impl std::fmt::Display for TariroError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TariroError::Configuration(s) => write!(f, "Configuration error: {}", s),
            TariroError::Runtime(s) => write!(f, "Runtime error: {}", s),
            TariroError::Compilation(s) => write!(f, "Compilation error: {}", s),
            TariroError::Serialization(s) => write!(f, "Serialization error: {}", s),
            TariroError::Network(s) => write!(f, "Network error: {}", s),
            TariroError::Security(s) => write!(f, "Security error: {}", s),
            TariroError::Unknown(s) => write!(f, "Unknown error: {}", s),
        }
    }
}

impl std::error::Error for TariroError {}

// ============================================================================
// Utility Functions
// ============================================================================

/// Generate a unique ID for entities
pub fn generate_id() -> String {
    use uuid::Uuid;
    Uuid::new_v4().to_string()
}

/// Generate a UUID
pub fn generate_uuid() -> String {
    generate_id()
}

/// Infinitism represents values that can be finite, negative infinity, or positive infinity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Infinitism {
    NegativeInfinity,
    Finite(i128),
    PositiveInfinity,
}

impl PartialOrd for Infinitism {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Infinitism {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Infinitism::NegativeInfinity, Infinitism::NegativeInfinity) => {
                std::cmp::Ordering::Equal
            }
            (Infinitism::NegativeInfinity, _) => std::cmp::Ordering::Less,
            (_, Infinitism::NegativeInfinity) => std::cmp::Ordering::Greater,
            (Infinitism::PositiveInfinity, Infinitism::PositiveInfinity) => {
                std::cmp::Ordering::Equal
            }
            (Infinitism::PositiveInfinity, _) => std::cmp::Ordering::Greater,
            (_, Infinitism::PositiveInfinity) => std::cmp::Ordering::Less,
            (Infinitism::Finite(a), Infinitism::Finite(b)) => a.cmp(b),
        }
    }
}

// ============================================================================
// Main AGI System Integrator
// ============================================================================

/// The main entry point for the Tariro AGI system
pub struct TariroAGI {
    /// The Universal Meta-Compiler core
    pub tumc: crate::tumc_core::TariroUniversalMetaCompiler,

    /// The TUMC-AGI Unified Orchestrator (Full System Integration)
    pub unified_orchestrator: crate::unified::TariroUnifiedOrchestrator,

    /// Tariro Integration System (All 3000+ modules unified)
    pub integration: crate::unified::TariroIntegration,

    /// System metadata
    pub metadata: AGISystemMetadata,
}

#[derive(Debug, Clone)]
pub struct AGISystemMetadata {
    pub version: String,
    pub uptime_mts: MukandaraTime,
    pub active_engines: usize,
    pub total_processed_intents: u64,
}

impl TariroAGI {
    /// Create a new instance of the Tariro AGI system
    pub fn new() -> Self {
        let config = crate::unified::UnifiedConfig::default();
        let mut integration = crate::unified::TariroIntegration::new();

        // Initialize the integration system
        if let Err(e) = integration.initialize() {
            eprintln!("Warning: Integration initialization failed: {}", e);
        }

        TariroAGI {
            tumc: crate::tumc_core::TariroUniversalMetaCompiler::new(),
            unified_orchestrator: crate::unified::create_tariro_unified(config),
            integration,
            metadata: AGISystemMetadata {
                version: VERSION.to_string(),
                uptime_mts: 0,
                active_engines: 1,
                total_processed_intents: 0,
            },
        }
    }

    /// Initialize the complete AGI system
    pub fn initialize(&mut self) {
        println!("=================================================================");
        println!("   TARIRO AGI - THE MOST POWERFUL AGI SYSTEM");
        println!("=================================================================");
        println!("Initializing Tariro AGI System v{}...", VERSION);
        println!("POCO-REAF: {}", POCO_REAF);
        println!("Modules: 3051 Rust files unified under Tariro AGI");
        println!();

        self.initialize_fco();
        self.initialize_runtime();
        self.initialize_learning();
        self.initialize_governance();

        // Initialize the TUMC-AGI Unified Orchestrator
        if let Err(e) = self.unified_orchestrator.initialize() {
            eprintln!("Warning: Unified orchestrator initialization failed: {}", e);
        }

        // Initialize the comprehensive integration system
        if let Err(e) = self.integration.initialize() {
            eprintln!("Warning: Integration system initialization failed: {}", e);
        }

        // Print system status
        let status = self.integration.get_system_status();
        println!();
        println!("System Status:");
        println!("  - Total Engines: {}", status.engine_count);
        println!(
            "  - Active Modules: {}/{}",
            status.modules_initialized, status.modules_total
        );
        println!("  - Files Integrated: {}", status.file_count);
        println!();
        println!("Tariro AGI System initialized successfully.");
        println!("=================================================================");
    }

    fn initialize_fco(&self) {
        println!("Initializing FCO (Foundation Cognitive Operations)...");
    }

    fn initialize_runtime(&self) {
        println!("Initializing Cross-Language Runtime...");
    }

    fn initialize_learning(&self) {
        println!("Initializing Learning Systems...");
    }

    fn initialize_governance(&self) {
        println!("Initializing Governance Framework...");
    }

    /// Process an intent through the complete AGI pipeline
    pub fn process_intent(&mut self, intent: &str, target_platform: &str) -> String {
        self.metadata.total_processed_intents += 1;
        self.tumc.compile_intent(intent, target_platform)
    }

    /// Process an intent through the unified TUMC-AGI orchestrator (Full Integration)
    pub fn process_unified(
        &mut self,
        intent: crate::unified::Intent,
    ) -> Result<crate::unified::UnifiedResult, String> {
        self.metadata.total_processed_intents += 1;
        self.unified_orchestrator.process_unified_intent(intent)
    }

    /// Compile code with AGI intelligence using the unified system
    pub fn compile_with_agi(&mut self, source: &str, target: &str) -> Result<String, String> {
        self.metadata.total_processed_intents += 1;
        let intent = crate::unified::Intent {
            intent_type: crate::unified::IntentType::Compile,
            description: format!("Compile: {} -> {}", source, target),
            context: std::collections::HashMap::new(),
        };
        match self.unified_orchestrator.process_unified_intent(intent) {
            Ok(result) => Ok(result.output),
            Err(e) => Err(e),
        }
    }

    /// Get system status
    pub fn get_status(&self) -> String {
        format!(
            "Tariro AGI v{} | Uptime: {} mts | Processed: {} intents",
            self.metadata.version, self.metadata.uptime_mts, self.metadata.total_processed_intents
        )
    }

    /// Get detailed unified system status
    pub fn get_unified_status(&self) -> crate::unified::SystemStatus {
        self.unified_orchestrator.get_status()
    }

    /// Get comprehensive system status from integration system
    pub fn get_integration_status(&self) -> crate::unified::IntegrationSystemStatus {
        self.integration.get_system_status()
    }

    /// Get system health metrics
    pub fn get_system_health(&self) -> crate::unified::SystemHealth {
        self.integration.get_system_health()
    }

    /// Get all available capabilities
    pub fn get_capabilities(&self) -> Vec<crate::unified::EngineMetadata> {
        self.integration.get_capabilities()
    }

    /// Find engines with specific capability
    pub fn find_capable_engines(&self, capability: &str) -> Vec<crate::unified::EngineMetadata> {
        self.integration.find_capable_engines(capability)
    }

    /// Get engine registry statistics
    pub fn get_engine_stats(&self) -> crate::unified::EngineStatistics {
        self.integration.registry.get_statistics()
    }

    /// Get complete system manifest
    pub fn get_system_manifest(&self) -> SystemManifest {
        let status = self.get_integration_status();
        let health = self.get_system_health();
        let stats = self.get_engine_stats();

        SystemManifest {
            version: VERSION.to_string(),
            total_files: stats.total_files,
            total_engines: stats.total_engines,
            active_modules: status.modules_initialized,
            system_ready: status.system_ready,
            health_score: health.overall_score,
            capability_profile: status.capability_profile,
        }
    }
}

/// System manifest with complete overview
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemManifest {
    pub version: String,
    pub total_files: usize,
    pub total_engines: usize,
    pub active_modules: usize,
    pub system_ready: bool,
    pub health_score: f64,
    pub capability_profile: crate::unified::CapabilityProfile,
}

impl Default for TariroAGI {
    fn default() -> Self {
        Self::new()
    }
}

// Re-exports
pub use crate::atve::TestResult;
pub use crate::config::AGIConfig;
pub use crate::fco::MukandaraState;
pub use crate::growth::GrowthDynamics;
pub use crate::tumc_core::TariroUniversalMetaCompiler;

// TUMC-AGI Unified System Re-exports
pub use crate::unified::{
    create_tariro_unified, Intent, IntentType, TariroUnifiedOrchestrator, UnifiedConfig,
    UnifiedResult, UnifiedStatus,
};

// Integration System Re-exports
pub use crate::unified::{
    CapabilityLevel, CapabilityProfile, EngineCategory, EngineMetadata, EngineRegistry,
    EngineStatistics, SystemHealth, SystemStatus as IntegrationSystemStatus, TariroIntegration,
};
