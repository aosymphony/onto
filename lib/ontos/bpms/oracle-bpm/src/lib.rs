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

pub use fndn_asset::HttpServiceAuth as Auth;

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
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
