//! # product-nvswitch
//!
//! NVIDIA NVSwitch — switch chip that extends NVLink across N GPUs 
//! (NVLink Fabric); used in DGX H100 / B200 racks for fully-connected 
//! 8-72 GPU domains.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub fabric_id: String,
    pub mgmt_endpoint: String,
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
    id: "ontos-fabric-nvswitch",
    category: "fabric",
    vendor: "nvswitch",
    object_kinds: &[iasf_entity::AssetKind::Network(iasf_entity::NetworkKind::Switch)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[iasf_entity::RelationshipKind::ConnectedTo],
}}
