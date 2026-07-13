//! # product-cleo — Cleo Harmony / VLTrader product-fndn.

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
    Mailbox, Action, Trigger, Schedule, Certificate, Application, Audit,
}
impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Mailbox, Self::Action, Self::Trigger, Self::Schedule,
        Self::Certificate, Self::Application, Self::Audit,
    ];
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Mailbox     => "api/mailboxes",
            Self::Action      => "api/actions",
            Self::Trigger     => "api/triggers",
            Self::Schedule    => "api/schedules",
            Self::Certificate => "api/certificates",
            Self::Application => "api/applications",
            Self::Audit       => "api/audit/events",
        }
    }
    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Mailbox     => Some("Endpoint"),
            Self::Action      => Some("Action"),
            Self::Trigger     => Some("Trigger"),
            Self::Schedule    => Some("Schedule"),
            Self::Certificate => Some("Secret"),
            Self::Application => Some("Application"),
            Self::Audit       => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("cleo transport: {0}")] Transport(String),
    #[error("cleo http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("cleo auth rejected: {0}")] AuthRejected(String),
    #[error("cleo payload decode: {0}")] DecodeFailed(String),
}

#[cfg(test)]
mod tests { use super::*; #[test] fn all_covers_7() { assert_eq!(ObjectType::ALL.len(), 7); } }


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-mftr-cleo",
    category: "mftr",
    vendor: "cleo",
    object_kinds: &[],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Transferable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Transfer],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
