//! # vendor-stonebranch
//!
//! Vendor-fndn crate for **Stonebranch Universal Automation
//! Center (UAC)** — covers all UAC object types via the REST API
//! (`/uc/resources/<type>`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

// Stonebranch natively supports Basic + Bearer + Ldap (the latter
// uses Auth's `Ldap { user, password, domain }` variant).
pub use fnas_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default)]
    pub extract_script_bodies: bool,
}
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Task, Workflow, Calendar, Trigger, Variable, Agent, AgentCluster,
    BusinessService, Credential, DatabaseConnection, EmailTemplate,
    SapConnection, PeoplesoftConnection, VirtualResource, TaskInstance,
    EmailConnection,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Task, Self::Workflow, Self::Calendar, Self::Trigger,
        Self::Variable, Self::Agent, Self::AgentCluster,
        Self::BusinessService, Self::Credential, Self::DatabaseConnection,
        Self::EmailTemplate, Self::SapConnection, Self::PeoplesoftConnection,
        Self::VirtualResource, Self::TaskInstance, Self::EmailConnection,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Task                 => "uc/resources/task",
            Self::Workflow             => "uc/resources/workflow",
            Self::Calendar             => "uc/resources/calendar",
            Self::Trigger              => "uc/resources/trigger",
            Self::Variable             => "uc/resources/variable",
            Self::Agent                => "uc/resources/agent",
            Self::AgentCluster         => "uc/resources/agentcluster",
            Self::BusinessService      => "uc/resources/businessservice",
            Self::Credential           => "uc/resources/credential",
            Self::DatabaseConnection   => "uc/resources/databaseconnection",
            Self::EmailTemplate        => "uc/resources/emailtemplate",
            Self::SapConnection        => "uc/resources/sapconnection",
            Self::PeoplesoftConnection => "uc/resources/peoplesoftconnection",
            Self::VirtualResource      => "uc/resources/virtualresource",
            Self::TaskInstance         => "uc/resources/taskinstance",
            Self::EmailConnection      => "uc/resources/emailconnection",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Task                                     => Some("Task"),
            Self::Workflow                                 => Some("Definition"),
            Self::Calendar                                 => Some("Calendar"),
            Self::Trigger                                  => Some("Event"),
            Self::Variable                                 => Some("Variable"),
            Self::Agent | Self::AgentCluster
              | Self::BusinessService | Self::VirtualResource => Some("Resource"),
            Self::Credential | Self::DatabaseConnection
              | Self::SapConnection | Self::PeoplesoftConnection
              | Self::EmailConnection                      => Some("Connection"),
            Self::EmailTemplate                            => Some("Script"),
            Self::TaskInstance                             => Some("Run"),
        }
    }
}

/// Task subtypes — Stonebranch supports 25+ task types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskType {
    UnixLinux, Windows, Zos,
    Sap, Peoplesoft, SapBw, SapS4,
    WebService, Email, ManualRun,
    FileTransfer, SqlTask, StoredProc,
    FileMonitor, TaskMonitor, SystemMonitor,
    NativeQuery, HiveQl,
    Timer, Workflow, AgentFileMonitor,
    ApplicationControl, EmbeddedScript,
    CreateFile, Universal, Nucleus,
}

impl TaskType {
    pub const ALL: &'static [Self] = &[
        Self::UnixLinux, Self::Windows, Self::Zos,
        Self::Sap, Self::Peoplesoft, Self::SapBw, Self::SapS4,
        Self::WebService, Self::Email, Self::ManualRun,
        Self::FileTransfer, Self::SqlTask, Self::StoredProc,
        Self::FileMonitor, Self::TaskMonitor, Self::SystemMonitor,
        Self::NativeQuery, Self::HiveQl,
        Self::Timer, Self::Workflow, Self::AgentFileMonitor,
        Self::ApplicationControl, Self::EmbeddedScript,
        Self::CreateFile, Self::Universal, Self::Nucleus,
    ];
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("stonebranch transport: {0}")] Transport(String),
    #[error("stonebranch http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("stonebranch auth rejected: {0}")] AuthRejected(String),
    #[error("stonebranch payload decode: {0}")] DecodeFailed(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-stonebranch",
    category: "wf",
    vendor: "stonebranch",
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::Workflow(fnas_asset::WorkflowKind::Definition))],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Migratable, fnas_asset::KnownCapability::Schedulable, fnas_asset::KnownCapability::Orchestratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Migrate, fnas_asset::KnownAction::Schedule, fnas_asset::KnownAction::Orchestrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
