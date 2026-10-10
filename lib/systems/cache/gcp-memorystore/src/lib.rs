//! # product-gcp-memorystore
//!
//! Vendor: Google Cloud (managed-service for OSS engines).
//! **GCP Memorystore** — Google Cloud's managed Redis +
//! Valkey + Memcached service. Distinct from on-prem
//! [`product-redis`] / [`product-memcached`] — control
//! plane is the GCP Memorystore Admin API.
//!
//! Memorystore split:
//!   - **Memorystore for Redis** — original; Standard
//!     and Basic tiers.
//!   - **Memorystore for Redis Cluster** — newer (2023+);
//!     cluster-mode-enabled, scales horizontally.
//!   - **Memorystore for Valkey** — added 2024 to track
//!     the Linux Fndn Valkey fork.
//!   - **Memorystore for Memcached** — managed Memcached.
//!
//! Notable Memorystore vocabulary:
//!   - **Project** + **region** + **instance ID** — GCP-
//!     standard scoping.
//!   - **Discovery endpoint** (Cluster) — bootstraps
//!     clients into the shard topology.
//!   - **Read replicas** (Standard tier Redis) — async
//!     replicas for read-scale.
//!   - **Auth** — AUTH string + IAM (Memorystore for
//!     Redis 7.x+); Memorystore for Memcached uses VPC
//!     network policies (no per-connection auth).
//!
//! Identity is the (instance_id + project + region)
//! triple.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Engine {
    #[default]
    Redis,
    /// Memorystore for Redis Cluster — cluster-mode-enabled
    /// horizontal scale.
    RedisCluster,
    /// Memorystore for Valkey — the LF Valkey fork.
    Valkey,
    /// Memorystore for Memcached.
    Memcached,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// Standard — multi-AZ replication.
    #[default]
    Standard,
    /// Basic — single-AZ, no replicas (Redis only).
    Basic,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth.
    None,
    /// AUTH string (Redis legacy).
    AuthString { auth_env: String },
    /// IAM authentication (Memorystore for Redis 7.x+).
    Iam {
        service_account_email: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Memorystore instance ID.
    pub instance_id: String,
    /// GCP project ID.
    pub project: String,
    /// GCP region (e.g. `us-central1`).
    pub region: String,
    pub engine: Engine,
    pub tier: Tier,
    /// Discovery endpoint (Memorystore for Redis Cluster +
    /// Memcached). None for non-cluster Redis (use the
    /// primary endpoint).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discovery_endpoint: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("Memorystore Admin API error: {0}")]
    Admin(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("instance `{instance_id}` not found in project `{project}`")]
    InstanceNotFound {
        project: String,
        instance_id: String,
    },
    #[error("VPC network policy denied connection to `{instance_id}`")]
    NetworkPolicyDenied { instance_id: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-gcp-memorystore",
    category: "cache",
    vendor: "gcp-memorystore",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
