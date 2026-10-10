//! # product-brocade
//!
//! Brocade Fibre Channel SAN switching (Broadcom-owned post-2016 
//! acquisition) — Gen 6 / Gen 7 / Gen 8 SAN directors + edge switches. 
//! Fabric OS (FOS) + Brocade SANnav management. Dominant FC SAN vendor.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub fabric_name: String,
    pub mgmt_endpoint: String,
    pub auth_credentials_env: String,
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
    id: "ontos-stor-brocade-san",
    category: "stor-net",
    vendor: "brocade",
    object_kinds: &[asif_entity::AssetKind::Network(asif_entity::NetworkKind::Switch)],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[asif_entity::RelationshipKind::ConnectedTo],
}}
