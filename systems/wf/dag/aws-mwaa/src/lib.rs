//! # product-aws-mwaa
//!
//! Vendor-foundation crate for **Amazon Managed Workflows for Apache
//! Airflow (MWAA)** — AWS's managed Airflow service. Same two-layer
//! pattern as Astro / Cloud Composer:
//!
//! 1. **MWAA control plane** at
//!    `https://airflow.<region>.amazonaws.com/...` — enumerates MWAA
//!    environments + tags + their `WebserverUrl`.
//! 2. **Per-environment Airflow REST** — every MWAA env runs the
//!    standard Airflow webserver under a CLI-issued web token.
//!    Delegate to `dsc-lib-systems-wf-dag-airflow`.
//!
//! Auth: AWS SigV4 with IAM credentials. `HttpServiceAuth` doesn't
//! natively model SigV4 yet — the discoverer adapter is expected to
//! sign the request out-of-band; the credential carrier here is
//! the canonical `HttpServiceAuth::ApiKey { key }` (interpreted as
//! "use the ambient AWS credential chain when key is empty, else use
//! `AKID:secret` colon-separated"). Bearer mode is unsupported.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use foundation_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// AWS region (e.g. `us-east-1`, `eu-central-1`).
    pub region: String,
    /// AWS account id — optional, derived from STS if missing.
    #[serde(default)]
    pub account_id: Option<String>,
    /// Optional MWAA environment name to scope discovery. Empty =
    /// enumerate all environments in the region.
    #[serde(default)]
    pub environment_name: Option<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// MWAA environment row.
    Environment,
    /// CLI authentication token bound to an environment (issuance event).
    CliToken,
    /// Web-login token (issuance event).
    WebLoginToken,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Environment, Self::CliToken, Self::WebLoginToken,
    ];

    /// MWAA control-plane action name (POST to the regional MWAA
    /// endpoint with X-Amz-Target = "Mwaa.<Action>").
    pub fn action_name(&self) -> &'static str {
        match self {
            Self::Environment   => "ListEnvironments",
            Self::CliToken      => "CreateCliToken",
            Self::WebLoginToken => "CreateWebLoginToken",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Environment   => Some("Definition"),
            Self::CliToken      => Some("Identity"),
            Self::WebLoginToken => Some("Identity"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("mwaa transport: {0}")] Transport(String),
    #[error("mwaa http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("mwaa auth rejected: {0}")] AuthRejected(String),
    #[error("mwaa sigv4 sign failed: {0}")] SigV4Failed(String),
}
