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
    object_kinds: &[fnas_asset::AssetKind::Network(fnas_asset::NetworkKind::Firewall)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable],
    actions: &[fnas_asset::KnownAction::Discover],
    links: &[fnas_asset::RelationshipKind::ConnectedTo],
}}
