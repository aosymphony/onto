//! # vendor-airflow
//!
//! Vendor-fndn crate for **Apache Airflow** — DAG-oriented
//! workflow scheduler with REST API at `/api/v1/*` (Airflow 2.x) or
//! `/api/v2/*` (Airflow 3.x). DAG/Task/DagRun/Connection map to AO
//! WorkflowKinds Definition / Task / Run / Connection.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

/// Airflow connection parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Base URL of the Airflow webserver, e.g.
    /// `https://airflow.example.com`.
    pub base_url: String,
    /// Per-request timeout in seconds.
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
}

fn default_timeout_secs() -> u64 { 30 }

/// Airflow-specific failure modes.
#[derive(Debug, Error)]
pub enum Error {
    #[error("airflow discoverer not yet implemented: {0}")]
    NotYetImplemented(&'static str),
    #[error("airflow transport error: {0}")]
    Transport(String),
    #[error("airflow http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("airflow auth rejected: {0}")]
    Auth(String),
    #[error("airflow auth mode unsupported: {0}")]
    AuthMode(&'static str),
    #[error("airflow schema parse error: {0}")]
    Schema(String),
    #[error("unsupported airflow version: {0}")]
    Unsupported(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-airflow",
    category: "wf",
    vendor: "airflow",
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
