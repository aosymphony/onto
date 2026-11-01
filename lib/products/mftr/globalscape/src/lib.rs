//! # product-globalscape — Fortra GlobalScape EFT product-fndn.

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
        assert_eq!(ObjectType::Site.rest_path(), "admin/api/sites");
        assert_eq!(ObjectType::EventRule.rest_path(), "admin/api/sites/{site}/eventrules");
        assert_eq!(ObjectType::User.rest_path(), "admin/api/sites/{site}/users");
        assert_eq!(ObjectType::Group.rest_path(), "admin/api/sites/{site}/groups");
        assert_eq!(ObjectType::Audit.rest_path(), "admin/api/audit/events");
        assert_eq!(ObjectType::Site.asset_kind(), Some("Endpoint"));
        assert_eq!(ObjectType::EventRule.asset_kind(), Some("Flow"));
        assert_eq!(ObjectType::User.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Group.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Audit.asset_kind(), Some("Event"));
    }
}
