//! # product-lnx-srv-ceph-nfs
//!
//! Vendor: Ceph Foundation / Red Hat. **CephFS NFS
//! gateway** — NFS-Ganesha userspace server with the
//! `FSAL_CEPH` plug-in, exposing a CephFS filesystem to
//! NFSv3 + NFSv4.x clients without going through the
//! kernel CephFS mount.
//!
//! Sister to [`product-lnx-srv-ceph-smb`] +
//! `product-ceph` (cluster vocabulary in stor/).
//!
//! Notable surface:
//!   - **FSAL_CEPH** — Ganesha FSAL that talks libcephfs
//!     directly. Avoids double-buffering through a kernel
//!     mount.
//!   - **Active-active HA** — Ceph's nfs orch module
//!     (`ceph nfs cluster create`) deploys + manages a set
//!     of Ganesha containers behind a virtual IP, with
//!     graceful client failover (NFSv4 client state in
//!     RADOS pool).
//!   - **Export-by-FSAL** — exports defined as
//!     `EXPORT { FSAL { Name = CEPH; ... } ... }` in
//!     ganesha.conf, with per-export client list, sec
//!     flavors (sys / krb5 / krb5i / krb5p), squash policy.
//!   - **CephFS-specific** — exports map to CephFS
//!     subvolumes / subvolume groups + per-export user-
//!     auth via cephx caps.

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
    /// CephFS filesystem the NFS exports are rooted in.
    pub filesystem: String,
    /// Path to ganesha.conf (default
    /// `/etc/ganesha/ganesha.conf`).
    pub ganesha_conf: PathBuf,
    /// NFS export paths within the cluster. Empty = all
    /// NFS exports visible.
    #[serde(default)]
    pub nfs_exports: Vec<String>,
    /// NFS dialects exposed. Default: v3 + v4.2.
    #[serde(default = "default_versions")]
    pub versions: Vec<NfsVersion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NfsVersion {
    V3,
    V40,
    V41,
    V42,
}

fn default_versions() -> Vec<NfsVersion> {
    vec![NfsVersion::V3, NfsVersion::V42]
}

pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Server,
    foundation_asset::FsAttribute::Distributed,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Snapshot,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::Enterprise,
    foundation_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("ganesha.nfsd not running on gateway")]
    GaneshaNotRunning,
    #[error("FSAL_CEPH not loaded — install nfs-ganesha-ceph package")]
    FsalCephMissing,
    #[error("ceph.conf `{path}` parse error: {message}")]
    CephConfParse { path: PathBuf, message: String },
    #[error("ganesha.conf `{path}` parse error: {message}")]
    GaneshaConfParse { path: PathBuf, message: String },
    #[error("CephFS `{filesystem}` unreachable from gateway: {message}")]
    CephFsUnreachable { filesystem: String, message: String },
    #[error("NFS export `{export}` not found")]
    NfsExportNotFound { export: String },
    #[error("export `{export}` denies client `{client}`")]
    ExportClientDenied { export: String, client: String },
    #[error("Kerberos KDC unreachable for sec=krb5 export `{export}`")]
    KerberosKdcUnreachable { export: String },
    #[error("Ceph nfs orch cluster `{cluster}` degraded: {message}")]
    NfsOrchDegraded { cluster: String, message: String },
    #[error("malformed config: {0}")]
    Config(String),
}
