//! # product-redis
//!
//! Vendor: Redis Inc. (formerly Redis Labs). The dominant
//! in-memory data structure store. Single-node + Sentinel
//! HA + Cluster modes; Redis Stack adds modules
//! (RedisJSON, RediSearch, RedisTimeSeries, RedisGraph,
//! RedisBloom).
//!
//! **License history matters for backup vendors targeting
//! Redis** — Redis Inc. relicensed Redis 7.4+ under the dual
//! RSALv2 + SSPLv1 model in March 2024. Linux Fndn
//! responded with the **Valkey** fork (BSD-licensed
//! community continuation). Redis Inc. then re-added an
//! AGPLv3 option for Redis 8.0 in May 2025. The wire
//! protocol (RESP) and the on-disk formats (RDB / AOF)
//! remain compatible across Redis / Valkey / KeyDB /
//! Dragonfly / Garnet — backup tools target the protocol +
//! formats, not the implementation.
//!
//! Notable Redis vocabulary:
//!   - **Database (db)** — numbered logical namespaces
//!     within a single instance (`SELECT 0` … `SELECT 15`).
//!     Cluster mode disables this — only `db 0` allowed.
//!   - **Cluster** — sharded mode with hash slots
//!     (16384 slots distributed across master nodes).
//!     Each slot has a master + replicas.
//!   - **Sentinel** — separate process for HA monitoring +
//!     failover of master/replica pairs (non-cluster).
//!   - **RDB** — point-in-time binary snapshot of the
//!     dataset.
//!   - **AOF** (Append Only File) — sequential log of
//!     write commands; replayable for recovery.
//!   - **Replication** — async master → replica
//!     (`replicaof` / `slaveof`).
//!   - **Modules** — loadable .so plugins; per-module
//!     persistence semantics.
//!
//! Backup model:
//!   - **BGSAVE** triggers an async RDB dump.
//!   - **BGREWRITEAOF** triggers an async AOF rewrite.
//!   - **REPLICAOF** + DEBUG SLEEP — replicate to a
//!     dedicated backup node, snapshot it, then resume.
//!   - **CLUSTER SHARDS** + per-shard BGSAVE for cluster
//!     backups.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Topology {
    /// Single-node Redis.
    #[default]
    Standalone,
    /// Sentinel-managed master/replica pairs (HA).
    Sentinel,
    /// Cluster mode — sharded with hash slots.
    Cluster,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth — `requirepass` not set.
    None,
    /// `requirepass` — single-secret legacy auth.
    /// Sent as `AUTH <password>`.
    Password { password_env: String },
    /// **ACL** (Redis 6.0+) — per-user named credentials
    /// with command + key pattern allow-lists. Sent as
    /// `AUTH <username> <password>`.
    Acl {
        username: String,
        password_env: String,
    },
    /// Mutual TLS — client cert as identity (Redis 6.0+
    /// with TLS support compiled in).
    Mtls {
        client_cert: PathBuf,
        client_key: PathBuf,
        ca_cert: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Endpoint(s). Standalone / Sentinel: one
    /// `host:port` (Sentinel resolves master via the
    /// Sentinel cluster — separate sentinels list below).
    /// Cluster: a comma-separated bootstrap-node list;
    /// the rest are discovered via CLUSTER SHARDS.
    pub endpoint: String,
    /// Topology — affects backup / failover semantics.
    #[serde(default)]
    pub topology: Topology,
    /// Sentinel mode only: comma-separated list of
    /// `host:port` Sentinel endpoints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sentinels: Option<String>,
    /// Sentinel mode only: master name registered with the
    /// Sentinel cluster (e.g. `mymaster`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_name: Option<String>,
    pub auth: Auth,
    /// Logical database number (standalone / sentinel only —
    /// cluster mode rejects SELECT). Default 0.
    #[serde(default)]
    pub db: u32,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Redis client error: {0}")]
    Client(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("CLUSTERDOWN — cluster has unassigned slots: {0}")]
    ClusterDown(String),
    #[error("MASTERDOWN — Sentinel master `{master_name}` unreachable")]
    MasterDown { master_name: String },
    #[error("READONLY — connected to a replica, write rejected")]
    Readonly,
    #[error("BGSAVE / BGREWRITEAOF failed: {0}")]
    BackgroundSaveFailed(String),
    #[error("RDB / AOF parse error: {0}")]
    PersistenceFormat(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-redis",
    category: "cache",
    vendor: "redis",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
