//! # product-axway — Axway SecureTransport / MFTR product-fndn.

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
}
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Account, Partner, TransferSite, TransferFlow,
    TransferAction, Schedule, Certificate, Audit,
}
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Account, Self::Partner, Self::TransferSite, Self::TransferFlow,
        Self::TransferAction, Self::Schedule, Self::Certificate, Self::Audit,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Account        => "api/v2/accounts",
            Self::Partner        => "api/v2/partners",
            Self::TransferSite   => "api/v2/transferSites",
            Self::TransferFlow   => "api/v2/transferFlows",
            Self::TransferAction => "api/v2/transferActions",
            Self::Schedule       => "api/v2/schedules",
            Self::Certificate    => "api/v2/certificates",
            Self::Audit          => "api/v2/auditEvents",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Account        => Some("Identity"),
            Self::Partner        => Some("Partner"),
            Self::TransferSite   => Some("Endpoint"),
            Self::TransferFlow   => Some("Flow"),
            Self::TransferAction => Some("Action"),
            Self::Schedule       => Some("Schedule"),
            Self::Certificate    => Some("Secret"),
            Self::Audit          => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("axway transport: {0}")]      Transport(String),
    #[error("axway http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("axway auth rejected: {0}")]  AuthRejected(String),
    #[error("axway payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_8() { assert_eq!(ObjectType::ALL.len(), 8); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-axway",
    category: "mftr",
    vendor: "axway",
    object_kinds: &[],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Transferable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Transfer],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
