//! # product-jenkins
//!
//! Vendor-fndn crate for **Jenkins** — the open-source CI/CD
//! automation server (with commercial distribution by CloudBees).
//! Jenkins exposes a JSON REST API at every level of its UI tree:
//! `<base>/api/json` for the controller, `<base>/job/<name>/api/json`
//! for a job, `<base>/computer/api/json` for the build agents, etc.
//! The same surface covers Freestyle, Pipeline (Jenkinsfile-as-code),
//! Multibranch, Folder, and Maven job types — they're distinguished
//! by the `_class` field on each row.
//!
//! Auth is HTTP Basic with `<username>:<api-token>` (operators
//! generate the API token from the Jenkins UI under
//! `<base>/user/<name>/configure`). CSRF crumb tokens are only
//! required for state-changing POSTs; the read-only verbs this
//! discoverer issues do not need a crumb.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Jenkins controller URL, e.g. `https://ci.example.com` or
    /// `https://ci.example.com/jenkins` when behind a reverse-proxy
    /// path prefix. The crate appends `/api/json` and the per-object
    /// suffixes itself.
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    /// Subset of object types to discover. Empty = all wired types.
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Tree-API depth — Jenkins's `?depth=N` controls how many
    /// levels of nested objects are inlined in one response. Default
    /// `1` keeps responses small; `2` is useful when walking Folder
    /// trees in a single request.
    #[serde(default = "default_depth")]
    pub depth: u8,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_depth() -> u8 { 1 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    /// Job in any flavour — Freestyle / Pipeline / Multibranch /
    /// Folder / Maven. Discriminator is the `_class` JSON field.
    Job,
    /// Build = job run. Reachable via `<base>/job/<name>/<n>/api/json`.
    Build,
    /// Agent / executor node. `<base>/computer/api/json`.
    Computer,
    /// Organisational view (lists of jobs).
    View,
    /// Build queue snapshot.
    Queue,
    /// Stored credential (only the metadata; secret values are
    /// never readable via REST).
    Credential,
    /// Jenkins user account.
    User,
    /// Installed plugin (relevant when correlating capabilities).
    Plugin,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Job,
        Self::Build,
        Self::Computer,
        Self::View,
        Self::Queue,
        Self::Credential,
        Self::User,
        Self::Plugin,
    ];

    /// REST path segment under the controller base URL.
    /// Jobs and builds are dynamic (per-job), so the listing endpoint
    /// returned here is the controller root for jobs/builds (the
    /// caller walks the embedded `jobs[].url` references).
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Job        => "api/json",            // controller-level list of jobs[]
            Self::Build      => "api/json",            // walked transitively via jobs[].builds[]
            Self::Computer   => "computer/api/json",
            Self::View       => "api/json",            // controller-level list of views[]
            Self::Queue      => "queue/api/json",
            Self::Credential => "credentials/api/json",
            Self::User       => "asynchPeople/api/json",
            Self::Plugin     => "pluginManager/api/json",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Job        => Some("Definition"),
            Self::Build      => Some("Run"),
            Self::Computer   => Some("Agent"),
            Self::View       => Some("Group"),
            Self::Queue      => Some("Queue"),
            Self::Credential => Some("Connection"),
            Self::User       => Some("Identity"),
            Self::Plugin     => Some("Capability"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("jenkins transport: {0}")]
    Transport(String),
    #[error("jenkins http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("jenkins auth rejected: {0}")]
    AuthRejected(String),
    #[error("jenkins crumb required for {0}")]
    CrumbRequired(String),
    #[error("jenkins payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_8() {
        assert_eq!(ObjectType::ALL.len(), 8);
    }

    #[test]
    fn computer_path_is_well_known() {
        assert_eq!(ObjectType::Computer.rest_path(), "computer/api/json");
        assert_eq!(ObjectType::Queue.rest_path(), "queue/api/json");
        assert_eq!(ObjectType::Plugin.rest_path(), "pluginManager/api/json");
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-cicd-jenkins",
    category: "wf",
    vendor: "jenkins",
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
        let expect: u8 = 1;
        assert_eq!(default_depth(), expect);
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
        assert_eq!(ObjectType::Job.rest_path(), "api/json");
        assert_eq!(ObjectType::Build.rest_path(), "api/json");
        assert_eq!(ObjectType::Computer.rest_path(), "computer/api/json");
        assert_eq!(ObjectType::View.rest_path(), "api/json");
        assert_eq!(ObjectType::Queue.rest_path(), "queue/api/json");
        assert_eq!(ObjectType::Credential.rest_path(), "credentials/api/json");
        assert_eq!(ObjectType::User.rest_path(), "asynchPeople/api/json");
        assert_eq!(ObjectType::Plugin.rest_path(), "pluginManager/api/json");
        assert_eq!(ObjectType::Job.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Build.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Computer.asset_kind(), Some("Agent"));
        assert_eq!(ObjectType::View.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Queue.asset_kind(), Some("Queue"));
        assert_eq!(ObjectType::Credential.asset_kind(), Some("Connection"));
        assert_eq!(ObjectType::User.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::Plugin.asset_kind(), Some("Capability"));
    }
}
