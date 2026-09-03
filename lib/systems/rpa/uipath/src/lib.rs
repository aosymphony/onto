//! # product-uipath
//!
//! Vendor: UiPath Inc. Product-fndn crate for UiPath
//! Orchestrator (cloud + on-prem) — RPA management plane. Native
//! auth is OAuth2 client-credentials (use `Auth::OAuth2`);
//! `tenant_name` selects the orchestrator tenant.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
    /// UiPath orchestrator tenant name.
    pub tenant_name: String,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("transport: {0}")]
    Transport(String),
    #[error("http {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("auth: {0}")]
    Auth(String),
    #[error("schema: {0}")]
    Schema(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-rpa-uipath",
    category: "rpa",
    vendor: "uipath",
    object_kinds: &[iasf_entity::AssetKind::Application(iasf_entity::ApplicationKind::Workflow(iasf_entity::WorkflowKind::Definition))],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
