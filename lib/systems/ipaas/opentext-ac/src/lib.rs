//! # vendor-opentext-ac
//!
//! Vendor-fndn crate for **OpenText Application Center (AC)** —
//! the content-management companion to OpenText Operations
//! Orchestration. Operators publish reusable content packs to AC;
//! OO Central pulls them down for execution.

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
    Application, Workflow, Step, Schedule, Run,
    Resource, Variable, Trigger,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Application, Self::Workflow, Self::Step, Self::Schedule,
        Self::Run, Self::Resource, Self::Variable, Self::Trigger,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Application => "ac/rest/v1/applications",
            Self::Workflow    => "ac/rest/v1/workflows",
            Self::Step        => "ac/rest/v1/steps",
            Self::Schedule    => "ac/rest/v1/schedules",
            Self::Run         => "ac/rest/v1/runs",
            Self::Resource    => "ac/rest/v1/resources",
            Self::Variable    => "ac/rest/v1/variables",
            Self::Trigger     => "ac/rest/v1/triggers",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Application => Some("Definition"),
            Self::Workflow    => Some("Definition"),
            Self::Step        => Some("Task"),
            Self::Schedule    => Some("Schedule"),
            Self::Run         => Some("Run"),
            Self::Resource    => Some("Resource"),
            Self::Variable    => Some("Variable"),
            Self::Trigger     => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("opentext-ac transport: {0}")] Transport(String),
    #[error("opentext-ac http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("opentext-ac auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-ipaas-opentext-ac",
    category: "ipaas",
    vendor: "opentext-ac",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate],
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
        assert_eq!(ObjectType::Application.rest_path(), "ac/rest/v1/applications");
        assert_eq!(ObjectType::Workflow.rest_path(), "ac/rest/v1/workflows");
        assert_eq!(ObjectType::Step.rest_path(), "ac/rest/v1/steps");
        assert_eq!(ObjectType::Schedule.rest_path(), "ac/rest/v1/schedules");
        assert_eq!(ObjectType::Run.rest_path(), "ac/rest/v1/runs");
        assert_eq!(ObjectType::Resource.rest_path(), "ac/rest/v1/resources");
        assert_eq!(ObjectType::Variable.rest_path(), "ac/rest/v1/variables");
        assert_eq!(ObjectType::Trigger.rest_path(), "ac/rest/v1/triggers");
        assert_eq!(ObjectType::Application.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Workflow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Step.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Run.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
    }
}
