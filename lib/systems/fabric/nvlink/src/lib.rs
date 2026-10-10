//! # product-nvlink
//!
//! NVIDIA NVLink — GPU-to-GPU direct interconnect (intra-server). Latest 
//! gen 5 (NVL5) at 1.8 TB/s; used in DGX / HGX systems for tight GPU 
//! coupling.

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
    id: "ontos-fabric-nvlink",
    category: "fabric",
    vendor: "nvlink",
    object_kinds: &[asif_entity::AssetKind::Network(asif_entity::NetworkKind::Switch)],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[asif_entity::RelationshipKind::ConnectedTo],
}}
