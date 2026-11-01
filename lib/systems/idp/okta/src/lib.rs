//! # product-okta
//!
//! Okta — the dominant enterprise cloud IdP. Universal Directory + AuthN 
//! + AuthZ + lifecycle mgmt + workflows. Org URL: <subdomain>.okta.com. 
//! APIs: SSWS API token (legacy) or OAuth2 with scoped service apps. 
//! Notable vocabulary: Org / Application / Group / User / Policy / 
//! Authentication-Policy / Workflow.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// SSWS API token (legacy long-lived).
    SswsToken { token_env: String },
    /// OAuth2 client-credentials with scoped Service App.
    OAuth2 { client_id: String, client_secret_env: String },
    /// OAuth2 with private-key JWT (preferred).
    PrivateKeyJwt { client_id: String, private_key_file: PathBuf },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Okta org URL — `https://<subdomain>.okta.com`.
    pub org_url: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("okta API returned HTTP {status}: {message}")]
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
    id: "ontos-idp-okta",
    category: "idp",
    vendor: "okta",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[],
}}
