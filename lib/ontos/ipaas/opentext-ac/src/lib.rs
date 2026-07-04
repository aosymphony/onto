//! # vendor-opentext-ac
//!
//! Vendor-fndn crate for **OpenText Application Center (AC)** —
//! the content-management companion to OpenText Operations
//! Orchestration. Operators publish reusable content packs to AC;
//! OO Central pulls them down for execution.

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
    Application, Workflow, Step, Schedule, Run,
    Resource, Variable, Trigger,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Application, Self::Workflow, Self::Step, Self::Schedule,
        Self::Run, Self::Resource, Self::Variable, Self::Trigger,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Application => "ac/rest/v1/applications",
            Self::Workflow    => "ac/rest/v1/workflows",
            Self::Step        => "ac/rest/v1/steps",
            Self::Schedule    => "ac/rest/v1/schedules",
            Self::Run         => "ac/rest/v1/runs",
            Self::Resource    => "ac/rest/v1/resources",
            Self::Variable    => "ac/rest/v1/variables",
            Self::Trigger     => "ac/rest/v1/triggers",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Application => Some("Definition"),
            Self::Workflow    => Some("Definition"),
            Self::Step        => Some("Task"),
            Self::Schedule    => Some("Schedule"),
            Self::Run         => Some("Run"),
            Self::Resource    => Some("Resource"),
            Self::Variable    => Some("Variable"),
            Self::Trigger     => Some("Event"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("opentext-ac transport: {0}")] Transport(String),
    #[error("opentext-ac http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("opentext-ac auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-ipaas-opentext-ac",
    category: "ipaas",
    vendor: "opentext-ac",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
