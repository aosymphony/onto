//! # product-lnx-clt-vast
//!
//! Vendor: VAST Data. The VAST proprietary client — the
//! vendor NFS-over-RDMA / DASE client driver that mounts a
//! VAST cluster's single-namespace element store at high
//! throughput. (Generic NFS / SMB / S3 access against VAST's
//! protocol-handler CNodes is modelled by the standard
//! protocol-client crates, not here.) Sister to
//! [`product-lnx-srv-vastfs`].
//!
//! Identity is the (cluster_name, vip_pool, mount_point)
//! triple.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Cluster name (matches the VMS UI cluster identity).
    pub cluster_name: String,
    /// Load-balanced VIP pool the client mounts against.
    pub vip_pool: String,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// Tenant scope for the mount. None = the default tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenant: Option<String>,
}

pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Client,
    fndn_asset::FsAttribute::Distributed,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::PosixAcls,
    fndn_asset::FsAttribute::Xattrs,
    fndn_asset::FsAttribute::Quotas,
    fndn_asset::FsAttribute::Ai,
    fndn_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("VIP pool `{vip_pool}` unreachable for cluster `{cluster_name}`")]
    VipUnreachable {
        cluster_name: String,
        vip_pool: String,
    },
    #[error("VAST RDMA driver not loaded: {0}")]
    DriverNotLoaded(String),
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
    id: "ontos-fs-lnx-clt-vast",
    category: "fs",
    vendor: "lnx-clt-vast",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
