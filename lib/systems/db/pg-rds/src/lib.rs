//! # product-pg-rds
//!
//! Vendor: AWS (hosting Postgres). Product-fndn crate for
//! **AWS RDS for Postgres** — single-instance managed Postgres
//! on the RDS control plane (NOT Aurora Postgres — that's a
//! separately-engineered cluster product, see
//! [`product-pg-aurora`]). Distinct product line from on-prem
//! [`product-postgres`] and from Azure-hosted
//! ([`product-pg-flexible`]) / GCP-hosted ([`product-pg-cloudsql`])
//! variants.
//!
//! Identity is the AWS DB instance id + RDS endpoint hostname;
//! the AWS region is required for control-plane operations
//! (`create-db-snapshot`, `describe-db-snapshots`). Backup model
//! is RDS instance snapshot via the AWS API plus pg_dump against
//! the endpoint — mode dispatch lives in the extractor.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// AWS DB instance identifier (e.g. `appdb-prod`).
    pub instance_id: String,
    /// RDS endpoint FQDN.
    #[serde(default)]
    pub instance_endpoint: String,
    /// Postgres port (default 5432).
    #[serde(default = "default_port")]
    pub port: u16,
    /// AWS region (e.g. `us-east-1`). Optional — falls back to
    /// the AWS CLI's configured default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aws_region: Option<String>,
    /// Database name (when extraction is database-scoped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database: Option<String>,

    /// Postgres username (default `postgres`).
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
    #[error("RDS returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("pg_dump failed ({phase}): exit={exit_code}, stderr={stderr}")]
    PgDumpFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("aws CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    AwsCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-pg-rds",
    category: "db",
    vendor: "pg-rds",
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
