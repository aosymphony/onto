//! # product-servicenow-flow
//!
//! Vendor: ServiceNow Inc. Product-fndn crate for the
//! ServiceNow Flow Designer — the citizen-automation entry point on
//! the ServiceNow Now Platform. Native auth is Basic over the
//! ServiceNow Table API.
//!
//! Note: the unrelated `product-anow` crate covers **Beta Systems
//! ANOW!** workload-automation (`/automatenow/api/...`), not
//! ServiceNow's "Advanced Workflow". Don't conflate the two — the
//! naming collision is unfortunate.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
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
    id: "ontos-ipaas-servicenow-flow",
    category: "ipaas",
    vendor: "servicenow-flow",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::Workflow(fndn_asset::WorkflowKind::Definition))],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
