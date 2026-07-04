//! # product-splunk
//!
//! Product-fndn crate for **Cisco Splunk**. Discovery operates
//! against the Splunk REST API at `<base>/servicesNS/{user}/{app}/...`.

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
    id: "ontos-obsy-splunk",
    category: "obsy",
    vendor: "splunk",
    object_kinds: &[],
    capabilities: &[fndn_asset::KnownCapability::Discoverable],
    actions: &[fndn_asset::KnownAction::Discover],
    links: &[],
}}
