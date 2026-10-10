//! # product-cxl
//!
//! Compute Express Link — open standard for memory-coherent 
//! CPU↔accelerator + memory pooling. CXL.io (PCIe-like) / CXL.cache 
//! (coherent) / CXL.mem (memory). 1.x → 3.x evolution.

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
    id: "ontos-fabric-cxl",
    category: "fabric",
    vendor: "cxl",
    object_kinds: &[asif_entity::AssetKind::Network(asif_entity::NetworkKind::Switch)],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[asif_entity::RelationshipKind::ConnectedTo],
}}
