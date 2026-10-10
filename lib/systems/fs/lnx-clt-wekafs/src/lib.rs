//! # product-lnx-clt-wekafs
//!
//! Vendor: WEKA. The WekaFS **client** — the WEKA driver
//! that mounts WekaFS via the proprietary DPDK / RDMA /
//! userspace stack for zero-copy performance. (For non-WEKA
//! clients, NFS / SMB / S3 protocol gateways are also
//! exposed by the cluster — those clients are modelled as
//! [`product-nfs4-client`] / [`product-nfs3-client`] /
//! similar, not here.) Sister to
//! [`product-lnx-srv-wekafs`].
//!
//! Identity is the (cluster_name, mount_point) pair.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name the client mounts (matches `weka cluster
    /// info` on the cluster side).
    pub cluster_name: String,
    /// One or more backend-host endpoints (or a VIP) the
    /// client uses to bootstrap into the cluster topology.
    pub backend_endpoints: Vec<String>,
    /// Filesystem name within the cluster.
    pub filesystem: String,
    /// Local mount point exposed by `weka mount`.
    pub mount_point: PathBuf,
}

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Client,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::Tiering,
    asif_entity::FsAttribute::Ai,
    asif_entity::FsAttribute::Hpc,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("weka mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("backend endpoints all unreachable for cluster `{cluster_name}`")]
    BackendsUnreachable { cluster_name: String },
    #[error("WekaFS client driver not loaded: {0}")]
    DriverNotLoaded(String),
    #[error("filesystem `{filesystem}` not authorised for client")]
    FilesystemNotAuthorised { filesystem: String },
    #[error("io error on `{mount_point}`: {message}")]
    Io {
        mount_point: PathBuf,
        message: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-wekafs",
    category: "fs",
    vendor: "lnx-clt-wekafs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
