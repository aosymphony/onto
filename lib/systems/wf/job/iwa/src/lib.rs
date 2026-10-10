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

pub use asif_entity::HttpServiceAuth as Auth;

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
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate],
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
