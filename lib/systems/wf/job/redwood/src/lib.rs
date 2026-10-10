//! # vendor-redwood
//!
//! Vendor-fndn crate for **Redwood Software RunMyJobs**
//! (formerly Redwood Scheduler) — SaaS-native (redwood.com) but also
//! deployable on-prem.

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
    pub partition: Option<String>,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    ProcessChain, Process, ProcessInstance, TimeWindow, Calendar,
    Queue, Partition, ProcessServer, Application, Credential,
    Connection, Event, EventDefinition, Constant, Table,
    TriggerFile, Library,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::ProcessChain, Self::Process, Self::ProcessInstance,
        Self::TimeWindow, Self::Calendar, Self::Queue, Self::Partition,
        Self::ProcessServer, Self::Application, Self::Credential,
        Self::Connection, Self::Event, Self::EventDefinition,
        Self::Constant, Self::Table, Self::TriggerFile, Self::Library,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::ProcessChain      => "api/rest/v1/processchain",
            Self::Process           => "api/rest/v1/process",
            Self::ProcessInstance   => "api/rest/v1/processinstance",
            Self::TimeWindow        => "api/rest/v1/timewindow",
            Self::Calendar          => "api/rest/v1/calendar",
            Self::Queue             => "api/rest/v1/queue",
            Self::Partition         => "api/rest/v1/partition",
            Self::ProcessServer     => "api/rest/v1/processserver",
            Self::Application       => "api/rest/v1/application",
            Self::Credential        => "api/rest/v1/credential",
            Self::Connection        => "api/rest/v1/connection",
            Self::Event             => "api/rest/v1/event",
            Self::EventDefinition   => "api/rest/v1/eventdefinition",
            Self::Constant          => "api/rest/v1/constant",
            Self::Table             => "api/rest/v1/table",
            Self::TriggerFile       => "api/rest/v1/triggerfile",
            Self::Library           => "api/rest/v1/library",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::ProcessChain                                 => Some("Definition"),
            Self::Process                                      => Some("Task"),
            Self::ProcessInstance                              => Some("Run"),
            Self::TimeWindow | Self::Calendar                  => Some("Calendar"),
            Self::Queue | Self::Partition | Self::ProcessServer
              | Self::Application                              => Some("Resource"),
            Self::Credential | Self::Connection                => Some("Connection"),
            Self::Event | Self::EventDefinition | Self::TriggerFile => Some("Event"),
            Self::Constant | Self::Table                       => Some("Variable"),
            Self::Library                                      => Some("Script"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("redwood transport: {0}")] Transport(String),
    #[error("redwood http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("redwood auth rejected: {0}")] AuthRejected(String),
    #[error("redwood payload decode: {0}")] DecodeFailed(String),
    #[error("redwood script parse: {0}")] ScriptParseFailed(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-redwood",
    category: "wf",
    vendor: "redwood",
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
        assert_eq!(ObjectType::ProcessChain.rest_path(), "api/rest/v1/processchain");
        assert_eq!(ObjectType::Process.rest_path(), "api/rest/v1/process");
        assert_eq!(ObjectType::ProcessInstance.rest_path(), "api/rest/v1/processinstance");
        assert_eq!(ObjectType::TimeWindow.rest_path(), "api/rest/v1/timewindow");
        assert_eq!(ObjectType::Calendar.rest_path(), "api/rest/v1/calendar");
        assert_eq!(ObjectType::Queue.rest_path(), "api/rest/v1/queue");
        assert_eq!(ObjectType::Partition.rest_path(), "api/rest/v1/partition");
        assert_eq!(ObjectType::ProcessServer.rest_path(), "api/rest/v1/processserver");
        assert_eq!(ObjectType::Application.rest_path(), "api/rest/v1/application");
        assert_eq!(ObjectType::Credential.rest_path(), "api/rest/v1/credential");
        assert_eq!(ObjectType::Connection.rest_path(), "api/rest/v1/connection");
        assert_eq!(ObjectType::Event.rest_path(), "api/rest/v1/event");
        assert_eq!(ObjectType::EventDefinition.rest_path(), "api/rest/v1/eventdefinition");
        assert_eq!(ObjectType::Constant.rest_path(), "api/rest/v1/constant");
        assert_eq!(ObjectType::Table.rest_path(), "api/rest/v1/table");
        assert_eq!(ObjectType::TriggerFile.rest_path(), "api/rest/v1/triggerfile");
        assert_eq!(ObjectType::Library.rest_path(), "api/rest/v1/library");
        assert_eq!(ObjectType::ProcessChain.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Process.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::ProcessInstance.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::TimeWindow.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Credential.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::Connection.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::Event.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::EventDefinition.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::TriggerFile.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Constant.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Table.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Library.asset_kind(), Some("Script"));
    }
}
