//! # product-kestra
//!
//! Vendor-fndn crate for **Kestra** — open-source YAML-based
//! workflow orchestrator from Kestra (France-headquartered;
//! DACH-relevant in the EU data-platform landscape).
//!
//! REST API base: `<base>/api/v1/...`. Auth: Basic (OSS) or Bearer
//! (Kestra Enterprise Edition with token auth).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    /// Kestra tenant id — required only for the EE multi-tenant
    /// topology; OSS Kestra ignores it.
    #[serde(default)]
    pub tenant: Option<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Flow, Execution, Trigger, Template, Namespace,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Flow, Self::Execution, Self::Trigger,
        Self::Template, Self::Namespace,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Flow      => "api/v1/flows",
            Self::Execution => "api/v1/executions",
            Self::Trigger   => "api/v1/triggers",
            Self::Template  => "api/v1/templates",
            Self::Namespace => "api/v1/namespaces",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Flow      => Some("Definition"),
            Self::Execution => Some("Run"),
            Self::Trigger   => Some("Event"),
            Self::Template  => Some("Definition"),
            Self::Namespace => Some("Scope"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("kestra transport: {0}")] Transport(String),
    #[error("kestra http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("kestra auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-kestra",
    category: "wf",
    vendor: "kestra",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Schedulable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Schedule, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
