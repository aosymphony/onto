//! # product-nutanix
//!
//! Vendor: Nutanix Inc. Product-fndn crate for Nutanix
//! Prism Central / Element — `base_url` is the Prism URL.
//! Native auth is Basic.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::HttpServiceAuth as Auth;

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
    id: "ontos-virt-nutanix",
    category: "vm",
    vendor: "nutanix",
    object_kinds: &[asif_entity::AssetKind::Compute(asif_entity::ComputeKind::VirtualMachine)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: u32 = 100;
        assert_eq!(default_page_size(), expect);
    }
}
