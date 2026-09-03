//! # product-nintex
//!
//! Vendor: Nintex. Combines two heritages — the original Nintex
//! Workflow Cloud and the K2 BPM platform (Nintex acquired K2 in
//! 2020 and folded it into Nintex Automation Cloud).
//!
//! REST API: `https://api.nintex.io/...` (Public API for the modern
//! cloud surface). Auth: Bearer (Nintex API key issued from the
//! Nintex Cloud admin portal).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Default `https://api.nintex.io`.
    #[serde(default = "default_base_url")]
    pub base_url: String,
    /// Nintex tenant id — required for multi-tenant subscriptions.
    #[serde(default)]
    pub tenant: Option<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_base_url() -> String { "https://api.nintex.io".to_string() }
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Workflow,
    WorkflowInstance,
    Task,
    Form,
    Connection,
    Connector,
    /// Heritage K2 SmartObject — still surfaced by Nintex Automation
    /// Cloud for tenants that migrated from K2.
    SmartObject,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Workflow, Self::WorkflowInstance, Self::Task,
        Self::Form, Self::Connection, Self::Connector,
        Self::SmartObject,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Workflow         => Some("Definition"),
            Self::WorkflowInstance => Some("Run"),
            Self::Task             => Some("Task"),
            Self::Form             => Some("Task"),
            Self::Connection       => Some("Connection"),
            Self::Connector        => Some("Connection"),
            Self::SmartObject      => Some("Definition"),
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
    id: "ontos-bpms-nintex",
    category: "bpms",
    vendor: "nintex",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "https://api.nintex.io".to_string();
        assert_eq!(default_base_url(), expect);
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
        assert_eq!(ObjectType::Workflow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::WorkflowInstance.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Task.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Form.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Connection.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::Connector.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::SmartObject.asset_kind(), Some("Definition"));
    }
}
