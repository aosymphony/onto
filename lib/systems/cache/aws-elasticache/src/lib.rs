//! # product-aws-elasticache
//!
//! Vendor: AWS (managed-service for OSS engines).
//! **AWS ElastiCache** — fully-managed Redis OSS, Valkey
//! (the BSD-licensed Redis fork, since AWS embraced it
//! after Redis's 2024 license change), and Memcached.
//! Distinct from on-prem [`product-redis`] /
//! [`product-memcached`] / [`product-keydb`] — the
//! control plane is the AWS RDS-style API, not the
//! engine's native admin commands.
//!
//! Notable ElastiCache vocabulary:
//!   - **Replication group** (Redis / Valkey) — Multi-AZ
//!     primary + replicas, Cluster mode enabled or not.
//!   - **Cluster** (Memcached) — multi-node, no replicas.
//!   - **Configuration endpoint** vs **node endpoints** —
//!     for cluster-mode-enabled Redis / Memcached, clients
//!     bootstrap via the configuration endpoint and
//!     auto-discover nodes.
//!   - **Snapshots** — automatic + manual; stored in S3 in
//!     the AWS-managed format. Cross-region copy supported.
//!   - **Global Datastore** — cross-region active-passive
//!     replication for Redis / Valkey.
//!   - **Auth** — RBAC with users + groups (Redis 6.x+);
//!     legacy AUTH token; IAM authentication (Redis 7.x+).
//!
//! Identity is the (replication_group_id / cluster_id +
//! aws_region) pair. Operations: AWS RDS-style API
//! (CreateReplicationGroup / DescribeReplicationGroups /
//! CreateSnapshot / etc.).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Engine {
    /// Redis OSS — Redis Inc.'s codebase (RSALv2/SSPLv1
    /// since 7.4); ElastiCache offered both pre- and post-
    /// license-change versions.
    #[default]
    Redis,
    /// Valkey — the BSD-licensed Redis fork that AWS adopted
    /// after Redis's 2024 license change. Wire-compatible
    /// with Redis.
    Valkey,
    /// Memcached.
    Memcached,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Auth {
    /// No auth.
    None,
    /// Legacy AUTH token (Redis pre-6.0).
    AuthToken { token_env: String },
    /// **RBAC user / group** (Redis 6.0+, Valkey).
    Acl {
        user_id: String,
        password_env: String,
    },
    /// **IAM** (Redis 7.0+ on ElastiCache, Valkey). The
    /// connecting principal is an AWS IAM identity; auth
    /// happens via the SDK at connect time.
    Iam { iam_role_arn: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Replication-group ID (Redis / Valkey) or cluster
    /// ID (Memcached).
    pub identifier: String,
    pub engine: Engine,
    /// AWS region (e.g. `us-east-1`).
    pub aws_region: String,
    /// Configuration endpoint FQDN — for cluster-mode-
    /// enabled Redis / Valkey or any Memcached cluster.
    /// None for cluster-mode-disabled Redis (use the
    /// primary endpoint directly).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration_endpoint: Option<String>,
    pub auth: Auth,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("AWS API error: {0}")]
    AwsApi(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error("replication-group / cluster `{identifier}` not found in `{aws_region}`")]
    NotFound {
        identifier: String,
        aws_region: String,
    },
    #[error("snapshot `{snapshot}` failed: {message}")]
    SnapshotFailed { snapshot: String, message: String },
    #[error("Global Datastore `{datastore}` cross-region replication degraded: {message}")]
    GlobalDatastore { datastore: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-cache-aws-elasticache",
    category: "cache",
    vendor: "aws-elasticache",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
