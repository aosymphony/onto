//! # product-gcp-cloud-composer
//!
//! Vendor-foundation crate for **Google Cloud Composer** — GCP's
//! managed Apache Airflow service. Same two-layer pattern as Astro:
//!
//! 1. **Composer control plane** at
//!    `https://composer.googleapis.com/v1/projects/{project}/locations/{location}/environments`
//!    — enumerates environments + their config.
//! 2. **Per-environment Airflow REST** — each environment exposes a
//!    standard Airflow webserver URL (`airflowUri` field). Delegate
//!    to `dsc-lib-systems-wf-dag-airflow`.
//!
//! Auth: GCP OAuth2 with a service-account access token —
//! `HttpServiceAuth::OAuth2 { access_token, … }`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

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
