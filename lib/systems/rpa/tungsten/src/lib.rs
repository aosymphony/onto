//! # product-tungsten
//!
//! Vendor: Tungsten Automation (formerly Kofax; renamed mid-2024).
//! Tungsten RPA covers the former Kofax RPA platform plus the IDP
//! and process-orchestration components from Kofax TotalAgility.
//!
//! REST API: Tungsten Process Director / RoboticAutomation at
//! `<base>/Kofax/RoboticAutomation/...` (the old path is preserved
//! for backwards compatibility post-rebrand). Auth: Basic or Bearer
//! depending on deployment topology.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Tungsten platform base URL.
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// RPA bot / robot definition (= RoboServer "robot" file).
    RpaBot,
    /// Process — composition of bots into a workflow.
    RpaProcess,
    /// Job — run instance of a process.
    RpaJob,
    /// Machine — RoboServer / RoboFarm execution node.
    RpaMachine,
    /// Queue — work-item queue routed to bots.
    Queue,
    /// Schedule definition.
    Schedule,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::RpaBot, Self::RpaProcess, Self::RpaJob,
        Self::RpaMachine, Self::Queue, Self::Schedule,
    ];

    /// Path under `<base>/Kofax/RoboticAutomation/`.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::RpaBot     => "Kofax/RoboticAutomation/bots",
            Self::RpaProcess => "Kofax/RoboticAutomation/processes",
            Self::RpaJob     => "Kofax/RoboticAutomation/jobs",
            Self::RpaMachine => "Kofax/RoboticAutomation/machines",
            Self::Queue      => "Kofax/RoboticAutomation/queues",
            Self::Schedule   => "Kofax/RoboticAutomation/schedules",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::RpaBot     => Some("Agent"),
            Self::RpaProcess => Some("Definition"),
            Self::RpaJob     => Some("Run"),
            Self::RpaMachine => Some("Node"),
            Self::Queue      => Some("Queue"),
            Self::Schedule   => Some("Calendar"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")] Transport(String),
    #[error("http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("auth: {0}")] Auth(String),
    #[error("schema: {0}")] Schema(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-rpa-tungsten",
    category: "rpa",
    vendor: "tungsten",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: u64 = 30;
        assert_eq!(default_timeout_secs(), expect);
    }
}

#[cfg(test)]
mod mapping_pins {
    //! Pin the per-variant mappings: a deleted match arm or a
    //! blanked return must fail here, not surface as a wrong
    //! REST call or a missing asset kind downstream.
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::RpaBot.rest_path(), "Kofax/RoboticAutomation/bots");
        assert_eq!(ObjectType::RpaProcess.rest_path(), "Kofax/RoboticAutomation/processes");
        assert_eq!(ObjectType::RpaJob.rest_path(), "Kofax/RoboticAutomation/jobs");
        assert_eq!(ObjectType::RpaMachine.rest_path(), "Kofax/RoboticAutomation/machines");
        assert_eq!(ObjectType::Queue.rest_path(), "Kofax/RoboticAutomation/queues");
        assert_eq!(ObjectType::Schedule.rest_path(), "Kofax/RoboticAutomation/schedules");
        assert_eq!(ObjectType::RpaBot.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::RpaProcess.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::RpaJob.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::RpaMachine.asset_kind(), Some("Node"));
        assert_eq!(ObjectType::Queue.asset_kind(), Some("Queue"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Calendar"));
    }
}
