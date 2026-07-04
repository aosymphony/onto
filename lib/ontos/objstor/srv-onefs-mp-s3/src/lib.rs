//! # product-srv-onefs-mp-s3
//!
//! Vendor: Dell Technologies. The OneFS **S3-server** surface
//! — sister to [`product-srv-onefs-mp-smb`] and
//! [`product-srv-onefs-mp-nfs`]. Same OneFS cluster identity
//! (cluster name + mgmt endpoint + access zone) plus
//! S3-shaped vocabulary.
//!
//! OneFS S3 enables AI / ML / analytics tools that speak the
//! S3 API (boto3, mlflow, dvc, Spark / Trino S3 reads) to
//! access the same files SMB and NFS clients see — buckets
//! map to OneFS directories, with cross-protocol locking +
//! permission arbitration handled by the unified ACL
//! engine.
//!
//! Notable S3-server surface on OneFS:
//!   - **Buckets** — each bucket is rooted at a directory
//!     within an access zone. Per-bucket ACL + object-lock
//!     policy.
//!   - **Endpoints** — S3 traffic terminates on dedicated
//!     ports (default 9020 plain / 9021 TLS), distinct from
//!     the PAPI control-plane port 8080.
//!   - **Auth** — S3 access-key / secret-key issued by the
//!     PAPI; key pairs map to a OneFS user account, so SMB /
//!     NFS / S3 share the same identity.
//!   - **Multipart upload** + **versioning** — supported;
//!     bucket-level toggles.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccessPath {
    /// PAPI REST at `https://<cluster>:8080/platform/...`.
    #[default]
    Papi,
    /// `isi` SSH-CLI on a cluster node.
    IsiCli,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches `isi cluster identity view`).
    pub cluster_name: String,
    /// Management endpoint — typically a SmartConnect VIP or
    /// a node FQDN. For PAPI: `https://<host>:8080`.
    pub mgmt_endpoint: String,
    /// S3 endpoint URL — e.g. `https://<smartconnect>:9021`.
    /// Distinct from `mgmt_endpoint` (the control-plane PAPI
    /// port).
    pub s3_endpoint: String,
    /// Optional access zone scope. None = the System zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_zone: Option<String>,
    /// Bucket names within the access zone. Empty = all
    /// buckets visible in the zone.
    #[serde(default)]
    pub buckets: Vec<String>,
    /// Wire access path for the OneFS *control* plane (PAPI
    /// vs `isi` SSH-CLI). Independent of the S3 data path.
    #[serde(default)]
    pub access: AccessPath,
}

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Server,
    fndn_asset::FsAttribute::Distributed,
    fndn_asset::FsAttribute::NonPosix,
    fndn_asset::FsAttribute::Snapshot,
    fndn_asset::FsAttribute::Replication,
    fndn_asset::FsAttribute::Compression,
    fndn_asset::FsAttribute::Deduplication,
    fndn_asset::FsAttribute::Encryption,
    fndn_asset::FsAttribute::Quotas,
    fndn_asset::FsAttribute::Enterprise,
    fndn_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("S3 endpoint `{endpoint}` unreachable: {message}")]
    EndpointUnreachable { endpoint: String, message: String },
    #[error("PAPI HTTP error: {0}")]
    Papi(String),
    #[error("S3 HTTP {status}: {message}")]
    S3Http { status: u16, message: String },
    #[error("S3 auth error (HTTP {status}): {message}")]
    S3Auth { status: u16, message: String },
    #[error("isi CLI failed ({phase}): exit={exit_code}, stderr={stderr}")]
    IsiCliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("access zone `{zone}` does not exist on `{cluster_name}`")]
    AccessZoneNotFound { cluster_name: String, zone: String },
    #[error("bucket `{bucket}` does not exist in access zone `{zone}`")]
    BucketNotFound { zone: String, bucket: String },
    #[error("multipart upload `{upload_id}` aborted: {message}")]
    MultipartAborted { upload_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-srv-onefs-mp-s3",
    category: "objstor",
    vendor: "srv-onefs-mp-s3",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Bucket)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
