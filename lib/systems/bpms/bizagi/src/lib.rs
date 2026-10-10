//! # product-bizagi
//!
//! Vendor: Bizagi. Low-code BPM platform — Modeler (process design),
//! Studio (development), Engine (execution). Bizagi Automation Service
//! is the cloud SaaS offering.
//!
//! REST API: OData over `<base>/odata/data/` for entities and
//! `<base>/odata/api/` for workflow operations. Auth: Bearer (OAuth2
//! against the Bizagi identity endpoint) or Basic for self-hosted.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    /// Bizagi project name — multi-project deployments need this to
    /// scope reads.
    #[serde(default)]
    pub project: Option<String>,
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
    /// Process definition.
    Process,
    /// Case (running process instance).
    Case,
    /// Task / activity within a case.
    Task,
    /// Entity (data model object — Bizagi is entity-centric).
    Entity,
    /// Application (top-level container).
    Application,
    /// User role / position.
    Role,
    /// Form definition attached to a task.
    Form,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Process, Self::Case, Self::Task,
        Self::Entity, Self::Application, Self::Role, Self::Form,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Process     => Some("Definition"),
            Self::Case        => Some("Run"),
            Self::Task        => Some("Task"),
            Self::Entity      => Some("Definition"),
            Self::Application => Some("Definition"),
            Self::Role        => Some("Identity"),
            Self::Form        => Some("Task"),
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
    id: "ontos-bpms-bizagi",
    category: "bpms",
    vendor: "bizagi",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Orchestrate],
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
        assert_eq!(ObjectType::Process.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Case.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Task.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Entity.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Application.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Role.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Form.asset_kind(), Some("Task"));
    }
}
