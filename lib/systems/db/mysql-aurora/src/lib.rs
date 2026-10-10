//! # product-mysql-aurora
//!
//! Vendor: AWS (hosting an AWS-engineered MySQL-compatible engine).
//! Product-fndn crate for **AWS Aurora MySQL** — wire-
//! compatible with MySQL but storage-decoupled (6-way replicated
//! Aurora storage layer). Distinct product line from on-prem
//! [`product-mysql`] and from sibling cloud-hosted MySQL flavours
//! ([`product-mysql-azureflex`], [`product-mysql-cloudsql`],
//! [`product-mysql-rds`]).
//!
//! Identity is the AWS DB cluster id + cluster endpoint hostname;
//! the AWS region is required for control-plane operations
//! (`create-db-cluster-snapshot`, `describe-db-cluster-snapshots`).
//! Backup model is cluster-snapshot via the RDS API (snapshots
//! live inside Aurora storage and can only be restored within
//! AWS) plus mysqldump against the writer or reader endpoint —
//! mode dispatch lives in the extractor.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Aurora DB cluster identifier (e.g. `prod-aurora-1`).
    pub cluster_id: String,
    /// Cluster (writer) endpoint FQDN — e.g.
    /// `prod-aurora-1.cluster-abc123.us-east-1.rds.amazonaws.com`.
    /// Aurora also exposes reader endpoints
    /// (`...cluster-ro-...`); operators wanting reader-replica
    /// access set that hostname here.
    pub cluster_endpoint: String,
    /// MySQL port at the cluster endpoint (default 3306).
    #[serde(default = "default_port")]
    pub port: u16,
    /// AWS region (e.g. `us-east-1`). Optional — falls back to
    /// the AWS CLI's configured default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aws_region: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

fn default_port() -> u16 {
    3306
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Aurora returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("mysqldump failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MysqldumpFailed {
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
    id: "ontos-db-mysql-aurora",
    category: "db",
    vendor: "mysql-aurora",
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
        let expect: u16 = 3306;
        assert_eq!(default_port(), expect);
    }
}
