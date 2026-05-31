//! # product-db2
//!
//! Vendor: IBM. Product-foundation crate for **IBM Db2** —
//! discovered via the `db2` Command Line Processor (CLP).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::ExecutorKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Db2 DSN — `db2://user[:pass]@host:port/DBNAME`.
    pub dsn: String,
    /// Schemas to discover. Empty = all non-system
    /// (excludes SYSIBM/SYSCAT/SYSSTAT/SYSPROC etc.).
    #[serde(default)]
    pub schemas: Vec<String>,
    #[serde(default)]
    pub executor: ExecutorKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("db2 command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
}
