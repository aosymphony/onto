//! # product-aws-memorydb
//!
//! Vendor: AWS. **AWS MemoryDB** — Redis-compatible
//! managed service positioned as a **durable** in-memory
//! store (not just a cache). Originally launched 2021 as
//! "MemoryDB for Redis"; renamed "MemoryDB" in 2024 when
//! AWS embraced Valkey alongside Redis.
//!
//! Distinct from [`product-aws-elasticache`] in being
//! durable-by-default — every write is replicated to a
//! multi-AZ transactional log (ROC — Reliable Operations
//! Consistency) before the client gets an ack. ElastiCache
//! is cache-shaped (acks before replication); MemoryDB is
//! store-shaped (acks after).
//!
//! Notable MemoryDB vocabulary:
//!   - **Cluster** — the unit of management. Always
//!     cluster-mode-enabled (sharded with hash slots).
//!   - **Shards** — primary + 0-5 replicas per shard,
//!     all in different AZs.
//!   - **Configuration endpoint** — bootstraps clients into
//!     the shard topology.
//!   - **Snapshots** — same S3-backed model as
//!     ElastiCache; native daily + manual.
//!   - **Auth** — RBAC users + groups (Redis 6.0+ ACL
//!     model); IAM authentication available.
//!
//! Identity is the (cluster_name + aws_region) pair.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Engine {
    /// Redis-compatible engine.
    #[default]
    Redis,
    /// Valkey-compatible engine (added 2024).
    Valkey,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// RBAC user / group (Redis 6.0+ ACL model).
    Acl {
        user_id: String,
        password_env: String,
    },
    /// IAM authentication via AWS SDK.
    Iam { iam_role_arn: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// MemoryDB cluster name (CreateCluster --cluster-name).
    pub cluster_name: String,
    pub engine: Engine,
    pub aws_region: String,
    /// Configuration endpoint FQDN.
    pub configuration_endpoint: String,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("AWS API error: {0}")]
    AwsApi(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("cluster `{cluster_name}` not found in `{aws_region}`")]
    ClusterNotFound {
        cluster_name: String,
        aws_region: String,
    },
    #[error("ROC durability boundary exceeded — write rejected: {message}")]
    DurabilityBoundary { message: String },
    #[error("snapshot `{snapshot}` failed: {message}")]
    SnapshotFailed { snapshot: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-aws-memorydb",
    category: "cache",
    vendor: "aws-memorydb",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
