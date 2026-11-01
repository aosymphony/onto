//! # product-cleo — Cleo Harmony / VLTrader product-fndn.

#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;
pub use iasf_entity::HttpServiceAuth as Auth;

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
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Transferable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Transfer],
    links: &[iasf_entity::RelationshipKind::HostedOn],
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
        assert_eq!(ObjectType::Mailbox.rest_path(), "api/mailboxes");
        assert_eq!(ObjectType::Action.rest_path(), "api/actions");
        assert_eq!(ObjectType::Trigger.rest_path(), "api/triggers");
        assert_eq!(ObjectType::Schedule.rest_path(), "api/schedules");
        assert_eq!(ObjectType::Certificate.rest_path(), "api/certificates");
        assert_eq!(ObjectType::Application.rest_path(), "api/applications");
        assert_eq!(ObjectType::Audit.rest_path(), "api/audit/events");
        assert_eq!(ObjectType::Mailbox.asset_kind(), Some("Endpoint"));
        assert_eq!(ObjectType::Action.asset_kind(), Some("Action"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Trigger"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Certificate.asset_kind(), Some("Secret"));
        assert_eq!(ObjectType::Application.asset_kind(), Some("Application"));
        assert_eq!(ObjectType::Audit.asset_kind(), Some("Event"));
    }
}
