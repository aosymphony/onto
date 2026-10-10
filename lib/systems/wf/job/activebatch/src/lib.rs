//! # vendor-activebatch
//!
//! Vendor-fndn crate for **HelpSystems / Fortra ActiveBatch** —
//! a Windows-centric workload automation platform. REST API at
//! `/api/v1/*`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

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
    Plan, Job, JobInstance, Schedule, Calendar, Queue, ExecutionAgent,
    Variable, Trigger, FileTrigger, Credential, ConnectionProfile, Alert, Template,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Plan, Self::Job, Self::JobInstance, Self::Schedule, Self::Calendar,
        Self::Queue, Self::ExecutionAgent, Self::Variable, Self::Trigger,
        Self::FileTrigger, Self::Credential, Self::ConnectionProfile,
        Self::Alert, Self::Template,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Plan              => "api/v1/plan",
            Self::Job               => "api/v1/job",
            Self::JobInstance       => "api/v1/jobinstance",
            Self::Schedule          => "api/v1/schedule",
            Self::Calendar          => "api/v1/calendar",
            Self::Queue             => "api/v1/queue",
            Self::ExecutionAgent    => "api/v1/executionagent",
            Self::Variable          => "api/v1/variable",
            Self::Trigger           => "api/v1/trigger",
            Self::FileTrigger       => "api/v1/filetrigger",
            Self::Credential        => "api/v1/credential",
            Self::ConnectionProfile => "api/v1/connectionprofile",
            Self::Alert             => "api/v1/alert",
            Self::Template          => "api/v1/template",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Plan                                              => Some("Definition"),
            Self::Job                                               => Some("Task"),
            Self::JobInstance                                       => Some("Run"),
            Self::Schedule | Self::Calendar                         => Some("Calendar"),
            Self::Queue | Self::ExecutionAgent                      => Some("Resource"),
            Self::Variable                                          => Some("Variable"),
            Self::Trigger | Self::FileTrigger | Self::Alert         => Some("Event"),
            Self::Credential | Self::ConnectionProfile              => Some("Connection"),
            Self::Template                                          => Some("Script"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("activebatch transport: {0}")] Transport(String),
    #[error("activebatch http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("activebatch auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-activebatch",
    category: "wf",
    vendor: "activebatch",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate],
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
        assert_eq!(ObjectType::Plan.rest_path(), "api/v1/plan");
        assert_eq!(ObjectType::Job.rest_path(), "api/v1/job");
        assert_eq!(ObjectType::JobInstance.rest_path(), "api/v1/jobinstance");
        assert_eq!(ObjectType::Schedule.rest_path(), "api/v1/schedule");
        assert_eq!(ObjectType::Calendar.rest_path(), "api/v1/calendar");
        assert_eq!(ObjectType::Queue.rest_path(), "api/v1/queue");
        assert_eq!(ObjectType::ExecutionAgent.rest_path(), "api/v1/executionagent");
        assert_eq!(ObjectType::Variable.rest_path(), "api/v1/variable");
        assert_eq!(ObjectType::Trigger.rest_path(), "api/v1/trigger");
        assert_eq!(ObjectType::FileTrigger.rest_path(), "api/v1/filetrigger");
        assert_eq!(ObjectType::Credential.rest_path(), "api/v1/credential");
        assert_eq!(ObjectType::ConnectionProfile.rest_path(), "api/v1/connectionprofile");
        assert_eq!(ObjectType::Alert.rest_path(), "api/v1/alert");
        assert_eq!(ObjectType::Template.rest_path(), "api/v1/template");
        assert_eq!(ObjectType::Plan.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::JobInstance.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Queue.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::ExecutionAgent.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::FileTrigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Alert.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Credential.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::ConnectionProfile.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::Template.asset_kind(), Some("Script"));
    }
}
