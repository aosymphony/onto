//! # product-google-workspace
//!
//! Vendor: Google. Formerly **G Suite**, rebranded **Google
//! Workspace** in 2020. Sister to [`product-m365`] in role
//! (cross-suite SaaS productivity platform); architecturally
//! quite different (per-API endpoint hosts under `googleapis.com`,
//! OAuth2 Service Account with **Domain-Wide Delegation** as
//! the production-standard auth flow, customer-id + domain
//! identity rather than tenant-id GUID).
//!
//! Notable Workspace vocabulary:
//!   - **Customer ID** — the Cloud Identity / Workspace
//!     customer's stable identifier (looks like `C012abcde`).
//!   - **Primary domain** — e.g. `acme.com` — the domain
//!     attached to the Workspace customer.
//!   - **Service Account + DwD** — a GCP service account
//!     that's been granted Domain-Wide Delegation in the
//!     Workspace admin console; impersonates a user
//!     (typically a super-admin) for Admin SDK calls.
//!   - **Workloads** — Gmail, Drive, Calendar, Contacts,
//!     Chat, Meet, Sites, Forms, Tasks, Keep. Each has its
//!     own API host (`gmail.googleapis.com`,
//!     `www.googleapis.com/drive/v3`, …).
//!
//! Backup model:
//!   - **Gmail** — `messages.list` + `messages.get` paginated;
//!     attachments come down with the message body.
//!   - **Drive** — `files.list` walk + per-file `files.get`
//!     with `alt=media`; native Google Docs / Sheets / Slides
//!     export to MIME types via `files.export`.
//!   - **Calendar** — `events.list` per calendar with
//!     `syncToken` for incremental.
//!   - **Chat / Meet** — Workspace events + recordings via
//!     respective APIs.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// OAuth2 Service Account with **Domain-Wide Delegation**
    /// (the production standard). Impersonates `subject` (a
    /// super-admin user) for Admin SDK calls.
    ServiceAccount {
        /// Path to the GCP service-account JSON key file.
        key_file: PathBuf,
        /// The Workspace user to impersonate (must be a
        /// super-admin for Admin SDK access).
        subject: String,
    },
    /// OAuth2 Authorization Code flow (per-user delegated).
    /// Less common for backup; used for end-user-driven
    /// migration / connector flows.
    OAuth2User {
        client_id: String,
        client_secret_env: String,
        refresh_token_env: String,
    },
}

/// Workspace workloads — closed enum of vendor-native
/// product surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Workload {
    Gmail,
    Drive,
    Calendar,
    Contacts,
    Chat,
    Meet,
    Sites,
    Forms,
    Tasks,
    Keep,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cloud Identity / Workspace customer ID
    /// (e.g. `C012abcde`). Stable across reboots and admin
    /// changes; `my_customer` is also accepted as a self-
    /// reference alias for the calling identity's customer.
    pub customer_id: String,
    /// Primary domain attached to the Workspace customer
    /// (e.g. `acme.com`). Used as the user-suffix for
    /// per-user enumeration.
    pub domain: String,
    pub auth: Auth,
    /// Workloads to enumerate / back up.
    #[serde(default = "default_workloads")]
    pub workloads: Vec<Workload>,
    /// Max items per page in API pagination.
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    /// Concurrent per-user backups.
    #[serde(default = "default_concurrent")]
    pub concurrent_users: u32,
}

fn default_workloads() -> Vec<Workload> {
    vec![Workload::Gmail, Workload::Drive, Workload::Calendar]
}

fn default_page_size() -> u32 {
    500
}

fn default_concurrent() -> u32 {
    4
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Google API returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("rate limit hit on {endpoint} — retry after {retry_after_secs}s")]
    RateLimit {
        endpoint: String,
        retry_after_secs: u64,
    },
    #[error("Domain-Wide Delegation not authorised for subject `{subject}` on customer `{customer_id}`")]
    DwdNotAuthorised {
        customer_id: String,
        subject: String,
    },
    #[error("user `{user}` not found in customer `{customer_id}`")]
    UserNotFound {
        customer_id: String,
        user: String,
    },
    #[error("workload `{workload:?}` not licensed on customer `{customer_id}`")]
    WorkloadNotLicensed {
        customer_id: String,
        workload: Workload,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-saas-google-workspace",
    category: "saas",
    vendor: "google-workspace",
    object_kinds: &[],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate],
    links: &[],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: Vec<Workload> = vec![Workload::Gmail, Workload::Drive, Workload::Calendar];
        assert_eq!(default_workloads(), expect);
        let expect: u32 = 500;
        assert_eq!(default_page_size(), expect);
        let expect: u32 = 4;
        assert_eq!(default_concurrent(), expect);
    }
}
