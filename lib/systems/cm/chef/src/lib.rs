//! # product-chef
//!
//! Product-fndn crate for **Progress Chef Infra Server** + the
//! sibling **Chef Automate** service. Auth is the Chef API client
//! protocol (signed requests with the user's private key) or a Bearer
//! token to Chef Automate's API surface.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Chef organisation scope (Infra Server is multi-tenant).
    pub organization: String,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Organization, Node, Cookbook, Role, Environment,
    DataBag, Client, Policy, PolicyGroup,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Organization, Self::Node, Self::Cookbook, Self::Role,
        Self::Environment, Self::DataBag, Self::Client, Self::Policy,
        Self::PolicyGroup,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Organization => "organizations",
            Self::Node         => "organizations/{org}/nodes",
            Self::Cookbook     => "organizations/{org}/cookbooks",
            Self::Role         => "organizations/{org}/roles",
            Self::Environment  => "organizations/{org}/environments",
            Self::DataBag      => "organizations/{org}/data",
            Self::Client       => "organizations/{org}/clients",
            Self::Policy       => "organizations/{org}/policies",
            Self::PolicyGroup  => "organizations/{org}/policy_groups",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Organization => Some("Tenant"),
            Self::Node         => Some("Server"),
            Self::Cookbook     => Some("Package"),
            Self::Role         => Some("Group"),
            Self::Environment  => Some("Environment"),
            Self::DataBag      => Some("Config"),
            Self::Client       => Some("Identity"),
            Self::Policy       => Some("Policy"),
            Self::PolicyGroup  => Some("Group"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("chef transport: {0}")]
    Transport(String),
    #[error("chef http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("chef auth rejected: {0}")]
    AuthRejected(String),
    #[error("chef payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_9() { assert_eq!(ObjectType::ALL.len(), 9); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cm-chef",
    category: "cm",
    vendor: "chef",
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
        assert_eq!(ObjectType::Organization.rest_path(), "organizations");
        assert_eq!(ObjectType::Node.rest_path(), "organizations/{org}/nodes");
        assert_eq!(ObjectType::Cookbook.rest_path(), "organizations/{org}/cookbooks");
        assert_eq!(ObjectType::Role.rest_path(), "organizations/{org}/roles");
        assert_eq!(ObjectType::Environment.rest_path(), "organizations/{org}/environments");
        assert_eq!(ObjectType::DataBag.rest_path(), "organizations/{org}/data");
        assert_eq!(ObjectType::Client.rest_path(), "organizations/{org}/clients");
        assert_eq!(ObjectType::Policy.rest_path(), "organizations/{org}/policies");
        assert_eq!(ObjectType::PolicyGroup.rest_path(), "organizations/{org}/policy_groups");
        assert_eq!(ObjectType::Organization.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Node.asset_kind(), Some("Server"));
        assert_eq!(ObjectType::Cookbook.asset_kind(), Some("Package"));
        assert_eq!(ObjectType::Role.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Environment.asset_kind(), Some("Environment"));
        assert_eq!(ObjectType::DataBag.asset_kind(), Some("Config"));
        assert_eq!(ObjectType::Client.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Policy.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::PolicyGroup.asset_kind(), Some("Group"));
    }
}
