//! # product-gcp-identity-platform
//!
//! GCP Identity Platform (formerly Firebase Authentication for backend; 
//! same engine). Tenant or project-level identity. Auth via GCP service 
//! account or Application Default Credentials. Notable: Project / Tenant 
//! / Provider (email, Google, Microsoft, Apple, GitHub, etc.) / MFA 
//! Provider / Anonymous Auth.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    ServiceAccount { key_file: PathBuf },
    Adc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant_id: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("gcp-identity-platform API returned HTTP {status}: {message}")]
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
    id: "ontos-idp-gcp-identity-platform",
    category: "idp",
    vendor: "gcp-identity-platform",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[],
}}
