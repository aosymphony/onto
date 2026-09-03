//! # vendor-hcl
//!
//! Vendor-fndn crate for **HCL Workload Automation** — HCL
//! Software's fork of the Tivoli Workload Scheduler codebase
//! (parallel to IBM IWA), so the object taxonomy mirrors IWA. The
//! REST API is served by the MDM on port 31116 by default.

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
    JobStream, Job, JobStreamInstance, Workstation, Calendar,
    Resource, VariableTable, EventRule, Parameter, Prompt,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::JobStream, Self::Job, Self::JobStreamInstance,
        Self::Workstation, Self::Calendar, Self::Resource,
        Self::VariableTable, Self::EventRule, Self::Parameter, Self::Prompt,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::JobStream         => "model/jobstream",
            Self::Job               => "model/job",
            Self::JobStreamInstance => "plan/jobstream",
            Self::Workstation       => "model/workstation",
            Self::Calendar          => "model/calendar",
            Self::Resource          => "model/resource",
            Self::VariableTable     => "model/variabletable",
            Self::EventRule         => "model/eventrule",
            Self::Parameter         => "model/parameter",
            Self::Prompt            => "model/prompt",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::JobStream                       => Some("Definition"),
            Self::Job                             => Some("Task"),
            Self::JobStreamInstance               => Some("Run"),
            Self::Workstation | Self::Resource    => Some("Resource"),
            Self::Calendar                        => Some("Calendar"),
            Self::VariableTable | Self::Parameter => Some("Variable"),
            Self::EventRule | Self::Prompt        => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("hcl transport: {0}")] Transport(String),
    #[error("hcl http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("hcl auth rejected: {0}")] AuthRejected(String),
    #[error("hcl payload decode: {0}")] DecodeFailed(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-hcl",
    category: "wf",
    vendor: "hcl",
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
        assert_eq!(ObjectType::JobStream.rest_path(), "model/jobstream");
        assert_eq!(ObjectType::Job.rest_path(), "model/job");
        assert_eq!(ObjectType::JobStreamInstance.rest_path(), "plan/jobstream");
        assert_eq!(ObjectType::Workstation.rest_path(), "model/workstation");
        assert_eq!(ObjectType::Calendar.rest_path(), "model/calendar");
        assert_eq!(ObjectType::Resource.rest_path(), "model/resource");
        assert_eq!(ObjectType::VariableTable.rest_path(), "model/variabletable");
        assert_eq!(ObjectType::EventRule.rest_path(), "model/eventrule");
        assert_eq!(ObjectType::Parameter.rest_path(), "model/parameter");
        assert_eq!(ObjectType::Prompt.rest_path(), "model/prompt");
        assert_eq!(ObjectType::JobStream.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::JobStreamInstance.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Workstation.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::VariableTable.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Parameter.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::EventRule.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Prompt.asset_kind(), Some("Event"));
    }
}
