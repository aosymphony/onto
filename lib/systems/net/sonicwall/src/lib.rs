//! # product-sonicwall
//!
//! SonicWall — SonicOS firewalls (NSa / TZ / NSv series + Capture 
//! Security Appliance); REST API + CLI.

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
    id: "ontos-net-sonicwall",
    category: "net",
    vendor: "sonicwall",
    object_kinds: &[fnas_asset::AssetKind::Network(fnas_asset::NetworkKind::Switch)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable],
    actions: &[fnas_asset::KnownAction::Discover],
    links: &[fnas_asset::RelationshipKind::ConnectedTo],
}}
