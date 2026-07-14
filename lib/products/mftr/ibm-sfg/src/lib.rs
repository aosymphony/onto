//! # product-ibm-sfg — IBM Sterling File Gateway product-fndn.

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
pub enum ObjectType {
    Partner, Mailbox, RoutingChannel, BusinessProcess, FileCatalogEntry, Audit,
}
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Partner, Self::Mailbox, Self::RoutingChannel,
        Self::BusinessProcess, Self::FileCatalogEntry, Self::Audit,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Partner          => "B2BAPIs/svc/communities",
            Self::Mailbox          => "B2BAPIs/svc/mailboxes",
            Self::RoutingChannel   => "B2BAPIs/svc/routingchanneltemplates",
            Self::BusinessProcess  => "B2BAPIs/svc/businessprocessdefinitions",
            Self::FileCatalogEntry => "B2BAPIs/svc/filegateway/arrivedfiles",
            Self::Audit            => "B2BAPIs/svc/audit/events",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Partner          => Some("Partner"),
            Self::Mailbox          => Some("Endpoint"),
            Self::RoutingChannel   => Some("Channel"),
            Self::BusinessProcess  => Some("Flow"),
            Self::FileCatalogEntry => Some("File"),
            Self::Audit            => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("ibm-sfg transport: {0}")] Transport(String),
    #[error("ibm-sfg http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("ibm-sfg auth rejected: {0}")] AuthRejected(String),
    #[error("ibm-sfg payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_6() { assert_eq!(ObjectType::ALL.len(), 6); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-ibm-sfg",
    category: "mftr",
    vendor: "ibm-sfg",
    object_kinds: &[],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Transferable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Transfer],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
