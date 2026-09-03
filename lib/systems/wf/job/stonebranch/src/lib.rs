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
pub use iasf_entity::HttpServiceAuth as Auth;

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
        assert_eq!(ObjectType::Task.rest_path(), "uc/resources/task");
        assert_eq!(ObjectType::Workflow.rest_path(), "uc/resources/workflow");
        assert_eq!(ObjectType::Calendar.rest_path(), "uc/resources/calendar");
        assert_eq!(ObjectType::Trigger.rest_path(), "uc/resources/trigger");
        assert_eq!(ObjectType::Variable.rest_path(), "uc/resources/variable");
        assert_eq!(ObjectType::Agent.rest_path(), "uc/resources/agent");
        assert_eq!(ObjectType::AgentCluster.rest_path(), "uc/resources/agentcluster");
        assert_eq!(ObjectType::BusinessService.rest_path(), "uc/resources/businessservice");
        assert_eq!(ObjectType::Credential.rest_path(), "uc/resources/credential");
        assert_eq!(ObjectType::DatabaseConnection.rest_path(), "uc/resources/databaseconnection");
        assert_eq!(ObjectType::EmailTemplate.rest_path(), "uc/resources/emailtemplate");
        assert_eq!(ObjectType::SapConnection.rest_path(), "uc/resources/sapconnection");
        assert_eq!(ObjectType::PeoplesoftConnection.rest_path(), "uc/resources/peoplesoftconnection");
        assert_eq!(ObjectType::VirtualResource.rest_path(), "uc/resources/virtualresource");
        assert_eq!(ObjectType::TaskInstance.rest_path(), "uc/resources/taskinstance");
        assert_eq!(ObjectType::EmailConnection.rest_path(), "uc/resources/emailconnection");
        assert_eq!(ObjectType::Task.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Workflow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Calendar.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::EmailTemplate.asset_kind(), Some("Script"));
        assert_eq!(ObjectType::TaskInstance.asset_kind(), Some("Run"));
    }
}
