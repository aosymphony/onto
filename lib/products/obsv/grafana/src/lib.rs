//! # product-grafana
//!
//! Product-fndn crate for **Grafana Labs Grafana** (OSS, Cloud,
//! Enterprise). REST is at `<base>/api/`. Auth is Bearer token (API
//! key or service-account token) or Basic.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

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
    id: "ontos-obsv-grafana",
    category: "obsv",
    vendor: "grafana",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[],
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
        assert_eq!(ObjectType::Organization.rest_path(), "api/orgs");
        assert_eq!(ObjectType::Folder.rest_path(), "api/folders");
        assert_eq!(ObjectType::Dashboard.rest_path(), "api/search?type=dash-db");
        assert_eq!(ObjectType::Datasource.rest_path(), "api/datasources");
        assert_eq!(ObjectType::AlertRule.rest_path(), "api/v1/provisioning/alert-rules");
        assert_eq!(ObjectType::ContactPoint.rest_path(), "api/v1/provisioning/contact-points");
        assert_eq!(ObjectType::NotificationPolicy.rest_path(), "api/v1/provisioning/policies");
        assert_eq!(ObjectType::Team.rest_path(), "api/teams/search");
        assert_eq!(ObjectType::ServiceAccount.rest_path(), "api/serviceaccounts/search");
        assert_eq!(ObjectType::Annotation.rest_path(), "api/annotations");
        assert_eq!(ObjectType::Organization.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Folder.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Dashboard.asset_kind(), Some("Dashboard"));
        assert_eq!(ObjectType::Datasource.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::AlertRule.asset_kind(), Some("Alert"));
        assert_eq!(ObjectType::ContactPoint.asset_kind(), Some("Channel"));
        assert_eq!(ObjectType::NotificationPolicy.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::Team.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::ServiceAccount.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Annotation.asset_kind(), Some("Event"));
    }
}
