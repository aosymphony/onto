//! # product-ora-rac
//!
//! Vendor: Oracle. Product-fndn crate for **Oracle RAC** — Real
//! Application Clusters: several instances over ONE shared database.
//!
//! A separate system from [`ontos_db_ora`] because extraction differs
//! in kind, not degree: there is one database to back up but many
//! instances to reach, the backup must be taken against a node that
//! can see shared storage, and an RMAN channel allocated per instance
//! parallelises what a standalone cannot.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Cluster / group identity as the topology names it.
    pub cluster_id: String,
    /// SCAN name or the per-node listener endpoints.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<String>,
    /// Shared-storage kind (ASM, ACFS, a clustered filesystem) —
    /// decides which node can take the backup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_storage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Never serialized back out.
    #[serde(default, skip_serializing)]
    pub password: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("topology: {0}")]
    Topology(String),
    #[error("parse: {0}")]
    Parse(String),
    #[error("malformed config: {0}")]
    Config(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_topology_is_more_than_one_endpoint() {
        let c = Config { cluster_id: "c1".into(), ..Default::default() };
        let j = serde_json::to_string(&c).unwrap();
        assert!(j.contains("c1"));
        assert!(!j.contains("password"), "credentials never round-trip: {j}");
    }
}

// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-ora-rac",
    category: "db",
    vendor: "ora-rac",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
