//! # product-dragonfly
//!
//! Vendor: Dragonfly Inc. (commercial steward; open-core).
//! BSL-licensed (Business Source License — converts to
//! permissive after 4 years per release). **Dragonfly DB**
//! is a from-scratch implementation of the Redis +
//! Memcached protocols, designed for modern hardware
//! (large NUMA nodes, many cores, lots of RAM).
//!
//! Distinguishing features vs Redis / KeyDB:
//!   - **Shared-nothing per-thread architecture** —
//!     each thread owns a slice of the keyspace; no
//!     coordination on the hot path. Single-server
//!     throughput typically 10-25× Redis.
//!   - **Snapshotting** — multi-threaded by design
//!     (Redis BGSAVE forks; Dragonfly does in-process).
//!   - **Vertical scale-up** — designed for one large
//!     node rather than Redis Cluster's sharding.
//!     Dragonfly Cloud / Swarm address horizontal scale.
//!   - **Wire-compatible with Redis (RESP2 + RESP3) AND
//!     Memcached** — clients work unmodified.
//!
//! Notable Dragonfly vocabulary:
//!   - **Snapshot file** — DFS (Dragonfly Snapshot) format,
//!     not Redis RDB. RDB import / export is supported as
//!     a migration aid.
//!   - **Cluster mode** — Redis-Cluster-compatible
//!     hash-slot model.
//!   - **Search** (since 1.20) — built-in full-text /
//!     vector search, RediSearch-compatible.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    /// RESP — Redis protocol (Dragonfly's default).
    #[default]
    Redis,
    /// Memcached binary protocol.
    Memcached,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth.
    None,
    /// `requirepass` legacy auth (Redis protocol).
    Password { password_env: String },
    /// ACL — Dragonfly inherits Redis 6.0+ ACL semantics.
    Acl {
        username: String,
        password_env: String,
    },
    /// Mutual TLS.
    Mtls {
        client_cert: PathBuf,
        client_key: PathBuf,
        ca_cert: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Endpoint `host:port`. Cluster: comma-separated
    /// bootstrap list.
    pub endpoint: String,
    pub protocol: Protocol,
    pub auth: Auth,
    /// Logical database number (Redis-protocol mode only).
    #[serde(default)]
    pub db: u32,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Dragonfly client error: {0}")]
    Client(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("DFS / RDB snapshot failed: {0}")]
    SnapshotFailed(String),
    #[error("CLUSTERDOWN: {0}")]
    ClusterDown(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-dragonfly",
    category: "cache",
    vendor: "dragonfly",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
