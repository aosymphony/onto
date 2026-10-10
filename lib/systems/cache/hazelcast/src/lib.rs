//! # product-hazelcast
//!
//! Vendor: Hazelcast Inc. **In-memory data grid (IMDG)** +
//! stream processing — Java-native distributed
//! computing platform. Used heavily in financial-services
//! (trade processing, real-time risk) + e-commerce (cart /
//! session caches at scale).
//!
//! Editions:
//!   - **Hazelcast Open Source** — Apache 2.0, the IMDG +
//!     basic Jet stream processing.
//!   - **Hazelcast Enterprise** — commercial, adds
//!     persistence (Hot Restart Store), CP subsystem
//!     hardening, security suite, advanced HD memory.
//!   - **Hazelcast Cloud** — managed-service.
//!
//! Notable Hazelcast vocabulary:
//!   - **Cluster** — set of members forming a single grid.
//!     Auto-discovery via TCP/IP / Multicast / Kubernetes /
//!     AWS / GCP / Azure providers.
//!   - **Cluster name** — distinguishes co-located clusters.
//!   - **Distributed data structures** — IMap, ICache,
//!     IQueue, ITopic, IList, ISet, MultiMap,
//!     ReplicatedMap, RingBuffer, IExecutorService,
//!     IAtomicLong / IAtomicReference (CP subsystem).
//!   - **Partitioning** — keyspace split into 271 (default)
//!     partitions, distributed across members.
//!   - **Backups** — per-data-structure replica count
//!     (sync vs async backups for failover).
//!   - **Persistence** — **Hot Restart Store** (Enterprise)
//!     persists to local disk for fast cluster restart;
//!     also **Tiered Storage** (since 5.2) for spillover.
//!   - **Jet** — built-in stream processing engine
//!     (DAG of operators on top of the IMDG).
//!   - **Management Center** — separate web UI / REST
//!     for cluster admin.
//!
//! Backup model:
//!   - **Hot Restart Store** (Enterprise) — file-system
//!     snapshot of the per-member persistent dir + cluster
//!     state file.
//!   - **MapStore / write-through** — persistence to an
//!     external store (RDBMS / Cassandra) per IMap; backup
//!     happens on the underlying store.
//!   - **Cluster-wide snapshot via Jet** (Enterprise) —
//!     `JetService.exportSnapshot` for in-flight pipeline
//!     state.
//!   - **Configuration export** — Management Center REST
//!     `/rest/cluster-config` JSON dump.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    /// Apache 2.0 open-source IMDG + Jet basics.
    #[default]
    OpenSource,
    /// Hazelcast Enterprise — commercial, Hot Restart
    /// Store, CP hardening, security suite.
    Enterprise,
    /// Hazelcast Cloud — managed-service.
    Cloud,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth (default; intra-VPC deployments).
    None,
    /// **Cluster password** (legacy group-name + password
    /// model, OSS).
    ClusterPassword {
        cluster_password_env: String,
    },
    /// **JAAS** — Enterprise login modules (LDAP / Kerberos
    /// / TLS cert / custom).
    Jaas { login_module: String },
    /// **Cloud** — Hazelcast Cloud discovery + token.
    Cloud {
        cluster_name: String,
        discovery_token_env: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (Hazelcast 4.0+ — replaced the legacy
    /// `group-name`).
    pub cluster_name: String,
    /// Comma-separated `host:port` member list (typically
    /// at least one seed; the rest are auto-discovered).
    pub members: String,
    pub edition: Edition,
    pub auth: Auth,
    /// Optional Management Center REST endpoint —
    /// `https://<mgmt>:8080`. For configuration export +
    /// cluster admin queries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub management_center_url: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Hazelcast client error: {0}")]
    Client(String),
    #[error("auth handshake failed: {0}")]
    Auth(String),
    #[error("cluster `{cluster_name}` unreachable / no members responding")]
    ClusterUnreachable { cluster_name: String },
    #[error("data structure `{name}` not found / not authorised")]
    DataStructureNotFound { name: String },
    #[error("Hot Restart Store not enabled (Enterprise feature)")]
    HotRestartNotAvailable,
    #[error("Jet snapshot export failed: {0}")]
    JetSnapshotFailed(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-hazelcast",
    category: "cache",
    vendor: "hazelcast",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
