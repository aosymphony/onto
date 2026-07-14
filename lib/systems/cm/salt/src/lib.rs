//! # product-salt
//!
//! Product-fndn crate for **VMware/Broadcom SaltStack**.
//! Discovery operates against the `salt-api` REST surface at
//! `<base>/`, `/login`, `/run`, `/jobs` (cherrypy or `rest_cherrypy`
//! module).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fnas_asset::AssetKind::Application(fnas_asset::ApplicationKind::Workflow(fnas_asset::WorkflowKind::Definition))],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Orchestratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Orchestrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
