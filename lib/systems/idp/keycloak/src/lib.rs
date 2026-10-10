//! # product-keycloak
//!
//! Keycloak (Red Hat / IBM-stewarded open-source IdP). Self-hosted. 
//! Realm-scoped — each realm is an independent IdP context. URL: 
//! https://<keycloak>/realms/<realm>. Auth via admin OAuth2 client + 
//! admin user, or Service-Account-Enabled clients. Notable: Realm / 
//! Client / User / Group / Role / Identity-Provider (federation) / 
//! Authentication-Flow / Required-Action.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Admin user OAuth2 password grant (legacy).
    AdminPassword { username: String, password_env: String, client_id: String },
    /// Service-account-enabled client (preferred for backend integrations).
    ServiceAccountClient { client_id: String, client_secret_env: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Keycloak base URL — `https://<host>`.
    pub base_url: String,
    /// Realm name (each realm is an independent IdP).
    pub realm: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("keycloak API returned HTTP {status}: {message}")]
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
    id: "ontos-idp-keycloak",
    category: "idp",
    vendor: "keycloak",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[],
}}
