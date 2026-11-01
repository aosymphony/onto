//! # product-mongodb-sharded
//!
//! Vendor: MongoDB Inc. Product-fndn crate for **sharded MongoDB
//! clusters**.
//!
//! Separate from [`ontos_db_mongodb`] because a sharded cluster has no
//! single database to copy: the config servers hold the shard map and
//! each shard holds a slice, so a restorable backup needs a
//! consistent point across all of them plus the config metadata.
//! Backing up one shard is not backing up the database.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Cluster / group identity as the topology names it.
    pub cluster_id: String,
    /// mongos routers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub routers: Vec<String>,
    /// Config-server replica-set URI — the shard map lives here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_servers: Option<String>,
    /// Per-shard replica-set URIs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shards: Vec<String>,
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
    id: "ontos-db-mongodb-sharded",
    category: "db",
    vendor: "mongodb-sharded",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
