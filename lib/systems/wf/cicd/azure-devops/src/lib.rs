//! # product-azure-devops
//!
//! Vendor-fndn crate for **Azure DevOps Pipelines** — Microsoft's CI/CD
//! orchestrator. A YAML pipeline is an `azure-pipelines.yml` file in a
//! repository (stages → jobs → steps); the pipeline object that runs it
//! (`_apis/pipelines`) names the repository and the file path.
//!
//! The REST surface is hosted at:
//!   - `https://dev.azure.com/{organization}/{project}/_apis/...` for
//!     Azure DevOps Services;
//!   - `https://<server>/<collection>/{project}/_apis/...` for Azure
//!     DevOps Server (set [`Config::base_url`] to the collection URL's
//!     parent and [`Config::organization`] to the collection).
//!
//! Every call carries `api-version` ([`Config::api_version`], default
//! `7.1`).
//!
//! Auth. A personal access token as HTTP Basic with an EMPTY user
//! (`HttpServiceAuth::Basic { user: "", password: <PAT> }`), or an
//! Entra ID (AAD) access token as `HttpServiceAuth::Bearer { token }`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Service root: `https://dev.azure.com` (Services) or the server's
    /// root for Azure DevOps Server.
    #[serde(default = "default_base_url")]
    pub base_url: String,
    /// The organization (Services) or collection (Server).
    pub organization: String,
    /// The project.
    pub project: String,
    /// REST `api-version` sent on every call.
    #[serde(default = "default_api_version")]
    pub api_version: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    /// Subset of object types to discover. Empty = all wired types.
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// `$top` of the paged list calls.
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_base_url() -> String { "https://dev.azure.com".to_string() }
fn default_api_version() -> String { "7.1".to_string() }
fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

impl Config {
    /// `<base>/<organization>/<project>/_apis/` — the project's API root.
    pub fn project_api(&self) -> String {
        format!("{}/{}/{}/_apis", self.base_url.trim_end_matches('/'), self.organization, self.project)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// A pipeline (`_apis/pipelines`) — its YAML file is the definition.
    Pipeline,
    /// A build definition (`_apis/build/definitions`; classic or YAML).
    BuildDefinition,
    /// A pipeline run.
    Run,
    /// A Git repository of the project.
    Repository,
    /// A deployment environment (approvals and checks live there).
    Environment,
    /// A variable group.
    VariableGroup,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Pipeline,
        Self::BuildDefinition,
        Self::Run,
        Self::Repository,
        Self::Environment,
        Self::VariableGroup,
    ];

    /// Path under the project's `_apis/` root.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Pipeline        => "pipelines",
            Self::BuildDefinition => "build/definitions",
            Self::Run             => "pipelines/{pipeline_id}/runs",
            Self::Repository      => "git/repositories",
            Self::Environment     => "distributedtask/environments",
            Self::VariableGroup   => "distributedtask/variablegroups",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Pipeline        => Some("Definition"),
            Self::BuildDefinition => Some("Definition"),
            Self::Run             => Some("Run"),
            Self::Repository      => Some("Scope"),
            Self::Environment     => Some("Scope"),
            Self::VariableGroup   => Some("Variable"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("azure-devops transport: {0}")]
    Transport(String),
    #[error("azure-devops http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("azure-devops auth rejected: {0}")]
    AuthRejected(String),
    #[error("azure-devops payload decode: {0}")]
    DecodeFailed(String),
}

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-cicd-azure-devops",
    category: "wf",
    vendor: "azure-devops",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default must fail a test.
    use super::*;
    #[test]
    fn defaults_hold() {
        assert_eq!(default_base_url(), "https://dev.azure.com");
        assert_eq!(default_api_version(), "7.1");
        assert_eq!(default_timeout_secs(), 30);
        assert_eq!(default_page_size(), 100);
    }

    #[test]
    fn a_minimal_config_reads_with_its_defaults() {
        let c: Config = serde_json::from_str(r#"{"organization":"acme","project":"orders","auth":{"kind":"basic","user":"","password":"pat"}}"#).unwrap();
        assert_eq!(c.project_api(), "https://dev.azure.com/acme/orders/_apis");
        assert_eq!(c.api_version, "7.1");
    }
}

#[cfg(test)]
mod mapping_pins {
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::ALL.len(), 6);
        assert_eq!(ObjectType::Pipeline.rest_path(), "pipelines");
        assert_eq!(ObjectType::BuildDefinition.rest_path(), "build/definitions");
        assert_eq!(ObjectType::Run.rest_path(), "pipelines/{pipeline_id}/runs");
        assert_eq!(ObjectType::Repository.rest_path(), "git/repositories");
        assert_eq!(ObjectType::Environment.rest_path(), "distributedtask/environments");
        assert_eq!(ObjectType::VariableGroup.rest_path(), "distributedtask/variablegroups");
        assert_eq!(ObjectType::Pipeline.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::BuildDefinition.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Run.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Repository.asset_kind(), Some("Scope"));
        assert_eq!(ObjectType::Environment.asset_kind(), Some("Scope"));
        assert_eq!(ObjectType::VariableGroup.asset_kind(), Some("Variable"));
    }
}
