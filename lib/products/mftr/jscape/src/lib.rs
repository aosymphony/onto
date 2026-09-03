//! # product-jscape — Redwood JSCAPE MFTR Server product-fndn.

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
        assert_eq!(ObjectType::Trigger.rest_path(), "rest/api/v1/triggers");
        assert_eq!(ObjectType::TransferAction.rest_path(), "rest/api/v1/transfer-actions");
        assert_eq!(ObjectType::Domain.rest_path(), "rest/api/v1/domains");
        assert_eq!(ObjectType::User.rest_path(), "rest/api/v1/users");
        assert_eq!(ObjectType::Service.rest_path(), "rest/api/v1/services");
        assert_eq!(ObjectType::Audit.rest_path(), "rest/api/v1/audit/events");
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Trigger"));
        assert_eq!(ObjectType::TransferAction.asset_kind(), Some("Action"));
        assert_eq!(ObjectType::Domain.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::User.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Service.asset_kind(), Some("Endpoint"));
        assert_eq!(ObjectType::Audit.asset_kind(), Some("Event"));
    }
}
