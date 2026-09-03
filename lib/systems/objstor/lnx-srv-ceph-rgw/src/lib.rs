//! # product-lnx-srv-ceph-rgw
//!
//! Vendor: Ceph Fndn / Red Hat. **Ceph RADOS
//! Gateway (RGW)** — the S3- and Swift-compatible object
//! endpoint on top of a Ceph RADOS cluster. The canonical
//! Ceph object surface; deployed as one or more `radosgw`
//! daemons behind a load-balancer / VIP.
//!
//! Lives in `crates/ontos/objstor/` per the convention
//! that S3-shaped surfaces sit in objstor/ regardless of
//! whether the underlying implementation is also a NAS /
//! filesystem cluster.
//!
//! Sister to [`product-lnx-srv-ceph-smb`] +
//! [`product-lnx-srv-ceph-nfs`] (CephFS gateway sisters in
//! fs/) and `product-ceph` (cluster vocabulary in stor/).
//!
//! Notable RGW surface:
//!   - **Realms / zonegroups / zones** — RGW's multi-site
//!     namespace model (a single realm spans multiple
//!     zonegroups across geos; zones replicate within a
//:     zonegroup).
//!   - **Buckets** — created via S3 / Swift / `radosgw-admin
//!     bucket create`. Per-bucket policies (versioning,
//!     lifecycle, object-lock, server-side encryption with
//!     SSE-S3 / SSE-KMS, ACL, CORS).
//!   - **Auth** — S3 access-key / secret-key issued via
//!     `radosgw-admin user create`; STS / Keystone / OIDC
//!     for federated identity; Swift tempauth.
//!   - **Endpoints** — civetweb / beast HTTP frontend on
//!     port 8080 (default); production deployments place a
//!     load-balancer (HAProxy / nginx / dedicated VIP) in
//!     front for TLS termination + multi-RGW-daemon
//!     load balancing.
//!   - **Multipart + presigned URLs + object-lock** —
//!     supported.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Ceph cluster name (matches `ceph -s` output;
    /// default `ceph`).
    pub cluster_name: String,
    /// Path to ceph.conf (default `/etc/ceph/ceph.conf`).
    pub ceph_conf: PathBuf,
    /// S3 endpoint URL — typically a VIP plus the gateway
    /// port (e.g. `https://rgw.example.com:8080`).
    pub s3_endpoint: String,
    /// Realm name (None = the default realm).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    /// Zonegroup name (None = the default zonegroup).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zonegroup: Option<String>,
    /// Zone name (None = the default zone).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    /// Bucket names. Empty = all RGW-visible buckets.
    #[serde(default)]
    pub buckets: Vec<String>,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::NonPosix,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("RGW endpoint `{endpoint}` unreachable: {message}")]
    EndpointUnreachable { endpoint: String, message: String },
    #[error("S3 HTTP {status}: {message}")]
    S3Http { status: u16, message: String },
    #[error("S3 auth error (HTTP {status}): {message}")]
    S3Auth { status: u16, message: String },
    #[error("ceph.conf `{path}` parse error: {message}")]
    CephConfParse { path: PathBuf, message: String },
    #[error("radosgw-admin failed ({phase}): exit={exit_code}, stderr={stderr}")]
    RadosgwAdminFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("realm `{realm}` not found")]
    RealmNotFound { realm: String },
    #[error("bucket `{bucket}` does not exist on cluster `{cluster_name}`")]
    BucketNotFound { cluster_name: String, bucket: String },
    #[error("multi-site replication degraded between zones `{src}` ↔ `{dst}`: {message}")]
    MultisiteReplicationDegraded {
        src: String,
        dst: String,
        message: String,
    },
    #[error("multipart upload `{upload_id}` aborted: {message}")]
    MultipartAborted { upload_id: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-objstor-lnx-srv-ceph-rgw",
    category: "objstor",
    vendor: "lnx-srv-ceph-rgw",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Bucket)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
