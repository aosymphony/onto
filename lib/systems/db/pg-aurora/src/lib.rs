//! # product-pg-aurora
//!
//! Vendor: AWS (hosting an AWS-engineered Postgres-compatible
//! engine). Product-fndn crate for **AWS Aurora Postgres** —
//! wire-compatible with Postgres but storage-decoupled (6-way
//! replicated Aurora storage layer). Distinct product line from
//! on-prem [`product-postgres`] and from sibling cloud-hosted
//! Postgres flavours ([`product-pg-cloudsql`],
//! [`product-pg-flexible`], [`product-pg-rds`]).
//!
//! Identity is the AWS DB cluster id + cluster (writer)
//! endpoint hostname + optional reader endpoint; the AWS region
//! is required for control-plane operations
//! (`create-db-cluster-snapshot`, `describe-db-cluster-snapshots`).
//! Backup model is cluster snapshot via the RDS API plus pg_dump
//! against the writer or reader endpoint — mode dispatch lives
//! in the extractor.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Aurora DB cluster identifier (e.g. `mycluster`).
    pub cluster_id: String,
    /// Cluster (writer) endpoint FQDN — e.g.
    /// `mycluster.cluster-XYZ.us-east-1.rds.amazonaws.com`.
    pub cluster_endpoint: String,
    /// Reader endpoint (optional — routes to read replicas).
    /// Operators wanting offload-from-primary set this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reader_endpoint: Option<String>,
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

fn default_admin() -> String {
    "postgres".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Aurora returned HTTP {status}: {message}")]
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
    id: "ontos-db-pg-aurora",
    category: "db",
    vendor: "pg-aurora",
    object_kinds: &[fnas_asset::AssetKind::Data(fnas_asset::DataKind::Database)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Emittable, fnas_asset::KnownCapability::Protectable, fnas_asset::KnownCapability::Migratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Emit, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Migrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "postgres".into();
        assert_eq!(default_admin(), expect);
    }
}
