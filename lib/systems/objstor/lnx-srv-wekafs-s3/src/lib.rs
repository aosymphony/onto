//! # product-lnx-srv-wekafs-s3
//!
//! Vendor: WEKA. WekaFS **S3-server** surface — exposes
//! WekaFS data as S3-compatible buckets via dedicated
//! protocol-gateway pods. Targeted at AI / ML pipelines
//! (boto3 / mlflow / dvc / Spark / Trino) that read + write
//! against the same data NFS / SMB / native clients see.
//! Sister to [`product-lnx-srv-wekafs-smb`] +
//! [`product-lnx-srv-wekafs-nfs`] +
//! [`product-lnx-srv-wekafs`].
//!
//! Notable WekaFS S3 surface:
//!   - **Buckets** — each bucket maps to a WekaFS
//!     filesystem path; lifecycle / versioning configurable
//!     per-bucket.
//!   - **Endpoints** — S3 traffic terminates on
//!     gateway pods on dedicated ports, distinct from the
//!     WMS REST control-plane port 14000.
//!   - **Auth** — S3 access-key / secret-key issued via
//!     WMS; key pairs map to a WEKA user for cross-protocol
//!     identity.
//!   - **Multipart + presigned URLs** — supported.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `weka cluster info`).
    pub cluster_name: String,
    /// WMS endpoint — REST base
    /// `https://<mgmt_endpoint>:14000`.
    pub mgmt_endpoint: String,
    /// S3 endpoint URL — typically a cluster VIP plus the
    /// gateway port.
    pub s3_endpoint: String,
    /// WekaFS filesystem the buckets are rooted in.
    pub filesystem: String,
    /// Bucket names. Empty = all buckets visible on the
    /// cluster.
    #[serde(default)]
    pub buckets: Vec<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::NonPosix,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Tiering,
    iasf_entity::FsAttribute::Hpc,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("S3 endpoint `{endpoint}` unreachable: {message}")]
    EndpointUnreachable { endpoint: String, message: String },
    #[error("WMS HTTP error: {0}")]
    Wms(String),
    #[error("S3 HTTP {status}: {message}")]
    S3Http { status: u16, message: String },
    #[error("S3 auth error (HTTP {status}): {message}")]
    S3Auth { status: u16, message: String },
    #[error("filesystem `{filesystem}` not found / not authorised")]
    FilesystemNotFound { filesystem: String },
    #[error("bucket `{bucket}` does not exist on cluster `{cluster_name}`")]
    BucketNotFound { cluster_name: String, bucket: String },
    #[error("multipart upload `{upload_id}` aborted: {message}")]
    MultipartAborted { upload_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-lnx-srv-wekafs-s3",
    category: "objstor",
    vendor: "lnx-srv-wekafs-s3",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
