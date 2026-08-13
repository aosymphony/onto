//! # product-lnx-srv-ceph-nfs
//!
//! Vendor: Ceph Fndn / Red Hat. **CephFS NFS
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

pub const ATTRIBUTES: &[fnas_asset::FsAttribute] = &[
    fnas_asset::FsAttribute::Server,
    fnas_asset::FsAttribute::Distributed,
    fnas_asset::FsAttribute::Posix,
    fnas_asset::FsAttribute::PosixAcls,
    fnas_asset::FsAttribute::Xattrs,
    fnas_asset::FsAttribute::Snapshot,
    fnas_asset::FsAttribute::Quotas,
    fnas_asset::FsAttribute::Enterprise,
    fnas_asset::FsAttribute::Lnx,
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


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-ceph-nfs",
    category: "fs",
    vendor: "lnx-srv-ceph-nfs",
    object_kinds: &[fnas_asset::AssetKind::Storage(fnas_asset::StorageKind::Filesystem)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Protectable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Pack, fnas_asset::KnownAction::Unpack],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: Vec<NfsVersion> = vec![NfsVersion::V3, NfsVersion::V42];
        assert_eq!(default_versions(), expect);
    }
}
