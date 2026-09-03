//! # product-terraform
//!
//! Product-fndn crate for **HashiCorp Terraform** / **HCP
//! Terraform** (formerly Terraform Cloud / Terraform Enterprise).
//! Discovery operates on the HCP Terraform v2 REST API at
//! `<base>/api/v2/...` for managed deployments, or the local CLI
//! state for self-managed.
//!
//! Auth is a Terraform team / user token via
//! `Authorization: Bearer <token>` (resolves to `HttpServiceAuth::Bearer`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// HCP Terraform host — `https://app.terraform.io` for the
    /// managed offering, or the Terraform Enterprise hostname.
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Optional org scope. Empty = all orgs the token can see.
    #[serde(default)]
    pub organization: Option<String>,
    #[serde(default = "default_per_page")]
    pub per_page: u16,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_per_page() -> u16 { 50 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Organization,
    Workspace,
    Run,
    StateVersion,
    Variable,
    Module,
    Provider,
    Policy,
    Team,
    Project,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Organization,
        Self::Workspace,
        Self::Run,
        Self::StateVersion,
        Self::Variable,
        Self::Module,
        Self::Provider,
        Self::Policy,
        Self::Team,
        Self::Project,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Organization => "organizations",
            Self::Workspace    => "organizations/{org}/workspaces",
            Self::Run          => "workspaces/{ws}/runs",
            Self::StateVersion => "workspaces/{ws}/current-state-version",
            Self::Variable     => "workspaces/{ws}/vars",
            Self::Module       => "organizations/{org}/registry-modules",
            Self::Provider     => "organizations/{org}/registry-providers",
            Self::Policy       => "organizations/{org}/policies",
            Self::Team         => "organizations/{org}/teams",
            Self::Project      => "organizations/{org}/projects",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Organization => Some("Tenant"),
            Self::Workspace    => Some("Environment"),
            Self::Run          => Some("Run"),
            Self::StateVersion => Some("State"),
            Self::Variable     => Some("Secret"),
            Self::Module       => Some("Package"),
            Self::Provider     => Some("Capability"),
            Self::Policy       => Some("Policy"),
            Self::Team         => Some("Group"),
            Self::Project      => Some("Project"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("terraform transport: {0}")]
    Transport(String),
    #[error("terraform http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("terraform auth rejected: {0}")]
    AuthRejected(String),
    #[error("terraform rate-limited (retry after {retry_after_secs}s)")]
    RateLimited { retry_after_secs: u32 },
    #[error("terraform payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_10() {
        assert_eq!(ObjectType::ALL.len(), 10);
    }

    #[test]
    fn workspace_is_org_scoped() {
        assert_eq!(
            ObjectType::Workspace.rest_path(),
            "organizations/{org}/workspaces",
        );
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-iac-terraform",
    category: "iac",
    vendor: "terraform",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Orchestrate],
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
        let expect: u16 = 50;
        assert_eq!(default_per_page(), expect);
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
        assert_eq!(ObjectType::Organization.rest_path(), "organizations");
        assert_eq!(ObjectType::Workspace.rest_path(), "organizations/{org}/workspaces");
        assert_eq!(ObjectType::Run.rest_path(), "workspaces/{ws}/runs");
        assert_eq!(ObjectType::StateVersion.rest_path(), "workspaces/{ws}/current-state-version");
        assert_eq!(ObjectType::Variable.rest_path(), "workspaces/{ws}/vars");
        assert_eq!(ObjectType::Module.rest_path(), "organizations/{org}/registry-modules");
        assert_eq!(ObjectType::Provider.rest_path(), "organizations/{org}/registry-providers");
        assert_eq!(ObjectType::Policy.rest_path(), "organizations/{org}/policies");
        assert_eq!(ObjectType::Team.rest_path(), "organizations/{org}/teams");
        assert_eq!(ObjectType::Project.rest_path(), "organizations/{org}/projects");
        assert_eq!(ObjectType::Organization.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Workspace.asset_kind(), Some("Environment"));
        assert_eq!(ObjectType::Run.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::StateVersion.asset_kind(), Some("State"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Secret"));
        assert_eq!(ObjectType::Module.asset_kind(), Some("Package"));
        assert_eq!(ObjectType::Provider.asset_kind(), Some("Capability"));
        assert_eq!(ObjectType::Policy.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::Team.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Project.asset_kind(), Some("Project"));
    }
}
