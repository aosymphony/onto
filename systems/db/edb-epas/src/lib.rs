//! # product-edb-epas
//!
//! Vendor: EnterpriseDB. Product-foundation crate for **EDB
//! Postgres Advanced Server (EPAS)** — Oracle-compatible
//! Postgres distribution. Discovered via `psql` / `pg_dump`
//! (Postgres-compatible) plus EDB-specific package introspection.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::ExecutorKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// EPAS DSN — `postgres://user[:pass]@host:port/dbname`
    /// (Postgres wire protocol).
    pub dsn: String,
    #[serde(default)]
    pub schemas: Vec<String>,
    #[serde(default)]
    pub executor: ExecutorKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    Function,
    Procedure,
    Trigger,
    View,
    /// EPAS Oracle-compat package — `CREATE PACKAGE` /
    /// `CREATE PACKAGE BODY`. Sourced from `edb_package` /
    /// `edb_package_body` system tables.
    Package,
    /// EPAS Oracle-compat synonym. Sourced from `pg_synonym` /
    /// `dba_synonyms`.
    Synonym,
}

impl ObjectKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ObjectKind::Function => "function",
            ObjectKind::Procedure => "procedure",
            ObjectKind::Trigger => "trigger",
            ObjectKind::View => "view",
            ObjectKind::Package => "package",
            ObjectKind::Synonym => "synonym",
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("psql command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
}
