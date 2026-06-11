//! # product-tibco-bpm
//!
//! Vendor: Cloud Software Group (formerly TIBCO Software). TIBCO BPM
//! Enterprise — the case-management + process-orchestration platform
//! formerly known as TIBCO ActiveMatrix BPM. Still in many large
//! enterprises despite the parent-company transition.
//!
//! REST API: `<base>/bpm/rest/...` (multiple service modules under
//! the BPM Enterprise web app). Auth: OAuth2 Bearer or Basic
//! depending on deployment.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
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
    /// Case definition (the TIBCO BPM case-management primitive).
    Case,
    /// Process template (BPMN process model).
    Process,
    /// Process instance.
    ProcessInstance,
    /// Work item (human task).
    Task,
    /// Application — deployment unit grouping cases/processes.
    Application,
    /// Channel — external connector definition.
    Channel,
    /// Organization (BPM org model).
    Organization,
    /// Resource pool.
    ResourcePool,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Case, Self::Process, Self::ProcessInstance,
        Self::Task, Self::Application, Self::Channel,
        Self::Organization, Self::ResourcePool,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Case            => Some("Definition"),
            Self::Process         => Some("Definition"),
            Self::ProcessInstance => Some("Run"),
            Self::Task            => Some("Task"),
            Self::Application     => Some("Definition"),
            Self::Channel         => Some("Connection"),
            Self::Organization    => Some("Scope"),
            Self::ResourcePool    => Some("NodeGroup"),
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
    id: "ontos-bpms-tibco-bpm",
    category: "bpms",
    vendor: "tibco-bpm",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
