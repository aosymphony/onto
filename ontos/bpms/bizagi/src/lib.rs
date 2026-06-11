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

pub use fndn_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
