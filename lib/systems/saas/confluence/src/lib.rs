//! # product-confluence
//!
//! Vendor: Atlassian. The dominant team-wiki / docs SaaS.
//! Sister to [`product-jira`] (same vendor, same auth model,
//! very different resource shape — pages instead of issues).
//!
//! **Editions** mirror Jira:
//!   - **Confluence Cloud** — Atlassian-hosted at
//!     `<site>.atlassian.net/wiki`. cloud_id (UUID) is the
//!     stable per-site identifier.
//!   - **Confluence Data Center (DC)** — on-prem multi-node
//!     enterprise. Hosted at any operator-controlled URL.
//!   - **Confluence Server** — on-prem single-node. EOL
//!     February 2024; still encountered in legacy estates.
//!
//! Notable Confluence vocabulary:
//!   - **Space** — top-level namespace (e.g. `ENG`, `DOCS`).
//!     Space-key (the prefix) is the stable identifier; the
//!     space-name (display) can be renamed.
//!   - **Page** — the unit of content. Hierarchical (every
//!     page has a parent except space root). Versioned —
//!     each edit produces a new version with diff history.
//!   - **Blog post** — separate primitive from pages,
//!     scoped to a space.
//!   - **Attachment** — file uploaded to a page; per-
//!     attachment versioning.
//!   - **Restrictions** — per-page view + edit allow-lists
//!     (users + groups). Content not visible to the auth
//!     user is silently filtered.
//!   - **Templates / blueprints** — page-creation
//!     templates; backed up via the admin REST surface.
//!   - **Macros** — embedded dynamic content
//!     (`<ac:structured-macro>` in storage format). Macro
//!     payload is part of the page body XHTML.
//!   - **Storage format** — Confluence's XHTML-based body
//!     representation (`representation=storage`). Distinct
//!     from the rendered view.
//!   - **CQL** (Confluence Query Language) — Lucene-like
//!     search syntax, used for content discovery.
//!
//! Backup model:
//!   - **Spaces** — `/wiki/api/v2/spaces` paginated.
//!   - **Pages** — `/wiki/api/v2/pages` paginated, with
//!     `body-format=storage` for the XHTML representation;
//!     versions via `/wiki/api/v2/pages/{id}/versions`.
//!   - **Attachments** — `/wiki/api/v2/attachments`
//!     paginated; binary download via `download_link`.
//!   - **Comments** — page comments + inline comments via
//!     `/wiki/api/v2/pages/{id}/footer-comments` +
//!     `/inline-comments`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    #[default]
    Cloud,
    DataCenter,
    Server,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// **API token + email** — Cloud production standard.
    /// HTTP Basic with email as user, API token as password.
    /// Token from `id.atlassian.com/manage-profile/security/
    /// api-tokens`.
    ApiToken {
        email: String,
        token_env: String,
    },
    /// **OAuth2 3LO** — three-legged OAuth for end-user-
    /// driven flows. `cloud_id` discovery via
    /// `/oauth/token/accessible-resources` post auth-code
    /// exchange.
    OAuth2 {
        client_id: String,
        client_secret_env: String,
        refresh_token_env: String,
    },
    /// **Personal Access Token (PAT)** — DC + Server.
    /// `Authorization: Bearer <token>`. Generated per-user
    /// in the DC profile UI.
    PersonalAccessToken { token_env: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Site URL — Cloud:
    /// `https://<site>.atlassian.net/wiki`; DC / Server: any
    /// operator-controlled URL.
    pub site_url: String,
    /// Cloud-only stable per-site UUID; same source as
    /// `product-jira` (one cloud_id per Atlassian site
    /// covers Jira + Confluence + Bitbucket installed there).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
    pub edition: Edition,
    pub auth: Auth,
    /// REST API version. Cloud is migrating from `v1` to
    /// `v2` (`/wiki/api/v2/`); DC / Server stay on `v1`
    /// (`/wiki/rest/api/`). Backup tooling typically
    /// targets v2 on Cloud, v1 on DC.
    #[serde(default = "default_api_version")]
    pub api_version: String,
}

fn default_api_version() -> String {
    "v2".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Confluence returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("rate limit hit on `{endpoint}` — retry after {retry_after_secs}s")]
    RateLimit {
        endpoint: String,
        retry_after_secs: u64,
    },
    #[error("space `{space_key}` not found / not visible")]
    SpaceNotFound { space_key: String },
    #[error("page `{page_id}` not found / restricted")]
    PageNotFound { page_id: String },
    #[error("attachment `{attachment_id}` download failed: {message}")]
    AttachmentDownload {
        attachment_id: String,
        message: String,
    },
    #[error("storage-format parse error on `{page_id}`: {message}")]
    StorageFormatParse { page_id: String, message: String },
    #[error("CQL query failed: {message}")]
    CqlQuery { message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-saas-confluence",
    category: "saas",
    vendor: "confluence",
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
        let expect: String = "v2".into();
        assert_eq!(default_api_version(), expect);
    }
}
