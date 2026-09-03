//! # product-cumulus
//!
//! NVIDIA Cumulus Linux — Debian-based NOS for whitebox switches; 
//! standard Linux networking stack + NCLU / NVIDIA Air.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub mgmt_endpoint: String,
    pub auth_token_env: String,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP / API error: {0}")]
    Api(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-net-cumulus",
    category: "net",
    vendor: "cumulus",
    object_kinds: &[iasf_entity::AssetKind::Network(iasf_entity::NetworkKind::Switch)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[iasf_entity::RelationshipKind::ConnectedTo],
}}
