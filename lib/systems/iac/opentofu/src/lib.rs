//! # product-opentofu
//!
//! Product-fndn crate for **OpenTofu** — the Linux-Fndn
//! fork of Terraform. No vendor-managed control plane; discovery
//! operates against the local working tree, plus the remote-state
//! HTTP backend (per the OpenTofu RFC) or any terraform-compatible
//! storage backend (S3, Azure Blob, GCS, Consul).
//!
//! Auth is backend-dependent; the `Auth` alias covers the most
//! common shapes (Bearer token for HTTP backend, IAM creds for
//! cloud backends).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Working-tree root, OR the remote-state HTTP backend address.
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Backend type — "local", "http", "s3", "azurerm", "gcs",
    /// "consul", "kubernetes", "pg", etc.
    #[serde(default = "default_backend")]
    pub backend: String,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_backend() -> String { "local".into() }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Workspace,
    State,
    Module,
    Provider,
    Backend,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Workspace,
        Self::State,
        Self::Module,
        Self::Provider,
        Self::Backend,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Workspace => Some("Environment"),
            Self::State     => Some("State"),
            Self::Module    => Some("Package"),
            Self::Provider  => Some("Capability"),
            Self::Backend   => Some("Storage"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("opentofu transport: {0}")]
    Transport(String),
    #[error("opentofu http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("opentofu auth rejected: {0}")]
    AuthRejected(String),
    #[error("opentofu backend error: {0}")]
    BackendError(String),
    #[error("opentofu payload decode: {0}")]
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
    id: "ontos-iac-opentofu",
    category: "iac",
    vendor: "opentofu",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Orchestrate],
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
        let expect: String = "local".into();
        assert_eq!(default_backend(), expect);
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
        assert_eq!(ObjectType::Workspace.asset_kind(), Some("Environment"));
        assert_eq!(ObjectType::State.asset_kind(), Some("State"));
        assert_eq!(ObjectType::Module.asset_kind(), Some("Package"));
        assert_eq!(ObjectType::Provider.asset_kind(), Some("Capability"));
        assert_eq!(ObjectType::Backend.asset_kind(), Some("Storage"));
    }
}
