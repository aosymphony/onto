//! # product-cohesity
//!
//! Vendor: Cohesity Inc. Product-fndn crate for Cohesity
//! DataProtect. Native auth is API key; `domain` scopes the
//! authentication to a specific tenant/domain.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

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
    object_kinds: &[asif_entity::AssetKind::Application(asif_entity::ApplicationKind::BackupSystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
