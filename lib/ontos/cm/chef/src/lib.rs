//! # product-chef
//!
//! Product-fndn crate for **Progress Chef Infra Server** + the
//! sibling **Chef Automate** service. Auth is the Chef API client
//! protocol (signed requests with the user's private key) or a Bearer
//! token to Chef Automate's API surface.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::Workflow(fnas_asset::WorkflowKind::Definition))],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Orchestratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Orchestrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
