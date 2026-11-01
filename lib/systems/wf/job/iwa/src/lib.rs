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

pub use iasf_entity::HttpServiceAuth as Auth;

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
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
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
