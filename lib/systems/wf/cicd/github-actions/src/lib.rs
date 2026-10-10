//! # product-github-actions
//!
//! Vendor-fndn crate for **GitHub Actions** — GitHub's native
//! CI/CD orchestrator. Workflows are YAML files under
//! `.github/workflows/` in a repo; runs are triggered by repo events
//! (push, PR, schedule, manual dispatch, repository_dispatch, etc.).
//!
//! The REST surface is hosted at:
//!   - `https://api.github.com` for github.com SaaS.
//!   - `https://<ghes-host>/api/v3` for GitHub Enterprise Server.
//!
//! Scope. Most read endpoints are per-repository
//! (`/repos/{owner}/{repo}/actions/...`); a few exist at org level
//! (`/orgs/{org}/actions/runners`) and enterprise level
//! (`/enterprises/{ent}/actions/runners`). A discovery run targets
//! one scope at a time via [`Config::scope`].
//!
//! Auth. Bearer token only — `HttpServiceAuth::OAuth2 { access_token,
//! .. }`. Both classic PATs, fine-grained PATs, and GitHub-App
//! installation tokens are accepted with the same header shape
//! (`Authorization: Bearer <token>`). The `X-GitHub-Api-Version`
//! header is set by the discoverer's client layer; pinning here
//! protects against breaking API-version cutovers.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// API root. `https://api.github.com` for SaaS;
    /// `https://<ghes-host>/api/v3` for GitHub Enterprise Server.
    pub base_url: String,
    /// What to enumerate. Pick exactly one — repo, org, or enterprise.
    pub scope: Scope,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    /// Subset of object types to discover. Empty = all wired types.
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// GitHub REST API version sent as `X-GitHub-Api-Version`.
    /// Default `"2022-11-28"` matches what the docs currently
    /// document as the stable version — pin it explicitly so a
    /// later API cutover doesn't silently change our request shape.
    #[serde(default = "default_api_version")]
    pub api_version: String,
    /// Per-page row count for paginated endpoints. GitHub caps at
    /// `100` on most actions endpoints; default to that.
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_api_version() -> String { "2022-11-28".to_string() }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Repo { owner: String, repo: String },
    Org { org: String },
    Enterprise { enterprise: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// Workflow YAML definition (`.github/workflows/<file>`).
    Workflow,
    /// Workflow execution.
    WorkflowRun,
    /// Job within a workflow run (one node of the workflow's job graph).
    WorkflowJob,
    /// Self-hosted runner (repo / org / enterprise scope).
    Runner,
    /// Secret — name only; the value is never readable via REST.
    Secret,
    /// Variable — name + value (variables are non-secret).
    Variable,
    /// Deployment environment (`production`, `staging`, …).
    Environment,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Workflow,
        Self::WorkflowRun,
        Self::WorkflowJob,
        Self::Runner,
        Self::Secret,
        Self::Variable,
        Self::Environment,
    ];

    /// Path suffix appended under the scope root.
    /// Caller composes the full URL from `base_url` + scope prefix
    /// (`/repos/{o}/{r}` | `/orgs/{org}` | `/enterprises/{e}`) +
    /// this suffix.
    pub fn rest_suffix(&self) -> &'static str {
        match self {
            Self::Workflow    => "actions/workflows",
            Self::WorkflowRun => "actions/runs",
            // WorkflowJob is reached transitively per run:
            // GET /repos/{o}/{r}/actions/runs/{run_id}/jobs
            Self::WorkflowJob => "actions/runs/{run_id}/jobs",
            Self::Runner      => "actions/runners",
            Self::Secret      => "actions/secrets",
            Self::Variable    => "actions/variables",
            Self::Environment => "environments",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Workflow    => Some("Definition"),
            Self::WorkflowRun => Some("Run"),
            Self::WorkflowJob => Some("Task"),
            Self::Runner      => Some("Agent"),
            Self::Secret      => Some("Connection"),
            Self::Variable    => Some("Variable"),
            Self::Environment => Some("Scope"),
        }
    }

    /// Whether this object type is only meaningful at a given scope.
    /// `Environment` for example is repo-only; `Runner` exists at
    /// all three scopes.
    pub fn valid_for_scope(&self, scope: &Scope) -> bool {
        match (self, scope) {
            (Self::Environment, Scope::Repo { .. }) => true,
            (Self::Environment, _) => false,
            (Self::Workflow | Self::WorkflowRun | Self::WorkflowJob, Scope::Repo { .. }) => true,
            (Self::Workflow | Self::WorkflowRun | Self::WorkflowJob, _) => false,
            (Self::Runner | Self::Secret | Self::Variable, _) => true,
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("github-actions transport: {0}")]
    Transport(String),
    #[error("github-actions http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("github-actions auth rejected: {0}")]
    AuthRejected(String),
    #[error("github-actions rate-limited (retry after {retry_after_secs}s)")]
    RateLimited { retry_after_secs: u64 },
    #[error("github-actions payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_7() {
        assert_eq!(ObjectType::ALL.len(), 7);
    }

    #[test]
    fn workflow_is_repo_scoped_only() {
        let repo = Scope::Repo { owner: "o".into(), repo: "r".into() };
        let org = Scope::Org { org: "o".into() };
        assert!(ObjectType::Workflow.valid_for_scope(&repo));
        assert!(!ObjectType::Workflow.valid_for_scope(&org));
        assert!(!ObjectType::Environment.valid_for_scope(&org));
    }

    #[test]
    fn runner_valid_at_all_scopes() {
        let repo = Scope::Repo { owner: "o".into(), repo: "r".into() };
        let org = Scope::Org { org: "o".into() };
        let ent = Scope::Enterprise { enterprise: "e".into() };
        assert!(ObjectType::Runner.valid_for_scope(&repo));
        assert!(ObjectType::Runner.valid_for_scope(&org));
        assert!(ObjectType::Runner.valid_for_scope(&ent));
    }

    #[test]
    fn default_api_version_pinned() {
        // Anchor — if upstream cuts over, this test fails and forces
        // a deliberate bump rather than silent drift.
        assert_eq!(default_api_version(), "2022-11-28");
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-cicd-github-actions",
    category: "wf",
    vendor: "github-actions",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Migratable, asif_entity::KnownCapability::Schedulable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Migrate, asif_entity::KnownAction::Schedule, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: u64 = 30;
        assert_eq!(default_timeout_secs(), expect);
        let expect: String = "2022-11-28".to_string();
        assert_eq!(default_api_version(), expect);
        let expect: u32 = 100;
        assert_eq!(default_page_size(), expect);
    }
}

#[cfg(test)]
mod mapping_pins {
    //! Pin the per-variant mappings: a deleted match arm or a
    //! blanked return must fail here, not surface as a wrong
    //! REST call or a missing asset kind downstream.
    use super::*;
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Workflow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::WorkflowRun.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::WorkflowJob.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Runner.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::Secret.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Variable"));
        assert_eq!(ObjectType::Environment.asset_kind(), Some("Scope"));
    }
}
