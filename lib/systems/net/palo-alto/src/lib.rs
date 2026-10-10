//! # product-palo-alto
//!
//! Palo Alto Networks — PAN-OS firewalls (PA-series + Panorama mgmt + 
//! Prisma SD-WAN/Access cloud); REST + XML APIs.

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
    id: "ontos-net-palo-alto",
    category: "net",
    vendor: "palo-alto",
    // a firewall, not a switch — the Phase-4 category default was Switch for the
    // whole net class, which is wrong for the edge sub-tier.
    object_kinds: &[asif_entity::AssetKind::Network(asif_entity::NetworkKind::Firewall)],
    capabilities: &[asif_entity::KnownCapability::Discoverable],
    actions: &[asif_entity::KnownAction::Discover],
    links: &[asif_entity::RelationshipKind::ConnectedTo],
}}
