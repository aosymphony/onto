//! # product-argo-workflows
//!
//! Vendor-fndn crate for **Argo Workflows** — the CNCF Kubernetes-native
//! workflow engine (workflows as custom resources: `Workflow`,
//! `WorkflowTemplate`, `ClusterWorkflowTemplate`, `CronWorkflow`).
//!
//! REST API: the Argo Server at `<base>/api/v1/...` (the same objects the
//! Kubernetes API serves under `apis/argoproj.io/v1alpha1`). Auth: Bearer
//! (`Authorization: Bearer <token>` — a Kubernetes service-account token
//! or an SSO token, the server's `--auth-mode client|sso`); none in
//! `--auth-mode server`. Lists page with `listOptions.limit` and
//! `listOptions.continue`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// The Argo Server, e.g. `https://argo.example.com:2746`.
    pub base_url: String,
    /// The namespace of the namespaced objects (workflows, templates,
    /// cron workflows).
    #[serde(default = "default_namespace")]
    pub namespace: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_namespace() -> String { "argo".into() }
fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    WorkflowTemplate,
    ClusterWorkflowTemplate,
    CronWorkflow,
    Workflow,
}

impl ObjectType {
    /// What discovery reads by default: the definitions (the runs only
    /// when asked for).
    pub const ALL: &'static [Self] = &[Self::WorkflowTemplate, Self::ClusterWorkflowTemplate, Self::CronWorkflow];

    /// The list path; `{ns}` is the namespace (cluster templates have none).
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::WorkflowTemplate => "api/v1/workflow-templates/{ns}",
            Self::ClusterWorkflowTemplate => "api/v1/cluster-workflow-templates",
            Self::CronWorkflow => "api/v1/cron-workflows/{ns}",
            Self::Workflow => "api/v1/workflows/{ns}",
        }
    }

    /// The object's `kind`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::WorkflowTemplate => "WorkflowTemplate",
            Self::ClusterWorkflowTemplate => "ClusterWorkflowTemplate",
            Self::CronWorkflow => "CronWorkflow",
            Self::Workflow => "Workflow",
        }
    }

    /// The key the create / update request wraps the object in.
    pub fn body_key(&self) -> &'static str {
        match self {
            Self::WorkflowTemplate | Self::ClusterWorkflowTemplate => "template",
            Self::CronWorkflow => "cronWorkflow",
            Self::Workflow => "workflow",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Workflow => Some("Run"),
            _ => Some("Definition"),
        }
    }

    /// From a kind or an object-type word (`workflow-template`, …).
    pub fn parse(s: &str) -> Option<Self> {
        let k: String = s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        Some(match k.as_str() {
            "workflowtemplate" | "workflowtemplates" => Self::WorkflowTemplate,
            "clusterworkflowtemplate" | "clusterworkflowtemplates" => Self::ClusterWorkflowTemplate,
            "cronworkflow" | "cronworkflows" => Self::CronWorkflow,
            "workflow" | "workflows" => Self::Workflow,
            _ => return None,
        })
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("argo-workflows transport: {0}")] Transport(String),
    #[error("argo-workflows http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("argo-workflows auth rejected: {0}")] AuthRejected(String),
}

onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-argo-workflows",
    category: "wf",
    vendor: "argo-workflows",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    use super::*;
    #[test]
    fn defaults_hold() {
        assert_eq!(default_namespace(), "argo");
        assert_eq!(default_timeout_secs(), 30);
        assert_eq!(default_page_size(), 100);
    }
}

#[cfg(test)]
mod mapping_pins {
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::WorkflowTemplate.rest_path(), "api/v1/workflow-templates/{ns}");
        assert_eq!(ObjectType::ClusterWorkflowTemplate.rest_path(), "api/v1/cluster-workflow-templates");
        assert_eq!(ObjectType::CronWorkflow.rest_path(), "api/v1/cron-workflows/{ns}");
        assert_eq!(ObjectType::Workflow.rest_path(), "api/v1/workflows/{ns}");
        assert_eq!(ObjectType::CronWorkflow.body_key(), "cronWorkflow");
        assert_eq!(ObjectType::ClusterWorkflowTemplate.body_key(), "template");
        assert_eq!(ObjectType::Workflow.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::CronWorkflow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::parse("workflow-template"), Some(ObjectType::WorkflowTemplate));
        assert_eq!(ObjectType::parse("CronWorkflow"), Some(ObjectType::CronWorkflow));
        assert_eq!(ObjectType::parse("pod"), None);
        assert_eq!(ObjectType::ALL.len(), 3);
    }
}
