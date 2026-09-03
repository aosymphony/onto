//! # product-oracle-bpm
//!
//! Vendor: Oracle. Oracle BPM Suite — part of the Oracle SOA Suite
//! family, deployed on Oracle WebLogic. Declining as Oracle pushes
//! customers to Oracle Integration Cloud (OIC), but still entrenched
//! in many on-prem enterprise estates.
//!
//! REST API: `<base>/bpm/api/4.0/...`. Auth: Basic over Oracle
//! WebLogic.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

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
    /// SCA composite — the deployable BPM unit on Oracle SOA Suite.
    Composite,
    /// Process definition within a composite.
    Process,
    /// Process instance.
    ProcessInstance,
    /// Human task assigned by a process.
    Task,
    /// Organization role.
    Role,
    /// BPM organization unit.
    OrganizationUnit,
    /// Application role (security).
    ApplicationRole,
}

impl ObjectType {
    pub const ALL: &'static [Self] = &[
        Self::Composite, Self::Process, Self::ProcessInstance,
        Self::Task, Self::Role, Self::OrganizationUnit,
        Self::ApplicationRole,
    ];

    pub fn asset_kind(&self) -> Option<&'static str> {
        match self {
            Self::Composite        => Some("Definition"),
            Self::Process          => Some("Definition"),
            Self::ProcessInstance  => Some("Run"),
            Self::Task             => Some("Task"),
            Self::Role             => Some("Identity"),
            Self::OrganizationUnit => Some("Scope"),
            Self::ApplicationRole  => Some("Identity"),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")] Transport(String),
    #[error("http {status}: {message}")] HttpStatus { status: u16, message: String },
    #[error("auth: {0}")] Auth(String),
    #[error("schema: {0}")] Schema(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-bpms-oracle-bpm",
    category: "bpms",
    vendor: "oracle-bpm",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable, iasf_entity::KnownCapability::Orchestratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate, iasf_entity::KnownAction::Orchestrate],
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
        assert_eq!(ObjectType::Composite.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::Process.asset_kind(), Some("Definition"));
        assert_eq!(ObjectType::ProcessInstance.asset_kind(), Some("Run"));
        assert_eq!(ObjectType::Task.asset_kind(), Some("Task"));
        assert_eq!(ObjectType::Role.asset_kind(), Some("Identity"));
        assert_eq!(ObjectType::OrganizationUnit.asset_kind(), Some("Scope"));
        assert_eq!(ObjectType::ApplicationRole.asset_kind(), Some("Identity"));
    }
}
