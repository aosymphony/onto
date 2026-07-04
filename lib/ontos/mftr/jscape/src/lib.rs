//! # product-jscape — Redwood JSCAPE MFTR Server product-fndn.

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
pub enum ObjectType { Trigger, TransferAction, Domain, User, Service, Audit }
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Trigger, Self::TransferAction, Self::Domain,
        Self::User, Self::Service, Self::Audit,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Trigger        => "rest/api/v1/triggers",
            Self::TransferAction => "rest/api/v1/transfer-actions",
            Self::Domain         => "rest/api/v1/domains",
            Self::User           => "rest/api/v1/users",
            Self::Service        => "rest/api/v1/services",
            Self::Audit          => "rest/api/v1/audit/events",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Trigger        => Some("Trigger"),
            Self::TransferAction => Some("Action"),
            Self::Domain         => Some("Tenant"),
            Self::User           => Some("Identity"),
            Self::Service        => Some("Endpoint"),
            Self::Audit          => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("jscape transport: {0}")] Transport(String),
    #[error("jscape http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("jscape auth rejected: {0}")] AuthRejected(String),
    #[error("jscape payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_6() { assert_eq!(ObjectType::ALL.len(), 6); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-jscape",
    category: "mftr",
    vendor: "jscape",
    object_kinds: &[],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Transferable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Transfer],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
