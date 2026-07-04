//! # product-nutanix
//!
//! Vendor: Nutanix Inc. Product-fndn crate for Nutanix
//! Prism Central / Element — `base_url` is the Prism URL.
//! Native auth is Basic.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fndn_asset::HttpServiceAuth as Auth;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Prism Central base URL — e.g.
    /// `https://prism.example.com:9440`. Single-cluster
    /// deployments can point at the Prism Element VIP.
    pub base_url: String,
    pub auth: Auth,
    /// Page size for each list call. Defaults to 100.
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_page_size() -> u32 { 100 }

#[derive(Debug, Error)]
pub enum Error {
    #[error("auth: {0}")]
    Auth(String),
    #[error("transport ({0}): {1}")]
    Transport(String, String),
    #[error("Prism API ({phase}): status={status}, body={body}")]
    Api { phase: String, status: u16, body: String },
    #[error("parse ({0}): {1}")]
    Parse(String, String),
    #[error("json ({0}): {1}")]
    Json(String, String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-vm-nutanix",
    category: "vm",
    vendor: "nutanix",
    object_kinds: &[fndn_asset::AssetKind::Compute(fndn_asset::ComputeKind::VirtualMachine)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
