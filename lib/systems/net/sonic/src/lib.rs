//! # product-sonic
//!
//! SONiC — the open network operating system (Linux Foundation), not a vendor.
//! It runs on whitebox and britebox switches from Dell, Edgecore, Celestica,
//! Accton, NVIDIA (Spectrum) and others, which is why ONE plugin covers a
//! large slice of an estate that would otherwise need several.
//!
//! Northbound: `sonic-mgmt-framework` REST (RESTCONF-shaped, serving OpenConfig
//! models) and gNMI. The OpenConfig coverage is partial and build-dependent —
//! `openconfig-interfaces` is dependable, `openconfig-platform` much less so —
//! so a discoverer must treat the platform tree as optional.
//!
//! Keying on the OS rather than the hardware vendor is deliberate: what
//! determines discovery is the management API, and every SONiC box answers the
//! same one whoever built the metal.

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

// ── ontology registration ─────────────────────────────────────────────
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-net-sonic",
    category: "net",
    vendor: "sonic",
    object_kinds: &[iasf_entity::AssetKind::Network(iasf_entity::NetworkKind::Switch)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable],
    actions: &[iasf_entity::KnownAction::Discover],
    links: &[iasf_entity::RelationshipKind::ConnectedTo],
}}
