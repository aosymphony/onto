//! # product-puppet
//!
//! Product-fndn crate for **Perforce Puppet Enterprise**.
//! Discovery spans three distinct API surfaces on the PE host:
//! Classifier (`/classifier-api/v1/`), PuppetDB (`/pdb/query/v4/`),
//! and Orchestrator (`/orchestrator/v1/`).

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
}

fn default_timeout_secs() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Node, NodeGroup, Environment, PuppetClass,
    Report, HieraData, OrchestratorJob,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Node, Self::NodeGroup, Self::Environment, Self::PuppetClass,
        Self::Report, Self::HieraData, Self::OrchestratorJob,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Node             => "pdb/query/v4/nodes",
            Self::NodeGroup        => "classifier-api/v1/groups",
            Self::Environment      => "pdb/query/v4/environments",
            Self::PuppetClass      => "classifier-api/v1/classes",
            Self::Report           => "pdb/query/v4/reports",
            Self::HieraData        => "pdb/query/v4/facts",
            Self::OrchestratorJob  => "orchestrator/v1/jobs",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Node             => Some("Server"),
            Self::NodeGroup        => Some("Group"),
            Self::Environment      => Some("Environment"),
            Self::PuppetClass      => Some("Definition"),
            Self::Report           => Some("Run"),
            Self::HieraData        => Some("Config"),
            Self::OrchestratorJob  => Some("Job"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("puppet transport: {0}")]
    Transport(String),
    #[error("puppet http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("puppet auth rejected: {0}")]
    AuthRejected(String),
    #[error("puppet payload decode: {0}")]
    DecodeFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_covers_7() { assert_eq!(ObjectType::ALL.len(), 7); }
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cm-puppet",
    category: "cm",
    vendor: "puppet",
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
        assert_eq!(ObjectType::Node.rest_path(), "pdb/query/v4/nodes");
        assert_eq!(ObjectType::NodeGroup.rest_path(), "classifier-api/v1/groups");
        assert_eq!(ObjectType::Environment.rest_path(), "pdb/query/v4/environments");
        assert_eq!(ObjectType::PuppetClass.rest_path(), "classifier-api/v1/classes");
        assert_eq!(ObjectType::Report.rest_path(), "pdb/query/v4/reports");
        assert_eq!(ObjectType::HieraData.rest_path(), "pdb/query/v4/facts");
        assert_eq!(ObjectType::OrchestratorJob.rest_path(), "orchestrator/v1/jobs");
        assert_eq!(ObjectType::Node.asset_kind(), Some("Server"));
        assert_eq!(ObjectType::NodeGroup.asset_kind(), Some("Group"));
        assert_eq!(ObjectType::Environment.asset_kind(), Some("Environment"));
        assert_eq!(ObjectType::PuppetClass.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Report.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::HieraData.asset_kind(), Some("Config"));
        assert_eq!(ObjectType::OrchestratorJob.asset_kind(), Some("Job"));
    }
}
