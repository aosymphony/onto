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

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Client,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Encryption,
    foundation_asset::FsAttribute::Tiering,
    foundation_asset::FsAttribute::Ai,
    foundation_asset::FsAttribute::Hpc,
    foundation_asset::FsAttribute::Lnx,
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
