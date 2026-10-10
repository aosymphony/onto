//! # product-splunk
//!
//! Product-fndn crate for **Cisco Splunk**. Discovery operates
//! against the Splunk REST API at `<base>/servicesNS/{user}/{app}/...`.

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
    /// Splunk user scope — usually `nobody` for app-shared objects.
    #[serde(default = "default_user")]
    pub user: String,
    /// Splunk app scope — `search` for the default app.
    #[serde(default = "default_app")]
    pub app: String,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_user() -> String { "nobody".into() }
fn default_app() -> String { "search".into() }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    App, SavedSearch, Dashboard, Alert, Macro,
    Lookup, Index, Role, User,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::App, Self::SavedSearch, Self::Dashboard, Self::Alert,
        Self::Macro, Self::Lookup, Self::Index, Self::Role, Self::User,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::App         => "services/apps/local",
            Self::SavedSearch => "servicesNS/{user}/{app}/saved/searches",
            Self::Dashboard   => "servicesNS/{user}/{app}/data/ui/views",
            Self::Alert       => "servicesNS/{user}/{app}/alerts/fired_alerts",
            Self::Macro       => "servicesNS/{user}/{app}/configs/conf-macros",
            Self::Lookup      => "servicesNS/{user}/{app}/data/lookup-table-files",
            Self::Index       => "services/data/indexes",
            Self::Role        => "services/authorization/roles",
            Self::User        => "services/authentication/users",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::App         => Some("Application"),
            Self::SavedSearch => Some("Query"),
            Self::Dashboard   => Some("Dashboard"),
            Self::Alert       => Some("Alert"),
            Self::Macro       => Some("Definition"),
            Self::Lookup      => Some("Reference"),
            Self::Index       => Some("Store"),
            Self::Role        => Some("Role"),
            Self::User        => Some("Identity"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("splunk transport: {0}")]
    Transport(String),
    #[error("splunk http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("splunk auth rejected: {0}")]
    AuthRejected(String),
    #[error("splunk payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_9() { assert_eq!(ObjectType::ALL.len(), 9); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-obsv-splunk",
    category: "obsv",
    vendor: "splunk",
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
        let expect: String = "nobody".into();
        assert_eq!(default_user(), expect);
        let expect: String = "search".into();
        assert_eq!(default_app(), expect);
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
        assert_eq!(ObjectType::App.rest_path(), "services/apps/local");
        assert_eq!(ObjectType::SavedSearch.rest_path(), "servicesNS/{user}/{app}/saved/searches");
        assert_eq!(ObjectType::Dashboard.rest_path(), "servicesNS/{user}/{app}/data/ui/views");
        assert_eq!(ObjectType::Alert.rest_path(), "servicesNS/{user}/{app}/alerts/fired_alerts");
        assert_eq!(ObjectType::Macro.rest_path(), "servicesNS/{user}/{app}/configs/conf-macros");
        assert_eq!(ObjectType::Lookup.rest_path(), "servicesNS/{user}/{app}/data/lookup-table-files");
        assert_eq!(ObjectType::Index.rest_path(), "services/data/indexes");
        assert_eq!(ObjectType::Role.rest_path(), "services/authorization/roles");
        assert_eq!(ObjectType::User.rest_path(), "services/authentication/users");
        assert_eq!(ObjectType::App.asset_kind(), Some("Application"));
        assert_eq!(ObjectType::SavedSearch.asset_kind(), Some("Query"));
        assert_eq!(ObjectType::Dashboard.asset_kind(), Some("Dashboard"));
        assert_eq!(ObjectType::Alert.asset_kind(), Some("Alert"));
        assert_eq!(ObjectType::Macro.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Lookup.asset_kind(), Some("Reference"));
        assert_eq!(ObjectType::Index.asset_kind(), Some("Store"));
        assert_eq!(ObjectType::Role.asset_kind(), Some("Role"));
        assert_eq!(ObjectType::User.asset_kind(), Some("Identity"));
    }
}
