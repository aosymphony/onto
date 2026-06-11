//! # product-srv-weka-s3
//!
//! Vendor: WEKA. The WEKA **S3-server** surface against the
//! WekaFS namespace — exposes WEKA-managed buckets at the
//! gateway-pod S3 endpoint.
//!
//! Uses the `weka-` vendor-namespace prefix (parallel to
//! `ddn-srv-lustre`, `hcp-appliance`, etc.) — that is, the
//! product is identified by VENDOR rather than by the
//! HOST-OS + per-FS framing used in `lnx-srv-wekafs-X`. May
//! supersede the existing `lnx-srv-wekafs-s3` crate when the
//! family of `weka-srv-{smb,nfs,s3}` lands.
//!
//! Identity: (cluster_name, mgmt_endpoint, s3_endpoint)
//! triple. Operations: WEKA REST API at
//! `https://<mgmt_endpoint>:14000/api` for control;
//! S3 API on the gateway endpoint for data.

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

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Server,
    fndn_asset::FsAttribute::Distributed,
    fndn_asset::FsAttribute::NonPosix,
    fndn_asset::FsAttribute::Encryption,
    fndn_asset::FsAttribute::Tiering,
    fndn_asset::FsAttribute::Hpc,
    fndn_asset::FsAttribute::Ai,
    fndn_asset::FsAttribute::Lnx,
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
    id: "ontos-objstor-srv-weka-s3",
    category: "objstor",
    vendor: "srv-weka-s3",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Bucket)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
