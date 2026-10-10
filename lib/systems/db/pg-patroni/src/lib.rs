//! # product-pg-patroni
//!
//! Product-fndn crate for **Patroni-managed PostgreSQL** — HA
//! clusters where Patroni holds the leader election in a DCS (etcd,
//! Consul or ZooKeeper).
//!
//! Separate from [`ontos_db_pg`] because the leader is not a fixed
//! host: an extractor must ask the DCS (or Patroni's REST API) who
//! is primary right now, and a backup aimed at a stale leader either
//! fails or silently captures a replica.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Cluster / group identity as the topology names it.
    pub cluster_id: String,
    /// Patroni REST endpoints of the cluster members.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<String>,
    /// DCS the leader election runs in (etcd / consul / zookeeper).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dcs: Option<String>,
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
    id: "ontos-db-pg-patroni",
    category: "db",
    vendor: "pg-patroni",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
