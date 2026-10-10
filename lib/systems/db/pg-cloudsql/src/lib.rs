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
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Emittable, asif_entity::KnownCapability::Protectable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Emit, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: u16 = 5432;
        assert_eq!(default_port(), expect);
        let expect: String = "postgres".into();
        assert_eq!(default_admin(), expect);
    }
}
