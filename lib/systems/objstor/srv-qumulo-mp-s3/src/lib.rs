//! # product-srv-qumulo-mp-s3
//!
//! Vendor: Qumulo Inc. **Qumulo Core** scale-out NAS — this
//! crate scopes specifically to **Qumulo S3** (the S3-API
//! gateway added in recent Qumulo Core releases). Sister to
//! [`product-srv-qumulo-mp-smb`] +
//! [`product-srv-qumulo-mp-nfs`].
//!
//! ## The `-mp-` infix
//!
//! `mp` = **multiprotocol**. Buckets are rooted in the same
//! Qumulo directory tree that SMB shares + NFS exports
//! address; the unified ACL engine arbitrates cross-protocol
//! access. AI / ML pipelines that prefer the S3 API
//! (boto3, mlflow, dvc, Spark / Trino) read + write the
//! same files HPC / enterprise clients see via SMB or NFS.
//!
//! Notable Qumulo S3 surface:
//!   - **Buckets** — created via REST / `qq s3
//!     add_bucket`. Each bucket is rooted at a Qumulo path
//!     (typically a directory at the FS root or under
//!     `/buckets`).
//!   - **Endpoints** — S3 traffic terminates on dedicated
//!     ports (default 9000 plain / 9000 TLS depending on
//!     deploy config), distinct from the REST control-plane
//!     port 8000.
//!   - **Auth** — S3 access-key / secret-key pairs issued
//!     via REST; tied to a Qumulo user account so SMB / NFS
//!     / S3 share the same identity.
//!   - **Multipart + presigned URLs** — supported.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Hosting {
    #[default]
    OnPrem,
    CloudAws,
    CloudAzure,
    CloudGcp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `qq node_state get`).
    pub cluster_name: String,
    /// Management endpoint — REST base
    /// `https://<mgmt_endpoint>:8000`.
    pub mgmt_endpoint: String,
    /// S3 endpoint URL — typically a cluster VIP plus the
    /// S3 gateway port (e.g. `https://cluster.example.com:9000`).
    pub s3_endpoint: String,
    /// Hosting model.
    #[serde(default)]
    pub hosting: Hosting,
    /// Bucket names. Empty = all buckets visible on the
    /// cluster.
    #[serde(default)]
    pub buckets: Vec<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::NonPosix,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("S3 endpoint `{endpoint}` unreachable: {message}")]
    EndpointUnreachable { endpoint: String, message: String },
    #[error("Qumulo REST HTTP error: {0}")]
    Rest(String),
    #[error("S3 HTTP {status}: {message}")]
    S3Http { status: u16, message: String },
    #[error("S3 auth error (HTTP {status}): {message}")]
    S3Auth { status: u16, message: String },
    #[error("qq CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    QqCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("bucket `{bucket}` does not exist on cluster `{cluster_name}`")]
    BucketNotFound { cluster_name: String, bucket: String },
    #[error("multipart upload `{upload_id}` aborted: {message}")]
    MultipartAborted { upload_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-srv-qumulo-mp-s3",
    category: "objstor",
    vendor: "srv-qumulo-mp-s3",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
