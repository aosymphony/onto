//! # product-temporal
//!
//! Vendor-fndn crate for **Temporal** (temporal.io) — durable execution.
//! Workflows and activities are SDK CODE (Python, Go, TypeScript, Java,
//! .NET, PHP) run by the user's workers; the server knows NAMESPACES,
//! SCHEDULES (declarative objects: spec, action, policies, state) and the
//! workflow EXECUTIONS it ran. It keeps no registry of workflow types or
//! activities — those live in the workers' code — so discovery reports
//! the workflow types and task queues SEEN in executions (visibility).
//!
//! HTTP API (server >= 1.22, the grpc-gateway JSON form of the gRPC
//! WorkflowService) at `<base>/api/v1/...`; Temporal Cloud at
//! `https://<namespace>.<account>.tmprl.cloud`. Auth: none (a local dev
//! server) or Bearer (`Authorization: Bearer <api key>`). Lists page with
//! `nextPageToken`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// The HTTP API, e.g. `http://localhost:7243`.
    pub base_url: String,
    /// The namespaces to read; empty = every namespace the server lists.
    #[serde(default)]
    pub namespaces: Vec<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Namespace,
    Schedule,
    /// a workflow type seen in executions (no server registry exists)
    WorkflowType,
    /// a task queue seen in executions
    TaskQueue,
    WorkflowExecution,
}

impl ObjectType {
    /// What discovery reads by default (executions only when asked for).
    pub const ALL: &'static [Self] = &[Self::Namespace, Self::Schedule, Self::WorkflowType, Self::TaskQueue];

    /// The list path; `{ns}` is the namespace.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Namespace => "api/v1/namespaces",
            Self::Schedule => "api/v1/namespaces/{ns}/schedules",
            // types and task queues are derived from the executions
            Self::WorkflowType | Self::TaskQueue | Self::WorkflowExecution => "api/v1/namespaces/{ns}/workflows",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Namespace => Some("Tenant"),
            Self::Schedule => Some("Schedule"),
            Self::WorkflowType => Some("Definition"),
            Self::TaskQueue => Some("Queue"),
            Self::WorkflowExecution => Some("Run"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("temporal transport: {0}")] Transport(String),
    #[error("temporal http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("temporal auth rejected: {0}")] AuthRejected(String),
}

onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-temporal",
    category: "wf",
    vendor: "temporal",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    use super::*;
    #[test]
    fn defaults_hold() {
        assert_eq!(default_timeout_secs(), 30);
        assert_eq!(default_page_size(), 100);
    }
}

#[cfg(test)]
mod mapping_pins {
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Namespace.rest_path(), "api/v1/namespaces");
        assert_eq!(ObjectType::Schedule.rest_path(), "api/v1/namespaces/{ns}/schedules");
        assert_eq!(ObjectType::WorkflowType.rest_path(), "api/v1/namespaces/{ns}/workflows");
        assert_eq!(ObjectType::Namespace.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::WorkflowType.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::TaskQueue.asset_kind(), Some("Queue"));
        assert_eq!(ObjectType::WorkflowExecution.asset_kind(), Some("Run"));
        assert!(!ObjectType::ALL.contains(&ObjectType::WorkflowExecution));
    }
}
