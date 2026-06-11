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
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Database)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Emittable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Emit, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
