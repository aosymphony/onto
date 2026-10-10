//! # product-jira
//!
//! Vendor: Atlassian. The dominant project / issue / agile
//! tracker — Sales Cloud's equivalent for engineering teams.
//! Sister to [`product-confluence`] (same vendor, same auth
//! model, very different resource shape).
//!
//! **Editions** matter — they share the REST shape but
//! diverge on hosting, identity, and lifecycle:
//!   - **Jira Cloud** — Atlassian-hosted at
//!     `<site>.atlassian.net`. cloud_id (UUID) is the
//!     stable per-site identifier. The mainstream edition
//!     since Atlassian's 2021 cloud-first push.
//!   - **Jira Data Center (DC)** — on-prem multi-node
//!     enterprise. Hosted at any operator-controlled URL.
//!     Has its own admin REST surface.
//!   - **Jira Server** — on-prem single-node. EOL in
//!     February 2024; still encountered in legacy estates.
//!
//! Notable Jira vocabulary:
//!   - **Issue key** — `<PROJECT>-<n>` (e.g. `ENG-1234`).
//!     The user-facing identifier; persistent across renames.
//!   - **Issue ID** — numeric internal ID (used by some
//!     APIs in lieu of the key).
//!   - **Project key** — `<PROJECT>` (the prefix part of
//!     issue keys).
//!   - **Custom fields** — `customfield_<N>` (e.g.
//!     `customfield_10001`). Per-site numeric IDs; map to
//!     human-readable names via `/rest/api/3/field`.
//!   - **Sprints / Boards** — Jira Software (formerly
//!     GreenHopper) primitives. Separate Agile API at
//!     `/rest/agile/1.0/`.
//!   - **Workflow** — issue lifecycle state machine + the
//!     transition history per issue. Backed up via the
//!     issue resource's `changelog`.
//!
//! Backup model:
//!   - **Issues + comments + attachments** — paginated JQL
//!     search at `/rest/api/3/search` (Cloud) or
//!     `/rest/api/2/search` (DC); attachments via
//!     `/rest/api/3/attachment/<id>` then content download.
//!   - **Project metadata** — `/rest/api/3/project/{key}`
//!     for fields, components, versions.
//!   - **Configuration metadata** — schemes (workflow,
//!     screen, field, notification, permission), custom
//!     fields, statuses — via the admin REST surface.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    /// Atlassian-hosted Cloud (`<site>.atlassian.net`).
    #[default]
    Cloud,
    /// On-prem Data Center — multi-node enterprise.
    DataCenter,
    /// On-prem Server — single-node, EOL February 2024.
    Server,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// **API token + email** — the Cloud production
    /// standard. Sent as HTTP Basic with the email as user
    /// and the API token as password. Token is generated
    /// at `id.atlassian.com/manage-profile/security/api-tokens`.
    ApiToken {
        email: String,
        token_env: String,
    },
    /// **OAuth2 3LO** — three-legged OAuth for end-user-
    /// driven flows + integrations distributed via the
    /// Atlassian Marketplace. `cloud_id` discovery via
    /// `/oauth/token/accessible-resources` after the
    /// auth-code exchange.
    OAuth2 {
        client_id: String,
        client_secret_env: String,
        refresh_token_env: String,
    },
    /// **Personal Access Token (PAT)** — DC + Server.
    /// Sent as `Authorization: Bearer <token>`. Generated
    /// per-user in the DC profile UI.
    PersonalAccessToken { token_env: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Site URL — Cloud: `https://<site>.atlassian.net`;
    /// DC / Server: any operator-controlled URL.
    pub site_url: String,
    /// Cloud-only: stable per-site UUID. Discovered via
    /// `/oauth/token/accessible-resources` for OAuth2 flows
    /// or via `/_edge/tenant_info` for ApiToken flows.
    /// Required for Cloud admin-REST endpoints; ignored on
    /// DC / Server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud_id: Option<String>,
    pub edition: Edition,
    pub auth: Auth,
    /// REST API version — Cloud uses `3` (the modern v3 with
    /// `/rest/api/3/`); DC / Server still expose `2`. Keep
    /// explicit so consumers can pin behaviour.
    #[serde(default = "default_api_version")]
    pub api_version: String,
}

fn default_api_version() -> String {
    "3".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("Jira returned HTTP {status}: {message}")]
    Server { status: u16, message: String },
    #[error("JSON parse error at {endpoint}: {message}")]
    JsonParse { endpoint: String, message: String },
    #[error("rate limit hit on `{endpoint}` — retry after {retry_after_secs}s")]
    RateLimit {
        endpoint: String,
        retry_after_secs: u64,
    },
    #[error("issue `{key}` not found / not visible")]
    IssueNotFound { key: String },
    #[error("project `{project_key}` not found")]
    ProjectNotFound { project_key: String },
    #[error("attachment `{attachment_id}` download failed: {message}")]
    AttachmentDownload {
        attachment_id: String,
        message: String,
    },
    #[error("custom field `{field_id}` schema mismatch: {message}")]
    CustomFieldSchema { field_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-saas-jira",
    category: "saas",
    vendor: "jira",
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
        let expect: String = "3".into();
        assert_eq!(default_api_version(), expect);
    }
}
