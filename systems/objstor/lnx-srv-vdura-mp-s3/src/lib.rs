//! # product-lnx-srv-vdura-mp-s3
//!
//! Vendor: VDURA (formerly Panasas). The PanFS **S3-gateway**
//! surface — sister to [`product-lnx-srv-vdura-mp-smb`],
//! [`product-lnx-srv-vdura-mp-nfs`], and
//! [`product-lnx-srv-vdura-mp-directflow`] (the SMB / NFS /
//! DirectFlow surfaces against the *same* PanFS data).
//!
//! Exposes PanFS volumes as S3-compatible buckets — useful
//! for AI / ML pipelines that write through the S3 API
//! (boto3, mlflow, dvc, …) but want the data in the same
//! namespace that HPC clients see via DirectFlow / NFS.
//!
//! Notable S3-gateway surface on PanFS:
//!   - **Bucket → volume** mapping — each bucket is rooted
//!     at a volume or subdirectory.
//!   - **S3 ops** — supports the core S3 API (PutObject,
//!     GetObject, ListObjectsV2, multipart, presigned URLs).
//!     Versioning + lifecycle support is vendor-specific.
//!   - **Auth** — S3 access-key / secret-key pair issued by
//!     the realm director; can be tied to a PanFS user for
//!     cross-protocol identity.
//!   - **Multipart** — large-object writes go through the
//!     S3 multipart upload flow; backed by PanFS's
//!     network-RAID striping.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Realm director hostname / management endpoint.
    pub realm_director: String,
    /// Realm name (cluster-wide management domain).
    pub realm: String,
    /// S3 endpoint URL — typically a realm-VIP plus the
    /// gateway port (e.g. `https://realm.example.com:9020`).
    pub s3_endpoint: String,
    /// Bucket names. Empty = all realm-visible buckets.
    #[serde(default)]
    pub buckets: Vec<String>,
}

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::NonPosix,
    foundation_asset::FsAttribute::Hpc,
    foundation_asset::FsAttribute::Ai,
    foundation_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("S3 endpoint `{endpoint}` unreachable: {message}")]
    EndpointUnreachable { endpoint: String, message: String },
    #[error("S3 HTTP {status}: {message}")]
    Http { status: u16, message: String },
    #[error("S3 auth error (HTTP {status}): {message}")]
    Auth { status: u16, message: String },
    #[error("bucket `{bucket}` does not exist in realm `{realm}`")]
    BucketNotFound { realm: String, bucket: String },
    #[error("multipart upload `{upload_id}` aborted: {message}")]
    MultipartAborted { upload_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}
