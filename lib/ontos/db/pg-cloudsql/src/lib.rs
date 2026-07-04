//! # product-pg-cloudsql
//!
//! Vendor: Google Cloud (hosting Postgres). Product-fndn
//! crate for **GCP Cloud SQL for Postgres**. Distinct product
//! line from on-prem [`product-postgres`] and from sibling
//! cloud-hosted Postgres flavours ([`product-pg-aurora`],
//! [`product-pg-flexible`], [`product-pg-rds`]).
//!
//! Identity is the Cloud SQL instance name + GCP project + region
//! + endpoint. Backup model is `gcloud sql backups create`
//! (managed snapshot in Cloud SQL's storage) plus pg_dump against
//! the endpoint (Auth Proxy or public IP) — mode dispatch lives
//! in the extractor.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cloud SQL instance name (GCP-scoped, not a hostname).
    pub instance_name: String,
    /// GCP project id. Optional — gcloud picks up the active
    /// project when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// GCP region (e.g. `us-central1`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Connection endpoint for pg_dump — typically the public IP
    /// or the Cloud SQL Auth Proxy unix-socket / loopback host.
    #[serde(default)]
    pub instance_endpoint: String,
    /// Postgres port (default 5432).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Database name (when extraction is database-scoped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database: Option<String>,

    /// Postgres username (Cloud SQL's superuser is `postgres`).
    #[serde(default = "default_admin")]
    pub username: String,
    /// Password (passed via PGPASSWORD env, never on argv).
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

fn default_port() -> u16 {
    5432
}

fn default_admin() -> String {
    "postgres".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Cloud SQL returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("pg_dump failed ({phase}): exit={exit_code}, stderr={stderr}")]
    PgDumpFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("gcloud failed ({phase}): exit={exit_code}, stderr={stderr}")]
    GcloudFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-pg-cloudsql",
    category: "db",
    vendor: "pg-cloudsql",
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Database)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Emittable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Emit, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
