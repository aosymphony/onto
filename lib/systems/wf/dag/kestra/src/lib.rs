//! # product-kestra
//!
//! Vendor-fndn crate for **Kestra** — open-source YAML-based
//! workflow orchestrator from Kestra (France-headquartered;
//! DACH-relevant in the EU data-platform landscape).
//!
//! REST API base: `<base>/api/v1/...`. Auth: Basic (OSS) or Bearer
//! (Kestra Enterprise Edition with token auth).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    /// Kestra tenant id — required only for the EE multi-tenant
    /// topology; OSS Kestra ignores it.
    #[serde(default)]
    pub tenant: Option<String>,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    pub auth: Auth,
    #[serde(default)]
    pub include_object_types: Vec<ObjectType>,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_timeout_secs() -> u64 { 30 }
fn default_page_size() -> u32 { 100 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Flow, Execution, Trigger, Template, Namespace,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Flow, Self::Execution, Self::Trigger,
        Self::Template, Self::Namespace,
    ];

    pub fn rest_path(&self) -> &'static str {
        match self {
            Self::Flow      => "api/v1/flows",
            Self::Execution => "api/v1/executions",
            Self::Trigger   => "api/v1/triggers",
            Self::Template  => "api/v1/templates",
            Self::Namespace => "api/v1/namespaces",
        }
    }

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Flow      => Some("Definition"),
            Self::Execution => Some("Run"),
            Self::Trigger   => Some("Event"),
            Self::Template  => Some("Definition"),
            Self::Namespace => Some("Scope"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("kestra transport: {0}")] Transport(String),
    #[error("kestra http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("kestra auth rejected: {0}")] AuthRejected(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-wf-dag-kestra",
    category: "wf",
    vendor: "kestra",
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
        assert_eq!(ObjectType::Flow.rest_path(), "api/v1/flows");
        assert_eq!(ObjectType::Execution.rest_path(), "api/v1/executions");
        assert_eq!(ObjectType::Trigger.rest_path(), "api/v1/triggers");
        assert_eq!(ObjectType::Template.rest_path(), "api/v1/templates");
        assert_eq!(ObjectType::Namespace.rest_path(), "api/v1/namespaces");
        assert_eq!(ObjectType::Flow.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Execution.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Trigger.asset_kind(), Some("Event"));
        assert_eq!(ObjectType::Template.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Namespace.asset_kind(), Some("Scope"));
    }
}
