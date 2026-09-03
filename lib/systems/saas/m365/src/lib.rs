//! # product-m365
//!
//! Vendor: Microsoft. Product-fndn crate for Microsoft 365 —
//! the SaaS workloads (Exchange Online, OneDrive, SharePoint, Teams)
//! accessed via the Microsoft Graph API. Native auth is Azure AD
//! application (OAuth2 client-credentials with `tenant_id` for the
//! token endpoint).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

/// Microsoft 365 connection / Graph-API config.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Graph API base URL.
    #[serde(default = "default_graph_url")]
    pub base_url: String,
    /// OAuth2 client-credentials (Azure AD app registration).
    pub auth: Auth,
    /// Azure AD tenant id (used for token endpoint URL).
    pub tenant_id: String,
    /// Azure AD token-endpoint base.
    #[serde(default = "default_auth_url")]
    pub auth_url: String,
    /// Workloads to enumerate / back up.
    #[serde(default = "default_workloads")]
    pub workloads: Vec<Workload>,
    /// Max items per page in Graph API pagination.
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    /// Concurrent user backups.
    #[serde(default = "default_concurrent")]
    pub concurrent_users: u32,
}

fn default_graph_url() -> String { "https://graph.microsoft.com/v1.0".into() }
fn default_auth_url() -> String { "https://login.microsoftonline.com".into() }
fn default_workloads() -> Vec<Workload> {
    vec![Workload::Exchange, Workload::OneDrive, Workload::SharePoint]
}
fn default_page_size() -> u32 { 100 }
fn default_concurrent() -> u32 { 4 }

/// M365 workload — closed enum of vendor-native object families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Workload {
    Exchange,
    OneDrive,
    SharePoint,
    Teams,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("auth failed: {0}")]
    AuthFailed(String),
    #[error("tenant not found: {0}")]
    TenantNotFound(String),
    #[error("user not found: {0}")]
    UserNotFound(String),
    #[error("rate limited: retry after {retry_after_secs}s")]
    RateLimited { retry_after_secs: u32 },
    #[error("graph API: {status} {message}")]
    GraphApi { status: u16, message: String },
    #[error("transport: {0}")]
    Transport(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-saas-m365",
    category: "saas",
    vendor: "m365",
    object_kinds: &[],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate],
    links: &[],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: Vec<Workload> = vec![Workload::Exchange, Workload::OneDrive, Workload::SharePoint];
        assert_eq!(default_workloads(), expect);
        let expect: String = "https://graph.microsoft.com/v1.0".into();
        assert_eq!(default_graph_url(), expect);
        let expect: String = "https://login.microsoftonline.com".into();
        assert_eq!(default_auth_url(), expect);
        let expect: u32 = 100;
        assert_eq!(default_page_size(), expect);
        let expect: u32 = 4;
        assert_eq!(default_concurrent(), expect);
    }
}
