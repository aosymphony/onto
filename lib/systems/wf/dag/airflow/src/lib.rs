//! # vendor-airflow
//!
//! Vendor-fndn crate for **Apache Airflow** — DAG-oriented
//! workflow scheduler with REST API at `/api/v1/*` (Airflow 2.x) or
//! `/api/v2/*` (Airflow 3.x). DAG/Task/DagRun/Connection map to AO
//! WorkflowKinds Definition / Task / Run / Connection.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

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
