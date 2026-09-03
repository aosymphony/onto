//! # vendor-opentext-oo
//!
//! Vendor-fndn crate for **OpenText Operations Orchestration
//! (OO)** — workflow / runbook automation product (formerly HP OO →
//! Micro Focus OO → OpenText OO). Flows are authored in Studio,
//! published to a Central server, and executed by RAS workers.
//! REST API at `/oo/rest/v2/*`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// OO Central base URL (e.g. `https://oo-central.example.com:8443`).
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    /// OO domain / partition. None = default partition.
    pub domain: Option<String>,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Flow, Step, Transition, Operation, RasWorker,
    Schedule, Run, SystemProperty, Trigger,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Flow, Self::Step, Self::Transition, Self::Operation,
        Self::RasWorker, Self::Schedule, Self::Run,
        Self::SystemProperty, Self::Trigger,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Flow           => "oo/rest/v2/flows",
            Self::Step           => "oo/rest/v2/steps",
            Self::Transition     => "oo/rest/v2/transitions",
            Self::Operation      => "oo/rest/v2/operations",
            Self::RasWorker      => "oo/rest/v2/workers",
            Self::Schedule       => "oo/rest/v2/schedules",
            Self::Run            => "oo/rest/v2/executions",
            Self::SystemProperty => "oo/rest/v2/system-properties",
            Self::Trigger        => "oo/rest/v2/triggers",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Flow           => Some("Definition"),
            Self::Step           => Some("Task"),
            Self::Transition     => Some("Connection"),
            Self::Operation      => Some("Task"),
            Self::RasWorker      => Some("Resource"),
            Self::Schedule       => Some("Schedule"),
            Self::Run            => Some("Run"),
            Self::SystemProperty => Some("Variable"),
            Self::Trigger        => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("opentext-oo transport: {0}")] Transport(String),
    #[error("opentext-oo http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("opentext-oo auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-itom-opentext-oo",
    category: "wf",
    vendor: "opentext-oo",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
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
        assert_eq!(ObjectType::Flow.rest_path(), "oo/rest/v2/flows");
        assert_eq!(ObjectType::Step.rest_path(), "oo/rest/v2/steps");
        assert_eq!(ObjectType::Transition.rest_path(), "oo/rest/v2/transitions");
        assert_eq!(ObjectType::Operation.rest_path(), "oo/rest/v2/operations");
        assert_eq!(ObjectType::RasWorker.rest_path(), "oo/rest/v2/workers");
        assert_eq!(ObjectType::Schedule.rest_path(), "oo/rest/v2/schedules");
        assert_eq!(ObjectType::Run.rest_path(), "oo/rest/v2/executions");
        assert_eq!(ObjectType::SystemProperty.rest_path(), "oo/rest/v2/system-properties");
        assert_eq!(ObjectType::Trigger.rest_path(), "oo/rest/v2/triggers");
        assert_eq!(ObjectType::Flow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Step.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Transition.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::Operation.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::RasWorker.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Run.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::SystemProperty.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
    }
}
