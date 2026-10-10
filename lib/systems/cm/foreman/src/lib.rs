//! # ontos-cm-foreman
//!
//! Product-fndn crate for **Foreman with Katello** — the open-source
//! lifecycle manager (provisioning, content, patching, remote execution,
//! configuration management) that **Red Hat Satellite** and **ATIX
//! orcharhino** are built on; both answer this API, and their crates
//! re-export these types.
//!
//! Three REST roots under the server's base URL: `api/v2` (Foreman core:
//! hosts, host groups, organisations, locations, REX job templates and
//! invocations, Ansible roles), `katello/api/v2` (content: content views,
//! lifecycle environments, products, repositories, errata, sync plans,
//! activation keys) and `foreman_tasks/api` (recurring logics — the
//! SCHEDULES of remote-execution jobs). Auth: HTTP Basic or a personal
//! access token (Bearer).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// The server's base URL (e.g. `https://server.example.com`).
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Limit discovery to one organisation (name or id). None = every organisation the account sees.
    #[serde(default)]
    pub organization: Option<String>,
    /// Limit discovery to one location. None = all.
    #[serde(default)]
    pub location: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Organization, Location, Host, Hostgroup, SmartProxy, JobTemplate, JobInvocation, RecurringLogic, AnsibleRole, ContentView, LifecycleEnvironment, Product, Repository, Erratum, SyncPlan, ActivationKey,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Organization, Self::Location, Self::Host, Self::Hostgroup, Self::SmartProxy, Self::JobTemplate, Self::JobInvocation, Self::RecurringLogic, Self::AnsibleRole, Self::ContentView, Self::LifecycleEnvironment, Self::Product, Self::Repository, Self::Erratum, Self::SyncPlan, Self::ActivationKey,
    ];

    /// The collection's path under the base URL.
    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Organization => "api/v2/organizations",
            Self::Location => "api/v2/locations",
            Self::Host => "api/v2/hosts",
            Self::Hostgroup => "api/v2/hostgroups",
            Self::SmartProxy => "api/v2/smart_proxies",
            Self::JobTemplate => "api/v2/job_templates",
            Self::JobInvocation => "api/v2/job_invocations",
            Self::RecurringLogic => "foreman_tasks/api/recurring_logics",
            Self::AnsibleRole => "api/v2/ansible_roles",
            Self::ContentView => "katello/api/v2/content_views",
            Self::LifecycleEnvironment => "katello/api/v2/environments",
            Self::Product => "katello/api/v2/products",
            Self::Repository => "katello/api/v2/repositories",
            Self::Erratum => "katello/api/v2/errata",
            Self::SyncPlan => "katello/api/v2/sync_plans",
            Self::ActivationKey => "katello/api/v2/activation_keys",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Organization => Some("Tenant"),
            Self::Location => Some("Site"),
            Self::Host => Some("Server"),
            Self::Hostgroup => Some("Group"),
            Self::SmartProxy => Some("Service"),
            Self::JobTemplate => Some("Definition"),
            Self::JobInvocation => Some("Run"),
            Self::RecurringLogic => Some("Schedule"),
            Self::AnsibleRole => Some("Definition"),
            Self::ContentView => Some("Definition"),
            Self::LifecycleEnvironment => Some("Environment"),
            Self::Product => Some("Project"),
            Self::Repository => Some("Project"),
            Self::Erratum => Some("Package"),
            Self::SyncPlan => Some("Schedule"),
            Self::ActivationKey => Some("Secret"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("foreman transport: {0}")]
    Transport(String),
    #[error("foreman http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("foreman auth rejected: {0}")]
    AuthRejected(String),
    #[error("foreman payload decode: {0}")]
    DecodeFailed(String),
}

// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cm-foreman",
    category: "cm",
    vendor: "foreman",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Orchestrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_covers_every_type() {
        assert_eq!(ObjectType::ALL.len(), 16);
    }
    #[test]
    fn defaults_hold() {
        assert_eq!(default_timeout_secs(), 30);
    }
    /// a deleted match arm or a blanked return fails here, not as a wrong
    /// REST call downstream
    #[test]
    fn tables_are_exact() {
        assert_eq!(ObjectType::Organization.rest_path(), "api/v2/organizations");
        assert_eq!(ObjectType::Organization.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Location.rest_path(), "api/v2/locations");
        assert_eq!(ObjectType::Location.asset_kind(), Some("Site"));
        assert_eq!(ObjectType::Host.rest_path(), "api/v2/hosts");
        assert_eq!(ObjectType::Host.asset_kind(), Some("Server"));
        assert_eq!(ObjectType::Hostgroup.rest_path(), "api/v2/hostgroups");
        assert_eq!(ObjectType::Hostgroup.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::SmartProxy.rest_path(), "api/v2/smart_proxies");
        assert_eq!(ObjectType::SmartProxy.asset_kind(), Some("Service"));
        assert_eq!(ObjectType::JobTemplate.rest_path(), "api/v2/job_templates");
        assert_eq!(ObjectType::JobTemplate.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::JobInvocation.rest_path(), "api/v2/job_invocations");
        assert_eq!(ObjectType::JobInvocation.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::RecurringLogic.rest_path(), "foreman_tasks/api/recurring_logics");
        assert_eq!(ObjectType::RecurringLogic.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::AnsibleRole.rest_path(), "api/v2/ansible_roles");
        assert_eq!(ObjectType::AnsibleRole.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::ContentView.rest_path(), "katello/api/v2/content_views");
        assert_eq!(ObjectType::ContentView.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::LifecycleEnvironment.rest_path(), "katello/api/v2/environments");
        assert_eq!(ObjectType::LifecycleEnvironment.asset_kind(), Some("Environment"));
        assert_eq!(ObjectType::Product.rest_path(), "katello/api/v2/products");
        assert_eq!(ObjectType::Product.asset_kind(), Some("Project"));
        assert_eq!(ObjectType::Repository.rest_path(), "katello/api/v2/repositories");
        assert_eq!(ObjectType::Repository.asset_kind(), Some("Project"));
        assert_eq!(ObjectType::Erratum.rest_path(), "katello/api/v2/errata");
        assert_eq!(ObjectType::Erratum.asset_kind(), Some("Package"));
        assert_eq!(ObjectType::SyncPlan.rest_path(), "katello/api/v2/sync_plans");
        assert_eq!(ObjectType::SyncPlan.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::ActivationKey.rest_path(), "katello/api/v2/activation_keys");
        assert_eq!(ObjectType::ActivationKey.asset_kind(), Some("Secret"));
    }
}
