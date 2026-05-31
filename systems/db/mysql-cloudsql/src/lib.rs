//! # product-mysql-cloudsql
//!
//! Vendor: Google Cloud (hosting MySQL). Product-foundation crate
//! for **GCP Cloud SQL for MySQL**. Distinct product line from
//! on-prem [`product-mysql`] and from sibling cloud-hosted MySQL
//! flavours ([`product-mysql-aurora`], [`product-mysql-azureflex`],
//! [`product-mysql-rds`]).
//!
//! Identity is the Cloud SQL instance id + GCP project + endpoint
//! FQDN. Backup model is `gcloud sql backups create` (managed
//! snapshots) plus `gcloud sql export sql` (logical export to
//! GCS). The GCS bucket destination is a backup-job knob, not
//! identity, and stays in the extractor's `CloudSqlMysqlBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cloud SQL instance name (e.g. `prod-mysql-1`).
    pub instance_id: String,
    /// GCP project that owns the instance. Required.
    pub project: String,
    /// Endpoint FQDN (public or private).
    #[serde(default)]
    pub endpoint: String,
    /// MySQL port at the endpoint (default 3306).
    #[serde(default = "default_port")]
    pub port: u16,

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
    #[error("Cloud SQL returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("mysqldump failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MysqldumpFailed {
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
