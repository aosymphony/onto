//! # product-astro
//!
//! Vendor-fndn crate for **Astronomer Astro** — Astronomer's
//! enterprise-grade managed Airflow service. Discovery is two-layer:
//!
//! 1. **Astro control plane** (`api.astronomer.io`) — enumerates
//!    organisations, workspaces, clusters, deployments. Auth: Bearer
//!    (Astronomer API token).
//! 2. **Per-deployment Airflow REST** — each Astro deployment runs a
//!    standard Airflow webserver whose REST API the discoverer can
//!    walk via the `ontos-wf-dag-airflow` crate. The Astro control
//!    plane exposes the per-deployment Airflow URL.
//!
//! This crate models the control-plane layer; deployment-level
//! enumeration delegates to `disc-lib-systems-wf-dag-airflow` keyed
//! by the per-deployment URL.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Astro control-plane URL. Default `https://api.astronomer.io`.
    #[serde(default = "default_base_url")]
    pub base_url: String,
    /// Organisation id to scope discovery to. Empty = all orgs the
    /// token can see.
    #[serde(default)]
    pub organization_id: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_base_url() -> String { "https://api.astronomer.io".to_string() }
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Organization,
    Workspace,
    Cluster,
    Deployment,
    /// User in the Astro tenant.
    User,
    /// API-key / service-account row.
    ApiKey,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Organization, Self::Workspace, Self::Cluster,
        Self::Deployment, Self::User, Self::ApiKey,
    ];

    /// Path suffix on the Astro Public API. `Organization` is
    /// top-level — every other resource is org-scoped and requires
    /// `cfg.organization_id` so the `{org_id}` placeholder can be
    /// substituted. Workspace / Cluster / Deployment live under the
    /// Platform API; User / ApiKey under the IAM API.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Organization => "platform/v1beta1/organizations",
            Self::Workspace    => "platform/v1beta1/organizations/{org_id}/workspaces",
            Self::Cluster      => "platform/v1beta1/organizations/{org_id}/clusters",
            Self::Deployment   => "platform/v1beta1/organizations/{org_id}/deployments",
            Self::User         => "iam/v1beta1/organizations/{org_id}/users",
            Self::ApiKey       => "iam/v1beta1/organizations/{org_id}/tokens",
        }
    }

    /// Whether this resource is org-scoped (needs `{org_id}`
    /// substitution from `Config::organization_id`).
    pub fn is_org_scoped(&self) -> bool {
        !matches!(self, Self::Organization)
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Organization => Some("Scope"),
            Self::Workspace    => Some("Scope"),
            Self::Cluster      => Some("Node"),
            Self::Deployment   => Some("Definition"),
            Self::User         => Some("Identity"),
            Self::ApiKey       => Some("Identity"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("astro transport: {0}")] Transport(String),
    #[error("astro http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("astro auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-astro",
    category: "wf",
    vendor: "astro",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Schedulable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Schedule, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
