//! # product-oracle
//!
//! Vendor: Oracle Corporation. Product-foundation crate for
//! **Oracle Database** — discovered via `sqlplus` / `expdp`.
//! DSN form `oracle://user[:pass]@host:port/SID` (or `/SERVICE`
//! for service-name-style addresses).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::ExecutorKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Oracle DSN — `oracle://user[:pass]@host:port/SID`.
    pub dsn: String,
    /// Schemas to discover. Empty = all non-system.
    #[serde(default)]
    pub schemas: Vec<String>,
    #[serde(default)]
    pub executor: ExecutorKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("sqlplus command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
    #[error("JSON: {0}")]
    Json(String),
}
