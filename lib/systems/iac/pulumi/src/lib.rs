//! # product-pulumi
//!
//! Product-fndn crate for **Pulumi** (Pulumi Cloud SaaS or
//! self-hosted Pulumi Enterprise). REST is at
//! `<base>/api/...` — typically `api.pulumi.com`.
//!
//! Auth is a Pulumi access token via
//! `Authorization: token <token>` (resolves to
//! `HttpServiceAuth::Bearer` with the token-prefix handled in the
//! transport layer).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Pulumi backend host — `api.pulumi.com` for managed SaaS or
    /// the self-hosted Pulumi Enterprise hostname.
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    /// Optional org scope.
    #[serde(default)]
    pub organization: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Organization,
    Project,
    Stack,
    Resource,
    Update,
    Schedule,
    Webhook,
    Policy,
    Team,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Organization,
        Self::Project,
        Self::Stack,
        Self::Resource,
        Self::Update,
        Self::Schedule,
        Self::Webhook,
        Self::Policy,
        Self::Team,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Organization => "user/organizations",
            Self::Project      => "user/stacks", // proj inferred from stack list
            Self::Stack        => "stacks/{org}/{project}",
            Self::Resource     => "stacks/{org}/{project}/{stack}/export",
            Self::Update       => "stacks/{org}/{project}/{stack}/updates",
            Self::Schedule     => "preview/{org}/{project}/{stack}/deployments/schedules",
            Self::Webhook      => "orgs/{org}/hooks",
            Self::Policy       => "orgs/{org}/policygroups",
            Self::Team         => "orgs/{org}/teams",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Organization => Some("Tenant"),
            Self::Project      => Some("Project"),
            Self::Stack        => Some("Environment"),
            Self::Resource     => Some("Resource"),
            Self::Update       => Some("Run"),
            Self::Schedule     => Some("Schedule"),
            Self::Webhook      => Some("Webhook"),
            Self::Policy       => Some("Policy"),
            Self::Team         => Some("Group"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("pulumi transport: {0}")]
    Transport(String),
    #[error("pulumi http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("pulumi auth rejected: {0}")]
    AuthRejected(String),
    #[error("pulumi payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_covers_9() {
        assert_eq!(ObjectType::ALL.len(), 9);
    }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-iac-pulumi",
    category: "iac",
    vendor: "pulumi",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Orchestrate],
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
        assert_eq!(ObjectType::Organization.rest_path(), "user/organizations");
        assert_eq!(ObjectType::Project.rest_path(), "user/stacks");
        assert_eq!(ObjectType::Stack.rest_path(), "stacks/{org}/{project}");
        assert_eq!(ObjectType::Resource.rest_path(), "stacks/{org}/{project}/{stack}/export");
        assert_eq!(ObjectType::Update.rest_path(), "stacks/{org}/{project}/{stack}/updates");
        assert_eq!(ObjectType::Schedule.rest_path(), "preview/{org}/{project}/{stack}/deployments/schedules");
        assert_eq!(ObjectType::Webhook.rest_path(), "orgs/{org}/hooks");
        assert_eq!(ObjectType::Policy.rest_path(), "orgs/{org}/policygroups");
        assert_eq!(ObjectType::Team.rest_path(), "orgs/{org}/teams");
        assert_eq!(ObjectType::Organization.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Project.asset_kind(), Some("Project"));
        assert_eq!(ObjectType::Stack.asset_kind(), Some("Environment"));
        assert_eq!(ObjectType::Resource.asset_kind(), Some("Resource"));
        assert_eq!(ObjectType::Update.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Webhook.asset_kind(), Some("Webhook"));
        assert_eq!(ObjectType::Policy.asset_kind(), Some("Policy"));
        assert_eq!(ObjectType::Team.asset_kind(), Some("Group"));
    }
}
