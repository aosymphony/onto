//! # vendor-tidal
//!
//! Vendor-fndn crate for **Tidal Enterprise Scheduler**
//! (Redwood / HelpSystems / Fortra) — Java-based scheduler. REST
//! API at `/api/services/v1/*`.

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
    JobGroup, Job, JobRun, Calendar, Agent, AgentList, Queue,
    Variable, Event, FileEvent, Connection, Alert, BusinessPolicy,
    BpsCalendar,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::JobGroup, Self::Job, Self::JobRun, Self::Calendar,
        Self::Agent, Self::AgentList, Self::Queue, Self::Variable,
        Self::Event, Self::FileEvent, Self::Connection, Self::Alert,
        Self::BusinessPolicy, Self::BpsCalendar,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::JobGroup       => "api/services/v1/jobgroup",
            Self::Job            => "api/services/v1/job",
            Self::JobRun         => "api/services/v1/jobrun",
            Self::Calendar       => "api/services/v1/calendar",
            Self::Agent          => "api/services/v1/agent",
            Self::AgentList      => "api/services/v1/agentlist",
            Self::Queue          => "api/services/v1/queue",
            Self::Variable       => "api/services/v1/variable",
            Self::Event          => "api/services/v1/event",
            Self::FileEvent      => "api/services/v1/fileevent",
            Self::Connection     => "api/services/v1/connection",
            Self::Alert          => "api/services/v1/alert",
            Self::BusinessPolicy => "api/services/v1/businesspolicy",
            Self::BpsCalendar    => "api/services/v1/bpscalendar",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::JobGroup                                       => Some("Definition"),
            Self::Job                                            => Some("Task"),
            Self::JobRun                                         => Some("Run"),
            Self::Calendar | Self::BpsCalendar                   => Some("Calendar"),
            Self::Agent | Self::AgentList | Self::Queue
              | Self::BusinessPolicy                             => Some("Resource"),
            Self::Variable                                       => Some("Variable"),
            Self::Event | Self::FileEvent | Self::Alert          => Some("Event"),
            Self::Connection                                     => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("tidal transport: {0}")] Transport(String),
    #[error("tidal http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("tidal auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-tidal",
    category: "wf",
    vendor: "tidal",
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
        assert_eq!(ObjectType::JobGroup.rest_path(), "api/services/v1/jobgroup");
        assert_eq!(ObjectType::Job.rest_path(), "api/services/v1/job");
        assert_eq!(ObjectType::JobRun.rest_path(), "api/services/v1/jobrun");
        assert_eq!(ObjectType::Calendar.rest_path(), "api/services/v1/calendar");
        assert_eq!(ObjectType::Agent.rest_path(), "api/services/v1/agent");
        assert_eq!(ObjectType::AgentList.rest_path(), "api/services/v1/agentlist");
        assert_eq!(ObjectType::Queue.rest_path(), "api/services/v1/queue");
        assert_eq!(ObjectType::Variable.rest_path(), "api/services/v1/variable");
        assert_eq!(ObjectType::Event.rest_path(), "api/services/v1/event");
        assert_eq!(ObjectType::FileEvent.rest_path(), "api/services/v1/fileevent");
        assert_eq!(ObjectType::Connection.rest_path(), "api/services/v1/connection");
        assert_eq!(ObjectType::Alert.rest_path(), "api/services/v1/alert");
        assert_eq!(ObjectType::BusinessPolicy.rest_path(), "api/services/v1/businesspolicy");
        assert_eq!(ObjectType::BpsCalendar.rest_path(), "api/services/v1/bpscalendar");
        assert_eq!(ObjectType::JobGroup.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::JobRun.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::BpsCalendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Event.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::FileEvent.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Alert.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Connection.asset_kind(), Some("Connection"));
    }
}
