//! # vendor-iwa
//!
//! Vendor-foundation crate for **IBM Workload Automation (IWA)** —
//! formerly Tivoli Workload Scheduler (TWS). REST API V2 (IWA 10.2+)
//! served by the Master Domain Manager (MDM) on HTTPS port 31116.
//!
//! Note: response-model structs (JobStreamSummary, PlanSummary, etc.)
//! remain in the discoverer crate — this foundation crate only
//! ships the configuration / auth / error vocabulary.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

/// IWA connection parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Base URL of the IWA MDM, e.g.
    /// `https://iwa.example.com:31116`.
    pub base_url: String,
    /// Per-request timeout in seconds.
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
}

fn default_timeout_secs() -> u64 { 30 }

/// IWA-specific errors.
#[derive(Debug, Error)]
pub enum Error {
    #[error("iwa transport error: {0}")]
    Transport(String),
    #[error("iwa http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("iwa auth rejected: {0}")]
    Auth(String),
    #[error("iwa auth mode unsupported: {0}")]
    AuthMode(&'static str),
    #[error("iwa schema parse error: {0}")]
    Schema(String),
}
