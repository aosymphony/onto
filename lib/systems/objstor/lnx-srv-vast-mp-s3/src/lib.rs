//! # product-lnx-srv-vast-mp-s3
//!
//! Vendor: VAST Data. The VAST Data Platform **S3-server**
//! surface — sister to [`product-lnx-srv-vast-mp-smb`] +
//! [`product-lnx-srv-vast-mp-nfs`] (both in fs/) +
//! [`product-lnx-clt-vast`].
//!
//! Lives in `crates/ontos/objstor/` rather than `fs/`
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

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::NonPosix,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Deduplication,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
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


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-lnx-srv-vast-mp-s3",
    category: "objstor",
    vendor: "lnx-srv-vast-mp-s3",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
