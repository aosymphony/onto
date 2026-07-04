//! # product-camunda
//!
//! Vendor: Camunda Services GmbH. Product-fndn crate
//! covering both **Camunda Platform 7** (REST API at
//! `/engine-rest/*`) and **Camunda 8 / Zeebe** (gRPC + REST,
//! optional `zeebe_gateway` URL).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
    /// Camunda 8 / Zeebe gateway URL — distinct from the Camunda 7
    /// REST `base_url`. None = Camunda Platform 7 only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zeebe_gateway: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")]
    Transport(String),
    #[error("http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("auth: {0}")]
    Auth(String),
    #[error("bpmn parse: {0}")]
    BpmnParse(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-bpms-camunda",
    category: "bpms",
    vendor: "camunda",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable, fndn_asset::KnownCapability::Orchestratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate, fndn_asset::KnownAction::Orchestrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
