//! # product-onelogin
//!
//! OneLogin (One Identity / Quest acquired 2021). Cloud IdP — competes 
//! with Okta in mid-market. Subdomain.onelogin.com. APIs: client_id + 
//! client_secret OAuth2 + region (US/EU).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    ClientCredentials { client_id: String, client_secret_env: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Subdomain (`<sub>.onelogin.com`).
    pub subdomain: String,
    /// Region — `us` (`api.us.onelogin.com`) or `eu`
    /// (`api.eu.onelogin.com`).
    pub region: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("onelogin API returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("rate limit hit on `{endpoint}` — retry after {retry_after_secs}s")]
    RateLimit { endpoint: String, retry_after_secs: u64 },
    #[error("user `{user}` not found")]
    UserNotFound { user: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-idp-onelogin",
    category: "idp",
    vendor: "onelogin",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[],
}}
