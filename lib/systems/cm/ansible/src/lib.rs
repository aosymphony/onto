//! # product-ansible
//!
//! Product-fndn crate for **Red Hat Ansible Automation Platform**
//! (formerly Ansible Tower / AWX). Discovery operates against
//! `<base>/api/v2/...`. Auth is HTTP Basic or Bearer (OAuth2 token).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default)]
    pub organization: Option<String>,
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Organization, Inventory, Host, Group, Project,
    JobTemplate, Job, Schedule, Credential, Team,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Organization, Self::Inventory, Self::Host, Self::Group,
        Self::Project, Self::JobTemplate, Self::Job, Self::Schedule,
        Self::Credential, Self::Team,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Organization => "organizations",
            Self::Inventory    => "inventories",
            Self::Host         => "hosts",
            Self::Group        => "groups",
            Self::Project      => "projects",
            Self::JobTemplate  => "job_templates",
            Self::Job          => "jobs",
            Self::Schedule     => "schedules",
            Self::Credential   => "credentials",
            Self::Team         => "teams",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Organization => Some("Tenant"),
            Self::Inventory    => Some("Group"),
            Self::Host         => Some("Server"),
            Self::Group        => Some("Group"),
            Self::Project      => Some("Project"),
            Self::JobTemplate  => Some("Definition"),
            Self::Job          => Some("Run"),
            Self::Schedule     => Some("Schedule"),
            Self::Credential   => Some("Secret"),
            Self::Team         => Some("Group"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("ansible transport: {0}")]
    Transport(String),
    #[error("ansible http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("ansible auth rejected: {0}")]
    AuthRejected(String),
    #[error("ansible payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_10() { assert_eq!(ObjectType::ALL.len(), 10); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cm-ansible",
    category: "cm",
    vendor: "ansible",
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::Workflow(asif_entity::WorkflowKind::Definition))],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Orchestratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Orchestrate],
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
        assert_eq!(ObjectType::Organization.rest_path(), "organizations");
        assert_eq!(ObjectType::Inventory.rest_path(), "inventories");
        assert_eq!(ObjectType::Host.rest_path(), "hosts");
        assert_eq!(ObjectType::Group.rest_path(), "groups");
        assert_eq!(ObjectType::Project.rest_path(), "projects");
        assert_eq!(ObjectType::JobTemplate.rest_path(), "job_templates");
        assert_eq!(ObjectType::Job.rest_path(), "jobs");
        assert_eq!(ObjectType::Schedule.rest_path(), "schedules");
        assert_eq!(ObjectType::Credential.rest_path(), "credentials");
        assert_eq!(ObjectType::Team.rest_path(), "teams");
        assert_eq!(ObjectType::Organization.asset_kind(), Some("Tenant"));
        assert_eq!(ObjectType::Inventory.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Host.asset_kind(), Some("Server"));
        assert_eq!(ObjectType::Group.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Project.asset_kind(), Some("Project"));
        assert_eq!(ObjectType::JobTemplate.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Job.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Schedule.asset_kind(), Some("Schedule"));
        assert_eq!(ObjectType::Credential.asset_kind(), Some("Secret"));
        assert_eq!(ObjectType::Team.asset_kind(), Some("Group"));
    }
}
