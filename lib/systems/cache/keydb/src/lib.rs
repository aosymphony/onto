//! # product-keydb
//!
//! Vendor: Snap Inc. (acquired the project from EQ Alpha
//! in 2022). **KeyDB** is a multi-threaded fork of Redis,
//! BSD-licensed (predates the Redis 7.4 license change).
//! Wire-compatible with Redis (RESP, RDB, AOF) — most
//! Redis clients work unmodified.
//!
//! Distinguishing features vs Redis:
//!   - **Multi-master active replication** — multiple
//!     nodes accept writes simultaneously, with
//!     last-write-wins conflict resolution.
//!   - **Multi-threading** — the work-stealing scheduler
//!     uses all cores, where Redis core (pre-Redis 8) is
//!     single-threaded.
//!   - **FLASH** — disk-backed key tier for keys that
//!     don't fit in RAM.
//!   - **TLS / OQS** — quantum-resistant TLS option.
//!
//! Notable KeyDB vocabulary:
//!   - **Active-replica** (`active-replica yes`) — turns
//!     on multi-master mode; differs from Redis's
//!     master-replica.
//!   - **Multi-threaded I/O** (`server-threads N` +
//!     `server-thread-affinity true`) — enables N worker
//!     threads.
//!   - Otherwise: same db namespaces, same Cluster mode
//!     hash-slot model, same Sentinel HA model as Redis.
//!
//! Backup model: identical to Redis — BGSAVE produces
//! RDB, BGREWRITEAOF rewrites AOF; tools targeting the
//! Redis on-disk format work against KeyDB. Active-
//! replica deployments need careful coordination — taking
//! a backup from any active master captures that master's
//! view at the time, but writes from peer masters in the
//! interim aren't included until they replicate in.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Topology {
    /// Single-node KeyDB.
    #[default]
    Standalone,
    /// Sentinel-managed master/replica pairs.
    Sentinel,
    /// Cluster mode (sharded with hash slots, like Redis
    /// Cluster).
    Cluster,
    /// Multi-master active replication — KeyDB-distinctive.
    /// All nodes accept writes; last-write-wins.
    ActiveReplica,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth.
    None,
    /// `requirepass` legacy auth.
    Password { password_env: String },
    /// ACL (KeyDB inherits Redis 6.0+ ACLs).
    Acl {
        username: String,
        password_env: String,
    },
    /// Mutual TLS — KeyDB also offers an OQS variant for
    /// quantum-resistant TLS.
    Mtls {
        client_cert: PathBuf,
        client_key: PathBuf,
        ca_cert: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Endpoint(s). Standalone: one `host:port`. Cluster /
    /// ActiveReplica: comma-separated bootstrap list.
    pub endpoint: String,
    #[serde(default)]
    pub topology: Topology,
    pub auth: Auth,
    /// Logical database number (standalone / sentinel only).
    #[serde(default)]
    pub db: u32,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("KeyDB client error: {0}")]
    Client(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("CLUSTERDOWN — cluster has unassigned slots: {0}")]
    ClusterDown(String),
    #[error("active-replica conflict — master `{master}` rejected write")]
    ActiveReplicaConflict { master: String },
    #[error("BGSAVE / BGREWRITEAOF failed: {0}")]
    BackgroundSaveFailed(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-keydb",
    category: "cache",
    vendor: "keydb",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
