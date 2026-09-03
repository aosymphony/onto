//! # vendor-flux
//!
//! Vendor-fndn crate for **Flux Scheduler** (Flux Corporation) —
//! Java-based file-transfer and workflow scheduler. REST API at
//! `/flux/rest/v1/*`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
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
    Flowchart, Action, FlowRun, Calendar, Agent,
    Variable, Trigger, Connection,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Flowchart, Self::Action, Self::FlowRun, Self::Calendar,
        Self::Agent, Self::Variable, Self::Trigger, Self::Connection,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Flowchart   => "flux/rest/v1/flowchart",
            Self::Action      => "flux/rest/v1/action",
            Self::FlowRun     => "flux/rest/v1/flowrun",
            Self::Calendar    => "flux/rest/v1/calendar",
            Self::Agent       => "flux/rest/v1/agent",
            Self::Variable    => "flux/rest/v1/variable",
            Self::Trigger     => "flux/rest/v1/trigger",
            Self::Connection  => "flux/rest/v1/connection",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Flowchart   => Some("Definition"),
            Self::Action      => Some("Task"),
            Self::FlowRun     => Some("Run"),
            Self::Calendar    => Some("Calendar"),
            Self::Agent       => Some("Resource"),
            Self::Variable    => Some("Variable"),
            Self::Trigger     => Some("Event"),
            Self::Connection  => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("flux transport: {0}")] Transport(String),
    #[error("flux http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("flux auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-flux",
    category: "wf",
    vendor: "flux",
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
        assert_eq!(ObjectType::Flowchart.rest_path(), "flux/rest/v1/flowchart");
        assert_eq!(ObjectType::Action.rest_path(), "flux/rest/v1/action");
        assert_eq!(ObjectType::FlowRun.rest_path(), "flux/rest/v1/flowrun");
        assert_eq!(ObjectType::Calendar.rest_path(), "flux/rest/v1/calendar");
        assert_eq!(ObjectType::Agent.rest_path(), "flux/rest/v1/agent");
        assert_eq!(ObjectType::Variable.rest_path(), "flux/rest/v1/variable");
        assert_eq!(ObjectType::Trigger.rest_path(), "flux/rest/v1/trigger");
        assert_eq!(ObjectType::Connection.rest_path(), "flux/rest/v1/connection");
        assert_eq!(ObjectType::Flowchart.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Action.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::FlowRun.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Agent.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Connection.asset_kind(), Some("Connection"));
    }
}
