//! # product-globalscape — Fortra GlobalScape EFT product-fndn.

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
pub enum ObjectType { Site, EventRule, User, Group, Audit }
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Site, Self::EventRule, Self::User, Self::Group, Self::Audit,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Site      => "admin/api/sites",
            Self::EventRule => "admin/api/sites/{site}/eventrules",
            Self::User      => "admin/api/sites/{site}/users",
            Self::Group     => "admin/api/sites/{site}/groups",
            Self::Audit     => "admin/api/audit/events",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Site      => Some("Endpoint"),
            Self::EventRule => Some("Flow"),
            Self::User      => Some("Identity"),
            Self::Group     => Some("Group"),
            Self::Audit     => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("globalscape transport: {0}")] Transport(String),
    #[error("globalscape http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("globalscape auth rejected: {0}")] AuthRejected(String),
    #[error("globalscape payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_5() { assert_eq!(ObjectType::ALL.len(), 5); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-globalscape",
    category: "mftr",
    vendor: "globalscape",
    object_kinds: &[],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Transferable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Transfer],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
