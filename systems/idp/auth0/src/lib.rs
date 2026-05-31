//! # product-auth0
//!
//! Auth0 (Okta-acquired 2021). Developer-focused IdP. Tenant URL: 
//! <tenant>.<region>.auth0.com. Mgmt API via M2M Client Credentials 
//! (OAuth2 client_credentials grant). Notable vocabulary: Tenant / 
//! Application / API / Connection / Rule / Action / Hook (legacy).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Management API M2M token via OAuth2 client_credentials.
    ClientCredentials { client_id: String, client_secret_env: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Tenant URL — `https://<tenant>.<region>.auth0.com`.
    pub tenant_url: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("auth0 API returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("rate limit hit on `{endpoint}` — retry after {retry_after_secs}s")]
    RateLimit { endpoint: String, retry_after_secs: u64 },
    #[error("user `{user}` not found")]
    UserNotFound { user: String },
    #[error("malformed config: {0}")]
    Config(String),
}
