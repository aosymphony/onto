//! # product-solarwinds — SolarWinds Serv-U MFTR product-fndn.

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
        assert_eq!(ObjectType::Domain.rest_path(), "rhinosoft/management/domains");
        assert_eq!(ObjectType::Event.rest_path(), "rhinosoft/management/domains/{domain}/events");
        assert_eq!(ObjectType::User.rest_path(), "rhinosoft/management/domains/{domain}/users");
        assert_eq!(ObjectType::Group.rest_path(), "rhinosoft/management/domains/{domain}/groups");
        assert_eq!(ObjectType::Audit.rest_path(), "rhinosoft/management/audit");
        assert_eq!(ObjectType::Domain.asset_kind(), Some("Endpoint"));
        assert_eq!(ObjectType::Event.asset_kind(), Some("Flow"));
        assert_eq!(ObjectType::User.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Group.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Audit.asset_kind(), Some("Event"));
    }
}
