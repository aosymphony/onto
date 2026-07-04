//! # product-cohesity
//!
//! Vendor: Cohesity Inc. Product-fndn crate for Cohesity
//! DataProtect. Native auth is API key; `domain` scopes the
//! authentication to a specific tenant/domain.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub base_url: String,
    pub auth: Auth,
    /// Cohesity domain / tenant scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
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
    id: "ontos-prot-cohesity",
    category: "prot",
    vendor: "cohesity",
    object_kinds: &[fndn_asset::AssetKind::Application(fndn_asset::ApplicationKind::BackupSystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
