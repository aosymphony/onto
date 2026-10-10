//! # product-salt
//!
//! Product-fndn crate for **VMware/Broadcom SaltStack**.
//! Discovery operates against the `salt-api` REST surface at
//! `<base>/`, `/login`, `/run`, `/jobs` (cherrypy or `rest_cherrypy`
//! module).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// External-auth backend — pam / ldap / file / etc.
    #[serde(default = "default_eauth")]
    pub eauth: String,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_eauth() -> String { "pam".into() }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Minion, State, Pillar, Grain, Job, Schedule, Reactor,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Minion, Self::State, Self::Pillar, Self::Grain,
        Self::Job, Self::Schedule, Self::Reactor,
    ];

    pub fn salt_function(&self) -> &'static str {
        match self {
            Self::Minion   => "manage.up",
            Self::State    => "state.show_top",
            Self::Pillar   => "pillar.items",
            Self::Grain    => "grains.items",
            Self::Job      => "saltutil.running",
            Self::Schedule => "schedule.list",
            Self::Reactor  => "reactor.list",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Minion   => Some("Server"),
            Self::State    => Some("Definition"),
            Self::Pillar   => Some("Config"),
            Self::Grain    => Some("Attribute"),
            Self::Job      => Some("Run"),
            Self::Schedule => Some("Schedule"),
            Self::Reactor  => Some("Trigger"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("salt transport: {0}")]
    Transport(String),
    #[error("salt http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("salt auth rejected: {0}")]
    AuthRejected(String),
    #[error("salt payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_7() { assert_eq!(ObjectType::ALL.len(), 7); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cm-salt",
    category: "cm",
    vendor: "salt",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Orchestrate],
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
        let expect: String = "pam".into();
        assert_eq!(default_eauth(), expect);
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
        assert_eq!(ObjectType::Minion.asset_kind(), Some("Server"));
        assert_eq!(ObjectType::State.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Pillar.asset_kind(), Some("Config"));
        assert_eq!(ObjectType::Grain.asset_kind(), Some("Attribute"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Reactor.asset_kind(), Some("Trigger"));
    }
}
