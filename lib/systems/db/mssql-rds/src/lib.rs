//! # product-mssql-rds
//!
//! Vendor: AWS (hosting Microsoft SQL Server). Product-fndn
//! crate for **AWS RDS for SQL Server**. Distinct product line from
//! on-prem [`product-mssql`] and from Azure-hosted SQL flavours
//! ([`product-mssql-azure`], [`product-mssql-managed-instance`]).
//!
//! Identity is the AWS DB instance id + RDS endpoint hostname;
//! the AWS region is required for control-plane operations
//! (`describe-db-snapshots`, `create-db-snapshot`). Backup model
//! is `msdb.dbo.rds_backup_database` to S3 — `s3_bucket` /
//! `s3_prefix` are backup-job knobs, not identity, and stay in
//! the extractor's `RdsSqlBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Auth {
    /// SQL auth — username + password against the RDS endpoint.
    #[default]
    Sql,
    /// AWS IAM database authentication.
    Iam,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// AWS DB instance identifier (e.g. `appdb-prod`).
    pub instance_id: String,
    /// RDS instance endpoint FQDN (e.g.
    /// `appdb-prod.cluster-xyz.us-east-1.rds.amazonaws.com`).
    /// Required for the SQL data plane.
    #[serde(default)]
    pub instance_endpoint: String,
    /// SQL Server port (default 1433).
    #[serde(default = "default_port")]
    pub port: u16,
    /// AWS region. Optional — falls back to the AWS CLI's
    /// configured default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aws_region: Option<String>,

    #[serde(default)]
    pub auth: Auth,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

fn default_port() -> u16 {
    1433
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("RDS returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("sqlcmd failed ({phase}): exit={exit_code}, stderr={stderr}")]
    SqlcmdFailed {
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
    id: "ontos-db-mssql-rds",
    category: "db",
    vendor: "mssql-rds",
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
        let expect: u16 = 1433;
        assert_eq!(default_port(), expect);
    }
}
