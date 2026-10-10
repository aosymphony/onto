//! # product-coviant — Coviant Diplomat MFTR product-fndn.

#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;
pub use asif_entity::HttpServiceAuth as Auth;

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
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Transferable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Transfer],
    links: &[asif_entity::RelationshipKind::HostedOn],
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
        assert_eq!(ObjectType::Transaction.rest_path(), "diplomat/api/transactions");
        assert_eq!(ObjectType::Partner.rest_path(), "diplomat/api/partners");
        assert_eq!(ObjectType::Schedule.rest_path(), "diplomat/api/schedules");
        assert_eq!(ObjectType::Connector.rest_path(), "diplomat/api/connectors");
        assert_eq!(ObjectType::Audit.rest_path(), "diplomat/api/audit");
        assert_eq!(ObjectType::Transaction.asset_kind(), Some("Flow"));
        assert_eq!(ObjectType::Partner.asset_kind(), Some("Partner"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Connector.asset_kind(), Some("Endpoint"));
        assert_eq!(ObjectType::Audit.asset_kind(), Some("Event"));
    }
}
