//! # ontos-cm-galaxy
//!
//! Product-fndn crate for **Ansible Galaxy** (galaxy_ng, the public
//! galaxy.ansible.com and private hubs) and **Red Hat Automation Hub** —
//! the registry the modules of a playbook come from: namespaces,
//! COLLECTIONS and their versions (a module is addressed by its fully
//! qualified collection name, `namespace.collection.module`), the legacy
//! standalone roles, the repositories/distributions content is served
//! from, and the execution-environment images.
//!
//! REST: `api/galaxy/v3` (collections, namespaces), `api/galaxy/pulp/api/v3`
//! (distributions), `api/galaxy/v3/plugin/execution-environments`, and
//! the legacy `api/v1/roles`. Auth: an API token (Bearer / `Token`) or
//! HTTP Basic.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// The server's base URL (e.g. `https://server.example.com`).
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Limit discovery to one namespace. None = every namespace.
    #[serde(default)]
    pub namespace: Option<String>,
    /// The distribution to read collections from (`published`, `rh-certified`, `community`, …). None = `published`.
    #[serde(default)]
    pub repository: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Namespace, Collection, CollectionVersion, Role, Distribution, ExecutionEnvironment,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Namespace, Self::Collection, Self::CollectionVersion, Self::Role, Self::Distribution, Self::ExecutionEnvironment,
    ];

    /// The collection's path under the base URL.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Namespace => "api/galaxy/v3/namespaces",
            Self::Collection => "api/galaxy/v3/plugin/ansible/content/published/collections/index",
            Self::CollectionVersion => "api/galaxy/v3/plugin/ansible/search/collection-versions",
            Self::Role => "api/v1/roles",
            Self::Distribution => "api/galaxy/pulp/api/v3/distributions/ansible/ansible",
            Self::ExecutionEnvironment => "api/galaxy/v3/plugin/execution-environments/repositories",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Namespace => Some("Tenant"),
            Self::Collection => Some("Project"),
            Self::CollectionVersion => Some("Definition"),
            Self::Role => Some("Definition"),
            Self::Distribution => Some("Service"),
            Self::ExecutionEnvironment => Some("Definition"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("galaxy transport: {0}")]
    Transport(String),
    #[error("galaxy http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("galaxy auth rejected: {0}")]
    AuthRejected(String),
    #[error("galaxy payload decode: {0}")]
    DecodeFailed(String),
}

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cm-galaxy",
    category: "cm",
    vendor: "galaxy",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_covers_every_type() {
        assert_eq!(ObjectType::ALL.len(), 6);
    }
    #[test]
    fn defaults_hold() {
        assert_eq!(default_timeout_secs(), 30);
    }
    /// a deleted match arm or a blanked return fails here, not as a wrong
    /// REST call downstream
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Namespace.rest_path(), "api/galaxy/v3/namespaces");
        assert_eq!(ObjectType::Namespace.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Collection.rest_path(), "api/galaxy/v3/plugin/ansible/content/published/collections/index");
        assert_eq!(ObjectType::Collection.asset_kind(), Some("Project"));
        assert_eq!(ObjectType::CollectionVersion.rest_path(), "api/galaxy/v3/plugin/ansible/search/collection-versions");
        assert_eq!(ObjectType::CollectionVersion.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Role.rest_path(), "api/v1/roles");
        assert_eq!(ObjectType::Role.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Distribution.rest_path(), "api/galaxy/pulp/api/v3/distributions/ansible/ansible");
        assert_eq!(ObjectType::Distribution.asset_kind(), Some("Service"));
        assert_eq!(ObjectType::ExecutionEnvironment.rest_path(), "api/galaxy/v3/plugin/execution-environments/repositories");
        assert_eq!(ObjectType::ExecutionEnvironment.asset_kind(), Some("Definition"));
    }
}
