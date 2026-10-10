//! # product-salesforce
//!
//! Vendor: Salesforce. The CRM SaaS platform — Sales Cloud,
//! Service Cloud, Marketing Cloud, plus custom orgs built on
//! the Lightning Platform (Force.com). Ubiquitous in
//! enterprise sales / support stacks.
//!
//! Notable Salesforce vocabulary:
//!   - **Org** — a Salesforce tenant (production org, sandbox
//!     org, scratch org). The unit of customisation; each has
//!     its own object schema, users, automations, integrations.
//!   - **Org ID** — 18-character case-safe identifier (or 15-
//!     char case-sensitive variant). Globally unique.
//!   - **Instance URL** — the org's hosted-instance subdomain
//!     (`mycompany.my.salesforce.com`, `mycompany--sandbox.
//!     sandbox.my.salesforce.com`). API base.
//!   - **Standard objects** — Account, Contact, Lead,
//!     Opportunity, Case, Asset, Order, Product, Pricebook2,
//!     Campaign, …
//!   - **Custom objects** — `<Name>__c` suffix (e.g.
//!     `Invoice__c`). Same backup model as standard objects.
//!   - **Metadata** — Apex classes, triggers, flows, page
//!     layouts, profiles, permission sets — backed up via
//!     **Tooling API** + **Metadata API**, distinct from
//!     record-level data.
//!
//! Backup model:
//!   - **Records** — REST API at
//!     `/services/data/v<api_version>/sobjects/<Object>/`
//!     for small slices, **Bulk API 2.0** at
//!     `/services/data/v<api_version>/jobs/query` for large
//!     extractions (millions of records).
//!   - **Files** (ContentDocument / ContentVersion / Attachment)
//!     — `/services/data/.../sobjects/ContentVersion/<id>/VersionData`
//!     to download the binary body.
//!   - **Metadata** — Tooling API + Metadata API; the
//!     `metadata:retrieve` flow returns a zipped manifest of
//!     XML files representing org configuration.
//!
//! Auth flows:
//!   - **JWT Bearer** (production-standard for server-to-
//!     server) — connected app with a CA-signed cert; Salesforce
//!     issues an access token without an interactive flow.
//!   - **Username-Password OAuth** (legacy — deprecated for
//!     new apps in 2024) — direct credential exchange.
//!   - **Web Server / Refresh Token** — operator runs the
//!     auth-code dance once interactively, then the refresh
//!     token persists.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// JWT Bearer flow (production-standard for server-to-
    /// server). Connected app with a CA-signed cert; the
    /// private key file signs an assertion that Salesforce
    /// exchanges for an access token without an interactive
    /// flow.
    JwtBearer {
        /// Connected-app consumer key.
        client_id: String,
        /// Salesforce username the JWT is issued for (must
        /// be authorised in the connected app's permitted-users
        /// list).
        username: String,
        /// Path to the PEM-encoded private key file.
        private_key_file: PathBuf,
    },
    /// OAuth2 Authorization Code + Refresh Token flow.
    /// Operator runs the auth-code dance once interactively,
    /// then the refresh token persists.
    RefreshToken {
        client_id: String,
        client_secret_env: String,
        refresh_token_env: String,
    },
    /// Username-Password OAuth (legacy — deprecated for new
    /// connected apps in 2024). Direct credential exchange;
    /// supported for migration of legacy integrations.
    UsernamePassword {
        client_id: String,
        client_secret_env: String,
        username: String,
        password_env: String,
        /// Per-user security token suffix (concatenated to
        /// password at request time). Required when accessing
        /// from outside the org's IP allow-list.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        security_token_env: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OrgKind {
    /// Production org.
    #[default]
    Production,
    /// Sandbox org (org-on-org clone for dev / test / staging).
    Sandbox,
    /// Scratch org (short-lived dev org provisioned by the
    /// Salesforce CLI).
    Scratch,
    /// Developer Edition org (free single-user dev).
    Developer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Salesforce instance URL — e.g.
    /// `https://mycompany.my.salesforce.com` (production)
    /// or `https://mycompany--sandbox.sandbox.my.salesforce.com`
    /// (sandbox). API base.
    pub instance_url: String,
    /// 18-character org ID (the case-safe variant). 15-char
    /// case-sensitive form is accepted by some APIs but the
    /// 18-char form is canonical.
    pub org_id: String,
    /// Org kind — production / sandbox / scratch / developer.
    /// Affects rate limits, sandbox refresh policy, JWT cert
    /// scope.
    #[serde(default)]
    pub org_kind: OrgKind,
    pub auth: Auth,
    /// REST / Bulk / Tooling API version (e.g. `60.0`,
    /// `61.0`). Salesforce ships ~3 versions/year; specifying
    /// makes API behaviour reproducible.
    #[serde(default = "default_api_version")]
    pub api_version: String,
}

fn default_api_version() -> String {
    "60.0".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Salesforce API returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("INVALID_SESSION_ID — token expired, refresh required")]
    SessionExpired,
    #[error("rate limit hit on `{endpoint}` (org daily API limit) — retry tomorrow or after {retry_after_secs}s")]
    RateLimit {
        endpoint: String,
        retry_after_secs: u64,
    },
    #[error("object `{object}` not found / not visible to user")]
    ObjectNotFound { object: String },
    #[error("Bulk API job `{job_id}` failed: {message}")]
    BulkJob { job_id: String, message: String },
    #[error("Metadata API retrieve failed: {0}")]
    MetadataRetrieve(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-saas-salesforce",
    category: "saas",
    vendor: "salesforce",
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
        let expect: String = "60.0".into();
        assert_eq!(default_api_version(), expect);
    }
}
