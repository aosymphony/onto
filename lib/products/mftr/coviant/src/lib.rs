//! # product-coviant — Coviant Diplomat MFTR product-fndn.

#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;
pub use fnas_asset::HttpServiceAuth as Auth;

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
pub enum ObjectType { Transaction, Partner, Schedule, Connector, Audit }
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Transaction, Self::Partner, Self::Schedule, Self::Connector, Self::Audit,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Transaction => "diplomat/api/transactions",
            Self::Partner     => "diplomat/api/partners",
            Self::Schedule    => "diplomat/api/schedules",
            Self::Connector   => "diplomat/api/connectors",
            Self::Audit       => "diplomat/api/audit",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Transaction => Some("Flow"),
            Self::Partner     => Some("Partner"),
            Self::Schedule    => Some("Schedule"),
            Self::Connector   => Some("Endpoint"),
            Self::Audit       => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("coviant transport: {0}")] Transport(String),
    #[error("coviant http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("coviant auth rejected: {0}")] AuthRejected(String),
    #[error("coviant payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_5() { assert_eq!(ObjectType::ALL.len(), 5); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-coviant",
    category: "mftr",
    vendor: "coviant",
    object_kinds: &[],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Transferable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Transfer],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
