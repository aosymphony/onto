//! # product-perses
//!
//! Product-fndn crate for **CNCF Perses** — the CNCF dashboard-
//! as-code standard. REST at `<base>/api/v1/`.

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
    #[serde(default)]
    pub project: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Project, Dashboard, Datasource, Variable, EphemeralDashboard,
    GlobalDatasource, GlobalVariable, Role, RoleBinding,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Project, Self::Dashboard, Self::Datasource, Self::Variable,
        Self::EphemeralDashboard, Self::GlobalDatasource, Self::GlobalVariable,
        Self::Role, Self::RoleBinding,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Project            => "api/v1/projects",
            Self::Dashboard          => "api/v1/projects/{project}/dashboards",
            Self::Datasource         => "api/v1/projects/{project}/datasources",
            Self::Variable           => "api/v1/projects/{project}/variables",
            Self::EphemeralDashboard => "api/v1/projects/{project}/ephemeraldashboards",
            Self::GlobalDatasource   => "api/v1/globaldatasources",
            Self::GlobalVariable     => "api/v1/globalvariables",
            Self::Role               => "api/v1/projects/{project}/roles",
            Self::RoleBinding        => "api/v1/projects/{project}/rolebindings",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Project            => Some("Project"),
            Self::Dashboard          => Some("Dashboard"),
            Self::Datasource         => Some("Connection"),
            Self::Variable           => Some("Parameter"),
            Self::EphemeralDashboard => Some("Dashboard"),
            Self::GlobalDatasource   => Some("Connection"),
            Self::GlobalVariable     => Some("Parameter"),
            Self::Role               => Some("Role"),
            Self::RoleBinding        => Some("Grant"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("perses transport: {0}")]
    Transport(String),
    #[error("perses http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("perses auth rejected: {0}")]
    AuthRejected(String),
    #[error("perses payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_9() { assert_eq!(ObjectType::ALL.len(), 9); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-obsv-perses",
    category: "obsv",
    vendor: "perses",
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
        assert_eq!(ObjectType::Project.rest_path(), "api/v1/projects");
        assert_eq!(ObjectType::Dashboard.rest_path(), "api/v1/projects/{project}/dashboards");
        assert_eq!(ObjectType::Datasource.rest_path(), "api/v1/projects/{project}/datasources");
        assert_eq!(ObjectType::Variable.rest_path(), "api/v1/projects/{project}/variables");
        assert_eq!(ObjectType::EphemeralDashboard.rest_path(), "api/v1/projects/{project}/ephemeraldashboards");
        assert_eq!(ObjectType::GlobalDatasource.rest_path(), "api/v1/globaldatasources");
        assert_eq!(ObjectType::GlobalVariable.rest_path(), "api/v1/globalvariables");
        assert_eq!(ObjectType::Role.rest_path(), "api/v1/projects/{project}/roles");
        assert_eq!(ObjectType::RoleBinding.rest_path(), "api/v1/projects/{project}/rolebindings");
        assert_eq!(ObjectType::Project.asset_kind(), Some("Project"));
        assert_eq!(ObjectType::Dashboard.asset_kind(), Some("Dashboard"));
        assert_eq!(ObjectType::Datasource.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Parameter"));
        assert_eq!(ObjectType::EphemeralDashboard.asset_kind(), Some("Dashboard"));
        assert_eq!(ObjectType::GlobalDatasource.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::GlobalVariable.asset_kind(), Some("Parameter"));
        assert_eq!(ObjectType::Role.asset_kind(), Some("Role"));
        assert_eq!(ObjectType::RoleBinding.asset_kind(), Some("Grant"));
    }
}
