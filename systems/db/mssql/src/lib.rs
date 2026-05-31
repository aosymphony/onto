//! # product-mssql
//!
//! Vendor: Microsoft. Product-foundation crate for **Microsoft
//! SQL Server** — discovered via `sqlcmd` / `bcp`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::ExecutorKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// MSSQL DSN — `mssql://user[:pass]@host:port/DBNAME`.
    pub dsn: String,
    /// Schemas to discover. Empty = all non-system (excludes
    /// `sys`, `INFORMATION_SCHEMA`, etc.).
    #[serde(default)]
    pub schemas: Vec<String>,
    #[serde(default)]
    pub executor: ExecutorKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("sqlcmd command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
}
