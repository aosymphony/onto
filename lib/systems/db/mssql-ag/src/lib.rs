//! # product-mssql-ag
//!
//! Vendor: Microsoft. Product-fndn crate for **SQL Server Always On
//! availability groups**.
//!
//! Not a deployment detail of [`ontos_db_mssql`]: an AG has a primary
//! that owns the log chain and secondaries that may be
//! backup-preferred, so WHERE a backup is taken changes whether the
//! chain stays restorable. The listener, not a host, is the identity.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Cluster / group identity as the topology names it.
    pub cluster_id: String,
    /// AG listener FQDN — the address that survives failover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listener: Option<String>,
    /// Replica endpoints, primary first when known.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replicas: Vec<String>,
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
    id: "ontos-db-mssql-ag",
    category: "db",
    vendor: "mssql-ag",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
