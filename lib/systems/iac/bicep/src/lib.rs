//! # product-bicep
//!
//! Product-fndn crate for **Azure Bicep** (and the underlying
//! **ARM** templates Bicep compiles to). Discovery operates against
//! Azure Resource Manager at `management.azure.com/...`.
//!
//! Auth is an Azure AAD token via `Authorization: Bearer <jwt>`
//! (resolves to `HttpServiceAuth::Bearer` after OAuth client-
//! credentials or managed-identity exchange).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// ARM endpoint host — `management.azure.com` for the public
    /// cloud, sovereign-cloud hosts otherwise.
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Azure subscription scope. Required for resource-level reads.
    pub subscription_id: String,
    /// Optional resource-group scope. Empty = subscription-wide.
    #[serde(default)]
    pub resource_group: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// ARM deployment (one run of a template / bicep module).
    Deployment,
    /// Deployment Stack (the newer ARM construct managing groups of
    /// resources with deny-assignments + cleanup).
    DeploymentStack,
    /// Resource scope owned by a deployment.
    Resource,
    /// Bicep module published to an ACR registry.
    Module,
    /// Module-registry endpoint (Azure Container Registry hosting
    /// `br:` references).
    ModuleRegistry,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Deployment,
        Self::DeploymentStack,
        Self::Resource,
        Self::Module,
        Self::ModuleRegistry,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Deployment      => "subscriptions/{sub}/resourcegroups/{rg}/providers/Microsoft.Resources/deployments",
            Self::DeploymentStack => "subscriptions/{sub}/resourcegroups/{rg}/providers/Microsoft.Resources/deploymentStacks",
            Self::Resource        => "subscriptions/{sub}/resources",
            Self::Module          => "subscriptions/{sub}/resourcegroups/{rg}/providers/Microsoft.ContainerRegistry/registries",
            Self::ModuleRegistry  => "subscriptions/{sub}/resourcegroups/{rg}/providers/Microsoft.ContainerRegistry/registries",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Deployment      => Some("Run"),
            Self::DeploymentStack => Some("Environment"),
            Self::Resource        => Some("Resource"),
            Self::Module          => Some("Package"),
            Self::ModuleRegistry  => Some("Registry"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("bicep transport: {0}")]
    Transport(String),
    #[error("bicep http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("azure auth rejected: {0}")]
    AuthRejected(String),
    #[error("azure throttled (retry after {retry_after_secs}s)")]
    Throttled { retry_after_secs: u32 },
    #[error("bicep payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_5() {
        assert_eq!(ObjectType::ALL.len(), 5);
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-iac-bicep",
    category: "iac",
    vendor: "bicep",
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
        assert_eq!(ObjectType::Deployment.rest_path(), "subscriptions/{sub}/resourcegroups/{rg}/providers/Microsoft.Resources/deployments");
        assert_eq!(ObjectType::DeploymentStack.rest_path(), "subscriptions/{sub}/resourcegroups/{rg}/providers/Microsoft.Resources/deploymentStacks");
        assert_eq!(ObjectType::Resource.rest_path(), "subscriptions/{sub}/resources");
        assert_eq!(ObjectType::Module.rest_path(), "subscriptions/{sub}/resourcegroups/{rg}/providers/Microsoft.ContainerRegistry/registries");
        assert_eq!(ObjectType::ModuleRegistry.rest_path(), "subscriptions/{sub}/resourcegroups/{rg}/providers/Microsoft.ContainerRegistry/registries");
        assert_eq!(ObjectType::Deployment.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::DeploymentStack.asset_kind(), Some("Environment"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Module.asset_kind(), Some("Package"));
        assert_eq!(ObjectType::ModuleRegistry.asset_kind(), Some("Registry"));
    }
}
