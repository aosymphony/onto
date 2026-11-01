//! # product-microsoft-entra-id
//!
//! Microsoft Entra ID (formerly Azure Active Directory). Microsoft's 
//! cloud IdP. Tenant identifier: tenant-id (UUID). Auth via OAuth2 
//! client-credentials (service principal) or device code. APIs: 
//! Microsoft Graph (graph.microsoft.com) for users/groups/apps/policies; 
//! Entra-specific endpoints for Conditional Access, Identity Protection, 
//! PIM, B2C/B2B.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

fn default_graph_url() -> String {
    "https://graph.microsoft.com/v1.0".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// OAuth2 client-credentials (service principal).
    ServicePrincipal { client_id: String, client_secret_env: String, tenant_id: String },
    /// Managed identity (when running on Azure compute).
    ManagedIdentity { client_id: Option<String> },
    /// Device-code flow (interactive).
    DeviceCode { client_id: String, tenant_id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Microsoft Graph base URL. Default
    /// `https://graph.microsoft.com/v1.0`.
    #[serde(default = "default_graph_url")]
    pub graph_url: String,
    /// Tenant ID (UUID).
    pub tenant_id: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("microsoft-entra-id API returned HTTP {status}: {message}")]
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
    id: "ontos-idp-microsoft-entra-id",
    category: "idp",
    vendor: "microsoft-entra-id",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "https://graph.microsoft.com/v1.0".into();
        assert_eq!(default_graph_url(), expect);
    }
}
