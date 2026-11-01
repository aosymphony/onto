//! # product-kibana
//!
//! Product-fndn crate for **Elastic Kibana** (also targets
//! OpenSearch Dashboards via shape compatibility). REST is at
//! `<base>/api/saved_objects/` and ancillary surfaces.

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
    /// Kibana space scope. Empty = "default".
    #[serde(default)]
    pub space: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Space, Dashboard, Visualization, Lens, IndexPattern,
    SavedSearch, Map, Alert, Action, Role,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Space, Self::Dashboard, Self::Visualization, Self::Lens,
        Self::IndexPattern, Self::SavedSearch, Self::Map, Self::Alert,
        Self::Action, Self::Role,
    ];

    pub fn saved_object_type(&self) -> &'static str {
        match self {
            Self::Space         => "space",
            Self::Dashboard     => "dashboard",
            Self::Visualization => "visualization",
            Self::Lens          => "lens",
            Self::IndexPattern  => "index-pattern",
            Self::SavedSearch   => "search",
            Self::Map           => "map",
            Self::Alert         => "alert",
            Self::Action        => "action",
            Self::Role          => "role",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Space         => Some("Tenant"),
            Self::Dashboard     => Some("Dashboard"),
            Self::Visualization => Some("Panel"),
            Self::Lens          => Some("Panel"),
            Self::IndexPattern  => Some("Schema"),
            Self::SavedSearch   => Some("Query"),
            Self::Map           => Some("Map"),
            Self::Alert         => Some("Alert"),
            Self::Action        => Some("Channel"),
            Self::Role          => Some("Role"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("kibana transport: {0}")]
    Transport(String),
    #[error("kibana http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("kibana auth rejected: {0}")]
    AuthRejected(String),
    #[error("kibana payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_10() { assert_eq!(ObjectType::ALL.len(), 10); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-obsv-kibana",
    category: "obsv",
    vendor: "kibana",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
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
        assert_eq!(ObjectType::Space.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Dashboard.asset_kind(), Some("Dashboard"));
        assert_eq!(ObjectType::Visualization.asset_kind(), Some("Panel"));
        assert_eq!(ObjectType::Lens.asset_kind(), Some("Panel"));
        assert_eq!(ObjectType::IndexPattern.asset_kind(), Some("Schema"));
        assert_eq!(ObjectType::SavedSearch.asset_kind(), Some("Query"));
        assert_eq!(ObjectType::Map.asset_kind(), Some("Map"));
        assert_eq!(ObjectType::Alert.asset_kind(), Some("Alert"));
        assert_eq!(ObjectType::Action.asset_kind(), Some("Channel"));
        assert_eq!(ObjectType::Role.asset_kind(), Some("Role"));
    }
}
