//! # vendor-redwood
//!
//! Vendor-fndn crate for **Redwood Software RunMyJobs**
//! (formerly Redwood Scheduler) — SaaS-native (redwood.com) but also
//! deployable on-prem.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::Workflow(fnas_asset::WorkflowKind::Definition))],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Migratable, fnas_asset::KnownCapability::Schedulable, fnas_asset::KnownCapability::Orchestratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Migrate, fnas_asset::KnownAction::Schedule, fnas_asset::KnownAction::Orchestrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
