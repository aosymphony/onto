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

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Server,
    asif_entity::FsAttribute::Distributed,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Snapshot,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Enterprise,
    asif_entity::FsAttribute::Lnx,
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
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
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
