//! # product-ibm-rpa
//!
//! Vendor: IBM. IBM Robotic Process Automation is the rebrand of
//! WDG Automation, a Brazilian RPA vendor IBM acquired in mid-2020.
//! Marketed as part of IBM's "automation fndn" alongside IBM
//! Cloud Pak for Business Automation.
//!
//! REST API: IBM RPA Server at `<base>/v1.0/...`. Auth: Bearer token
//! obtained via `/v1.0/account/authenticate` (username + password +
//! tenant). The discoverer accepts a pre-issued access token.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// IBM RPA server base URL.
    pub base_url: String,
    /// IBM RPA tenant code (required for the authenticate endpoint;
    /// optional once a Bearer token is in hand).
    #[serde(default)]
    pub tenant_code: Option<String>,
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
    /// Project — top-level container for bot definitions.
    Project,
    /// Bot definition (Wal script).
    Bot,
    /// Execution of a bot.
    BotRun,
    /// Schedule binding a bot to a trigger.
    Schedule,
    /// Trigger (event-based).
    Trigger,
    /// Tenant — multi-tenant boundary.
    Tenant,
    /// Resource — credential / connection / asset.
    Resource,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Project, Self::Bot, Self::BotRun,
        Self::Schedule, Self::Trigger, Self::Tenant, Self::Resource,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Project  => Some("Scope"),
            Self::Bot      => Some("Definition"),
            Self::BotRun   => Some("Run"),
            Self::Schedule => Some("Calendar"),
            Self::Trigger  => Some("Event"),
            Self::Tenant   => Some("Scope"),
            Self::Resource => Some("Connection"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")] Transport(String),
    #[error("http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("auth: {0}")] Auth(String),
    #[error("schema: {0}")] Schema(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-rpa-ibm-rpa",
    category: "rpa",
    vendor: "ibm-rpa",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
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
        assert_eq!(ObjectType::Project.asset_kind(), Some("Scope"));
        assert_eq!(ObjectType::Bot.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::BotRun.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Tenant.asset_kind(), Some("Scope"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Connection"));
    }
}
