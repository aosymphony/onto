//! # product-slack
//!
//! Vendor: Slack Technologies (Salesforce-owned since 2021).
//! The dominant team-messaging SaaS for tech / startup /
//! enterprise. Hosted at `slack.com` (US) plus Slack EKM /
//! Enterprise Grid regional shards.
//!
//! Notable Slack vocabulary:
//!   - **Workspace** (formerly **team**) — the unit of
//!     organisation. ID format `T<10-char-alphanumeric>`
//!     (e.g. `T0123ABCDE`); URL slug like `acme.slack.com`.
//!   - **Enterprise Grid** — multi-workspace umbrella for
//!     large orgs (each workspace is a Grid member). Org-
//!     level admin APIs at `admin.*` namespace.
//!   - **Channel types** — public (`#general`), private
//!     (private channel), DM (`im`), group DM (`mpim`),
//!     shared (cross-workspace via Slack Connect).
//!   - **Token tiers**:
//!     - **Bot token** (`xoxb-…`) — bot user installed in
//!       a workspace; the production-standard backup token.
//!     - **User token** (`xoxp-…`) — per-user delegated
//!       (sees only what the user sees).
//!     - **App-level token** (`xapp-…`) — for socket-mode
//!       event subscriptions (not for backup).
//!   - **Method tiers** — Web API methods are rate-limited
//!     by tier (1+, 20+, 50+, 100+ req/min). Backup walks
//!     of `conversations.history` are tier 3 (50+ req/min)
//!     per channel.
//!
//! Backup model:
//!   - **Channels** — `conversations.list` with
//!     `types=public_channel,private_channel,mpim,im`
//!     paginated.
//!   - **Messages** — `conversations.history` per channel +
//!     `conversations.replies` per threaded parent.
//!   - **Files** — `files.list` paginated; per-file
//!     download via `url_private_download` with the same
//!     token.
//!   - **Users** — `users.list` paginated.
//!   - **Pinned items / canvases / lists** — modern
//!     primitives via newer Web API methods.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// Bot token (`xoxb-…`). Production-standard for backup
    /// — the bot user is installed once per workspace and
    /// scoped to the channels / workspaces it's added to.
    /// Token lives in the named environment variable.
    BotToken { token_env: String },
    /// User token (`xoxp-…`). Per-user delegated — sees
    /// only what the user sees. Used when an end-user-driven
    /// backup of just-this-user's data is wanted.
    UserToken { token_env: String },
    /// OAuth2 with refresh tokens (the modern token-rotation
    /// flow that replaces long-lived bot tokens).
    OAuth2Refresh {
        client_id: String,
        client_secret_env: String,
        refresh_token_env: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    /// Standard / Pro / Business+ — single-workspace plans.
    #[default]
    SingleWorkspace,
    /// Enterprise Grid — multi-workspace umbrella.
    /// `admin.*` namespace methods become available.
    EnterpriseGrid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Workspace ID (`T<10-char-alphanumeric>`, e.g.
    /// `T0123ABCDE`). Stable across renames; visible in
    /// every Web API response as `team_id`.
    pub workspace_id: String,
    /// Workspace URL slug (e.g. `acme` for
    /// `acme.slack.com`). Convenience for human-readable
    /// audit logs; not used by the Web API.
    pub workspace_slug: String,
    /// Slack edition — affects which API namespace
    /// (admin.*) is available.
    #[serde(default)]
    pub edition: Edition,
    pub auth: Auth,
    /// Web API base URL. Default `https://slack.com/api`.
    /// Override for EKM / regional shards.
    #[serde(default = "default_base_url")]
    pub base_url: String,
}

fn default_base_url() -> String {
    "https://slack.com/api".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP error: {0}")]
    Http(String),
    #[error("Slack returned not-ok response: {error_code} ({hint})")]
    SlackErrorResponse { error_code: String, hint: String },
    #[error("auth error: {0}")]
    Auth(String),
    #[error("rate limit hit on `{method}` (tier {tier:?}) — retry after {retry_after_secs}s")]
    RateLimit {
        method: String,
        tier: Option<String>,
        retry_after_secs: u64,
    },
    #[error("workspace `{workspace_id}` not accessible by the supplied token")]
    WorkspaceNotAccessible { workspace_id: String },
    #[error("channel `{channel}` is archived / deleted / not visible")]
    ChannelNotVisible { channel: String },
    #[error("file `{file_id}` download failed: {message}")]
    FileDownload { file_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-saas-slack",
    category: "saas",
    vendor: "slack",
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
        let expect: String = "https://slack.com/api".into();
        assert_eq!(default_base_url(), expect);
    }
}
