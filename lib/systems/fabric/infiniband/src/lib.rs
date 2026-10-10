//! # product-infiniband
//!
//! InfiniBand — NVIDIA Mellanox-stewarded high-perf interconnect (HDR / 
//! NDR / XDR generations); subnet manager, GUID-based addressing, RDMA 
//! verbs API. Dominant HPC fabric; also carries storage (NVMe-over-IB, 
//! SRP).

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
    id: "ontos-fabric-infiniband",
    category: "fabric",
    vendor: "infiniband",
    object_kinds: &[asif_entity::AssetKind::Network(asif_entity::NetworkKind::Switch)],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[asif_entity::RelationshipKind::ConnectedTo],
}}
