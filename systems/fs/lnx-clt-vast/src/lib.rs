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

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Client,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Ai,
    foundation_asset::FsAttribute::Lnx,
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
