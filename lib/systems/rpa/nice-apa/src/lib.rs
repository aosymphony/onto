//! # product-nice-apa
//!
//! Vendor: NICE Ltd. NICE Advanced Process Automation (APA) is the
//! RPA component of NICE's customer-engagement platform. Strong
//! presence in contact-center automation (NEVA — NICE Employee
//! Virtual Attendant — is the attended-RPA branding; NICE Automation
//! Studio is the unattended-RPA orchestrator).
//!
//! REST API: NICE Automation Studio at `<base>/AutomationStudio/api/`.
//! Auth: token-based (operator generates a long-lived API token from
//! Automation Studio admin).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// NICE Automation Studio URL, e.g.
    /// `https://nice.example.com`. The crate appends
    /// `/AutomationStudio/api/...` itself.
    pub base_url: String,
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
    /// Automation definition (workflow).
    Automation,
    /// Schedule binding an automation to a time/event trigger.
    Schedule,
    /// Robot — the running automation instance.
    Robot,
    /// Queue — pending work items routed to robots.
    Queue,
    /// User of NICE Automation Studio.
    User,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Automation, Self::Schedule, Self::Robot,
        Self::Queue, Self::User,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Automation => Some("Definition"),
            Self::Schedule   => Some("Calendar"),
            Self::Robot      => Some("Agent"),
            Self::Queue      => Some("Queue"),
            Self::User       => Some("Identity"),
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
    id: "ontos-rpa-nice-apa",
    category: "rpa",
    vendor: "nice-apa",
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
        assert_eq!(ObjectType::Automation.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Calendar"));
        assert_eq!(ObjectType::Robot.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::Queue.asset_kind(), Some("Queue"));
        assert_eq!(ObjectType::User.asset_kind(), Some("Identity"));
    }
}
