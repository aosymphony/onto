//! # product-ping-identity
//!
//! Ping Identity (Thoma Bravo PE-owned, merged with ForgeRock 2023). 
//! Enterprise IdP — strong presence in regulated industries. Products: 
//! PingFederate (federation), PingOne (cloud SSO), PingDirectory (LDAP), 
//! PingAccess (web access mgmt), PingAuthorize (fine-grained authz). 
//! Identity is product + environment ID + region.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PingProduct {
    #[default]
    PingOne,
    PingFederate,
    PingDirectory,
    PingAccess,
    PingAuthorize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// PingOne / PingFederate OAuth2 client-credentials.
    ClientCredentials { client_id: String, client_secret_env: String },
    /// PingFederate admin native auth (legacy).
    AdminNative { username: String, password_env: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Product variant — affects API surface.
    pub product: PingProduct,
    /// Environment / cluster identifier.
    pub environment_id: String,
    /// Region (PingOne — `na`, `eu`, `ca`, `ap`).
    pub region: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("ping-identity API returned HTTP {status}: {message}")]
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
    id: "ontos-idp-ping-identity",
    category: "idp",
    vendor: "ping-identity",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[],
}}
