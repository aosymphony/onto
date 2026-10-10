//! # product-gcp-cloud-composer
//!
//! Vendor-fndn crate for **Google Cloud Composer** — GCP's
//! managed Apache Airflow service. Same two-layer pattern as Astro:
//!
//! 1. **Composer control plane** at
//!    `https://composer.googleapis.com/v1/projects/{project}/locations/{location}/environments`
//!    — enumerates environments + their config.
//! 2. **Per-environment Airflow REST** — each environment exposes a
//!    standard Airflow webserver URL (`airflowUri` field). Delegate
//!    to `disc-lib-systems-wf-dag-airflow`.
//!
//! Auth: GCP OAuth2 with a service-account access token —
//! `HttpServiceAuth::OAuth2 { access_token, … }`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Composer API base. Default `https://composer.googleapis.com`.
    #[serde(default = "default_base_url")]
    pub base_url: String,
    /// GCP project id.
    pub project: String,
    /// GCP location (region) — `us-central1`, `europe-west1`, etc.
    /// Use `-` to enumerate all regions in one call.
    #[serde(default = "default_location")]
    pub location: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_base_url() -> String { "https://composer.googleapis.com".to_string() }
fn default_location() -> String { "-".to_string() }
fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// Composer environment (= one managed Airflow installation).
    Environment,
    /// Long-running operation against an environment (create/update/delete).
    Operation,
    /// User workloads config attached to the environment.
    UserWorkload,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Environment, Self::Operation, Self::UserWorkload,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Environment  => "v1/projects/{project}/locations/{location}/environments",
            Self::Operation    => "v1/projects/{project}/locations/{location}/operations",
            Self::UserWorkload => "v1/projects/{project}/locations/{location}/environments/{env}/workloads",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Environment  => Some("Definition"),
            Self::Operation    => Some("Run"),
            Self::UserWorkload => Some("Task"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("cloud-composer transport: {0}")] Transport(String),
    #[error("cloud-composer http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("cloud-composer auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-gcp-cloud-composer",
    category: "wf",
    vendor: "gcp-cloud-composer",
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
        let expect: String = "https://composer.googleapis.com".to_string();
        assert_eq!(default_base_url(), expect);
        let expect: String = "-".to_string();
        assert_eq!(default_location(), expect);
        let expect: u64 = 30;
        assert_eq!(default_timeout_secs(), expect);
    }
}

#[cfg(test)]
mod mapping_pins {
    //! Pin the per-variant mappings: a deleted match arm or a
    //! blanked return must fail here, not surface as a wrong
    //! REST call or a missing asset kind downstream.
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Environment.rest_path(), "v1/projects/{project}/locations/{location}/environments");
        assert_eq!(ObjectType::Operation.rest_path(), "v1/projects/{project}/locations/{location}/operations");
        assert_eq!(ObjectType::UserWorkload.rest_path(), "v1/projects/{project}/locations/{location}/environments/{env}/workloads");
        assert_eq!(ObjectType::Environment.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Operation.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::UserWorkload.asset_kind(), Some("Task"));
    }
}
