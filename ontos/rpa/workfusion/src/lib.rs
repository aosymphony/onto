//! # product-workfusion
//!
//! Vendor: WorkFusion. RPA + intelligent document processing platform
//! with a strong financial-services footprint (KYC/AML automations
//! are the flagship use cases). The management plane is the
//! WorkFusion Control Tower; the REST API sits at
//! `<base>/api/...`. Auth is Bearer (a long-lived API token issued
//! from Control Tower).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// WorkFusion Control Tower base URL.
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
    /// Business process definition.
    Process,
    /// Bot (WorkFusion's term for an automation worker).
    Bot,
    /// Job — running instance of a process.
    Job,
    /// Workgroup (assignment of bots to processes).
    Workgroup,
    /// Data-exchange endpoint (data source / sink for a process).
    DataExchange,
    /// Business-step (action node within a process).
    BusinessStep,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Process, Self::Bot, Self::Job,
        Self::Workgroup, Self::DataExchange, Self::BusinessStep,
    ];

    /// REST path under `<base>/api/`.
    pub fn rest_suffix(&self) -> &'static str {
        match self {
            Self::Process      => "api/processes",
            Self::Bot          => "api/bots",
            Self::Job          => "api/jobs",
            Self::Workgroup    => "api/workgroups",
            Self::DataExchange => "api/data-exchanges",
            Self::BusinessStep => "api/business-steps",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Process      => Some("Definition"),
            Self::Bot          => Some("Agent"),
            Self::Job          => Some("Run"),
            Self::Workgroup    => Some("NodeGroup"),
            Self::DataExchange => Some("Connection"),
            Self::BusinessStep => Some("Task"),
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
    id: "ontos-rpa-workfusion",
    category: "rpa",
    vendor: "workfusion",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
