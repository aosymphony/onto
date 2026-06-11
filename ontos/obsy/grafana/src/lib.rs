//! # product-grafana
//!
//! Product-fndn crate for **Grafana Labs Grafana** (OSS, Cloud,
//! Enterprise). REST is at `<base>/api/`. Auth is Bearer token (API
//! key or service-account token) or Basic.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Grafana org id — defaults to the API key's bound org.
    #[serde(default)]
    pub org_id: Option<u64>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Organization, Folder, Dashboard, Datasource,
    AlertRule, ContactPoint, NotificationPolicy,
    Team, ServiceAccount, Annotation,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Organization, Self::Folder, Self::Dashboard, Self::Datasource,
        Self::AlertRule, Self::ContactPoint, Self::NotificationPolicy,
        Self::Team, Self::ServiceAccount, Self::Annotation,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Organization       => "api/orgs",
            Self::Folder             => "api/folders",
            Self::Dashboard          => "api/search?type=dash-db",
            Self::Datasource         => "api/datasources",
            Self::AlertRule          => "api/v1/provisioning/alert-rules",
            Self::ContactPoint       => "api/v1/provisioning/contact-points",
            Self::NotificationPolicy => "api/v1/provisioning/policies",
            Self::Team               => "api/teams/search",
            Self::ServiceAccount     => "api/serviceaccounts/search",
            Self::Annotation         => "api/annotations",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Organization       => Some("Tenant"),
            Self::Folder             => Some("Group"),
            Self::Dashboard          => Some("Dashboard"),
            Self::Datasource         => Some("Connection"),
            Self::AlertRule          => Some("Alert"),
            Self::ContactPoint       => Some("Channel"),
            Self::NotificationPolicy => Some("Policy"),
            Self::Team               => Some("Group"),
            Self::ServiceAccount     => Some("Identity"),
            Self::Annotation         => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("grafana transport: {0}")]
    Transport(String),
    #[error("grafana http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("grafana auth rejected: {0}")]
    AuthRejected(String),
    #[error("grafana payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_10() { assert_eq!(ObjectType::ALL.len(), 10); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-obsy-grafana",
    category: "obsy",
    vendor: "grafana",
    object_kinds: &[],
    capabilities: &[fndn_asset::KnownCapability::Discoverable],
    actions: &[fndn_asset::KnownAction::Discover],
    links: &[],
}}
