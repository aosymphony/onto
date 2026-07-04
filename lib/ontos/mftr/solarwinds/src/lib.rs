//! # product-solarwinds — SolarWinds Serv-U MFTR product-fndn.

#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;
pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")] pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)] pub include_object_types: Vec<ObjectType>,
}
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType { Domain, Event, User, Group, Audit }
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Domain, Self::Event, Self::User, Self::Group, Self::Audit,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Domain => "rhinosoft/management/domains",
            Self::Event  => "rhinosoft/management/domains/{domain}/events",
            Self::User   => "rhinosoft/management/domains/{domain}/users",
            Self::Group  => "rhinosoft/management/domains/{domain}/groups",
            Self::Audit  => "rhinosoft/management/audit",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Domain => Some("Endpoint"),
            Self::Event  => Some("Flow"),
            Self::User   => Some("Identity"),
            Self::Group  => Some("Group"),
            Self::Audit  => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("solarwinds transport: {0}")] Transport(String),
    #[error("solarwinds http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("solarwinds auth rejected: {0}")] AuthRejected(String),
    #[error("solarwinds payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_5() { assert_eq!(ObjectType::ALL.len(), 5); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-solarwinds",
    category: "mftr",
    vendor: "solarwinds",
    object_kinds: &[],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Transferable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Transfer],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
