//! # product-lnx-srv-vast-mp-s3
//!
//! Vendor: VAST Data. The VAST Data Platform **S3-server**
//! surface — sister to [`product-lnx-srv-vast-mp-smb`] +
//! [`product-lnx-srv-vast-mp-nfs`] (both in fs/) +
//! [`product-lnx-clt-vast`].
//!
//! Lives in `crates/systems/objstor/` rather than `fs/`
//! per the workspace convention that S3-shaped surfaces of
//! a multiprotocol NAS are still object stores from the
//! consumer's perspective.
//!
//! Notable VAST S3 surface:
//!   - **Buckets** — each bucket is a view of a VAST
//!     directory; per-bucket lifecycle / versioning /
//!     object-lock policy via the VMS.
//!   - **Endpoints** — S3 traffic terminates on dedicated
//!     CNode ports + a VIP pool (default port 9020 plain /
//!     9021 TLS), distinct from the VMS REST control-plane.
//!   - **Auth** — S3 access-key / secret-key pairs issued
//!     via VMS; tied to a VAST user identity for cross-
//!     protocol access against the same files.
//!   - **Multipart + presigned URLs** — supported.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches the VMS UI cluster identity).
    pub cluster_name: String,
    /// VMS endpoint — `https://<mgmt_endpoint>/api`.
    pub mgmt_endpoint: String,
    /// S3 endpoint URL — typically a VIP plus the gateway
    /// port (e.g. `https://cluster.example.com:9021`).
    pub s3_endpoint: String,
    /// Optional tenant scope. None = the default tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
    /// Bucket names. Empty = all buckets visible on the
    /// cluster.
    #[serde(default)]
    pub buckets: Vec<String>,
}

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::NonPosix,
    foundation_asset::FsAttribute::Snapshot,
    foundation_asset::FsAttribute::Replication,
    foundation_asset::FsAttribute::Compression,
    foundation_asset::FsAttribute::Deduplication,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Ai,
    foundation_asset::FsAttribute::Enterprise,
    foundation_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("S3 endpoint `{endpoint}` unreachable: {message}")]
    EndpointUnreachable { endpoint: String, message: String },
    #[error("VMS REST error: {0}")]
    Vms(String),
    #[error("S3 HTTP {status}: {message}")]
    S3Http { status: u16, message: String },
    #[error("S3 auth error (HTTP {status}): {message}")]
    S3Auth { status: u16, message: String },
    #[error("tenant `{tenant}` not found in cluster `{cluster_name}`")]
    TenantNotFound { cluster_name: String, tenant: String },
    #[error("bucket `{bucket}` does not exist on cluster `{cluster_name}`")]
    BucketNotFound { cluster_name: String, bucket: String },
    #[error("multipart upload `{upload_id}` aborted: {message}")]
    MultipartAborted { upload_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}
