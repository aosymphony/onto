//! # product-mysql-rds
//!
//! Vendor: AWS (hosting MySQL). Product-fndn crate for
//! **AWS RDS for MySQL** — single-instance managed MySQL on the
//! RDS control plane (NOT Aurora MySQL — that's a separately-
//! engineered cluster product, see [`product-mysql-aurora`]).
//! Distinct product line from on-prem [`product-mysql`] and from
//! Azure-hosted ([`product-mysql-azureflex`]) / GCP-hosted
//! ([`product-mysql-cloudsql`]) variants.
//!
//! Identity is the AWS DB instance id + RDS endpoint hostname;
//! the AWS region is required for control-plane operations
//! (`create-db-snapshot`, `describe-db-snapshots`). Backup model
//! is RDS instance snapshot via the AWS API plus mysqldump
//! against the endpoint — mode dispatch lives in the extractor.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// AWS DB instance identifier (e.g. `prod-mysql-1`).
    pub instance_id: String,
    /// RDS endpoint FQDN (e.g.
    /// `prod-mysql-1.cluster-abc123.us-east-1.rds.amazonaws.com`).
    pub instance_endpoint: String,
    /// MySQL port at the endpoint (default 3306).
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
    #[error("RDS returned HTTP {status}: {message}")]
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
    id: "ontos-db-mysql-rds",
    category: "db",
    vendor: "mysql-rds",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Emittable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Emit, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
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
