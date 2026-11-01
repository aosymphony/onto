//! # product-gitlab
//!
//! Product-fndn crate for **GitLab CI/CD** — GitLab Inc.'s
//! built-in continuous-integration system. Pipelines, jobs and
//! schedules are first-class API resources; the pipeline grammar
//! lives in the project repository as `.gitlab-ci.yml` (one or more
//! `include:`-merged YAML documents).
//!
//! Two deployment shapes are equally addressable:
//! * **gitlab.com** — managed SaaS, single base URL `https://gitlab.com`.
//! * **Self-managed** — community / enterprise / dedicated install, any
//!   base URL the operator runs (`https://gitlab.example.com`).
//!
//! REST is GitLab v4 at `<base>/api/v4/...`. Auth is one of:
//! * Personal access token via header `PRIVATE-TOKEN: <pat>`,
//! * Project / group access token via the same header,
//! * OAuth2 / SAML federated token via `Authorization: Bearer <jwt>`.
//! All three resolve to the same `HttpServiceAuth` alias.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// GitLab base URL — `https://gitlab.com` for SaaS, or the
    /// operator's self-managed host. The crate appends `/api/v4/...`.
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    /// Subset of object types to discover. Empty = all wired types.
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// REST page size (GitLab caps at 100). Default `50`.
    #[serde(default = "default_per_page")]
    pub per_page: u16,
    /// When set, restrict discovery to projects under this group
    /// (and its subgroups). Empty = full instance scope (subject to
    /// the token's own permission scope).
    #[serde(default)]
    pub group_scope: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_per_page() -> u16 { 50 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// Group container (organisation namespace).
    Group,
    /// Project (repository + CI/CD attached).
    Project,
    /// `.gitlab-ci.yml` source file pulled out of the project's
    /// default branch. The pipeline grammar itself.
    PipelineDefinition,
    /// Pipeline run (a triggered execution of the definition).
    Pipeline,
    /// Job within a pipeline (a single stage's invocation).
    Job,
    /// Pipeline schedule (cron-style recurring trigger).
    Schedule,
    /// Registered CI/CD variable (project / group scope).
    Variable,
    /// Registered runner (shared / group / project-specific).
    Runner,
    /// Environment (deployment target binding).
    Environment,
    /// Member with role on a project / group.
    Member,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Group,
        Self::Project,
        Self::PipelineDefinition,
        Self::Pipeline,
        Self::Job,
        Self::Schedule,
        Self::Variable,
        Self::Runner,
        Self::Environment,
        Self::Member,
    ];

    /// REST path segment under `<base>/api/v4/`. Project-scoped paths
    /// expect the caller to substitute `{project_id}`; the listing
    /// endpoints returned here are the catalogue level (the caller
    /// walks `projects[].id` then per-project sub-paths).
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Group              => "groups",
            Self::Project            => "projects",
            Self::PipelineDefinition => "projects/{id}/repository/files/.gitlab-ci.yml",
            Self::Pipeline           => "projects/{id}/pipelines",
            Self::Job                => "projects/{id}/jobs",
            Self::Schedule           => "projects/{id}/pipeline_schedules",
            Self::Variable           => "projects/{id}/variables",
            Self::Runner             => "runners/all",
            Self::Environment        => "projects/{id}/environments",
            Self::Member             => "projects/{id}/members/all",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Group              => Some("Group"),
            Self::Project            => Some("Project"),
            Self::PipelineDefinition => Some("Definition"),
            Self::Pipeline           => Some("Run"),
            Self::Job                => Some("Step"),
            Self::Schedule           => Some("Schedule"),
            Self::Variable           => Some("Secret"),
            Self::Runner             => Some("Agent"),
            Self::Environment        => Some("Environment"),
            Self::Member             => Some("Identity"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("gitlab transport: {0}")]
    Transport(String),
    #[error("gitlab http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("gitlab auth rejected: {0}")]
    AuthRejected(String),
    #[error("gitlab rate-limited (retry after {retry_after_secs}s)")]
    RateLimited { retry_after_secs: u32 },
    #[error("gitlab payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_10() {
        assert_eq!(ObjectType::ALL.len(), 10);
    }

    #[test]
    fn pipeline_definition_lives_at_repo_file() {
        assert_eq!(
            ObjectType::PipelineDefinition.rest_path(),
            "projects/{id}/repository/files/.gitlab-ci.yml",
        );
    }

    #[test]
    fn runner_uses_all_scope() {
        assert_eq!(ObjectType::Runner.rest_path(), "runners/all");
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-cicd-gitlab",
    category: "wf",
    vendor: "gitlab",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Schedulable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Schedule, iasf_entity::KnownAction::Orchestrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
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
        let expect: u16 = 50;
        assert_eq!(default_per_page(), expect);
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
        assert_eq!(ObjectType::Group.rest_path(), "groups");
        assert_eq!(ObjectType::Project.rest_path(), "projects");
        assert_eq!(ObjectType::PipelineDefinition.rest_path(), "projects/{id}/repository/files/.gitlab-ci.yml");
        assert_eq!(ObjectType::Pipeline.rest_path(), "projects/{id}/pipelines");
        assert_eq!(ObjectType::Job.rest_path(), "projects/{id}/jobs");
        assert_eq!(ObjectType::Schedule.rest_path(), "projects/{id}/pipeline_schedules");
        assert_eq!(ObjectType::Variable.rest_path(), "projects/{id}/variables");
        assert_eq!(ObjectType::Runner.rest_path(), "runners/all");
        assert_eq!(ObjectType::Environment.rest_path(), "projects/{id}/environments");
        assert_eq!(ObjectType::Member.rest_path(), "projects/{id}/members/all");
        assert_eq!(ObjectType::Group.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Project.asset_kind(), Some("Project"));
        assert_eq!(ObjectType::PipelineDefinition.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Pipeline.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Step"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Variable.asset_kind(), Some("Secret"));
        assert_eq!(ObjectType::Runner.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::Environment.asset_kind(), Some("Environment"));
        assert_eq!(ObjectType::Member.asset_kind(), Some("Identity"));
    }
}
