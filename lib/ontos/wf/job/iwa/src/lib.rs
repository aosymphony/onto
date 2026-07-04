//! # vendor-iwa
//!
//! Vendor-fndn crate for **IBM Workload Automation (IWA)** —
//! formerly Tivoli Workload Scheduler (TWS). REST API V2 (IWA 10.2+)
//! served by the Master Domain Manager (MDM) on HTTPS port 31116.
//!
//! Note: response-model structs (JobStreamSummary, PlanSummary, etc.)
//! remain in the discoverer crate — this fndn crate only
//! ships the configuration / auth / error vocabulary.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

/// IWA connection parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Base URL of the IWA MDM, e.g.
    /// `https://iwa.example.com:31116`.
    pub base_url: String,
    /// Per-request timeout in seconds.
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
}

fn default_timeout_secs() -> u64 { 30 }

/// IWA-specific errors.
#[derive(Debug, Error)]
pub enum Error {
    #[error("iwa transport error: {0}")]
    Transport(String),
    #[error("iwa http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("iwa auth rejected: {0}")]
    Auth(String),
    #[error("iwa auth mode unsupported: {0}")]
    AuthMode(&'static str),
    #[error("iwa schema parse error: {0}")]
    Schema(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-job-iwa",
    category: "wf",
    vendor: "iwa",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Schedulable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Schedule, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
