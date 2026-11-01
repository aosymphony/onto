//! # product-lnx-srv-ceph-smb
//!
//! Vendor: Ceph Fndn / Red Hat. **CephFS SMB
//! gateway** — Samba `smbd` running with the `vfs_ceph`
//! VFS module on top of a CephFS filesystem, exposing
//! the CephFS namespace to SMB2 / SMB3 clients without
//! re-exporting through a kernel mount.
//!
//! Sister to [`product-lnx-srv-ceph-nfs`] (NFS-Ganesha-on-
//! Ceph) and to `product-ceph` in stor/ (the cluster
//! vocabulary).
//!
//! Notable surface:
//!   - **vfs_ceph / vfs_ceph_snapshots** — Samba VFS
//!     modules that talk libcephfs directly. Avoids the
//!     double-buffer cost of a kernel mount + re-export.
//!   - **CTDB clustering** — for active-active SMB across
//!     multiple gateway nodes against the same CephFS
//!     namespace. Standard Ceph deployments place SMB
//!     gateways on dedicated nodes (or on the MDS-host
//!     nodes) with CTDB managing the cluster IP.
//!   - **Identity** — Active Directory bind via winbind;
//!     SID ↔ uid/gid mapping must be coordinated cluster-
//!     wide (CTDB shares the idmap_tdb / idmap_ad).
//!   - **CephFS-specific** — snapshot directory `.snap`,
//!     subvolume groups + subvolumes (the standard `volumes`
//!     plug-in), per-subvolume quotas.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Ceph cluster name (matches `ceph -s` output; default
    /// `ceph`).
    pub cluster_name: String,
    /// Path to ceph.conf (default `/etc/ceph/ceph.conf`).
    pub ceph_conf: PathBuf,
    /// CephFS filesystem the SMB shares are rooted in.
    pub filesystem: String,
    /// Path to the smb.conf that loads vfs_ceph (default
    /// `/etc/samba/smb.conf`).
    pub smb_conf: PathBuf,
    /// SMB share names. Empty = all SMB shares visible.
    #[serde(default)]
    pub smb_shares: Vec<String>,
    /// Whether CTDB is in front of Samba on this gateway.
    #[serde(default)]
    pub ctdb_clustered: bool,
}

pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("smbd not running on gateway")]
    SmbdNotRunning,
    #[error("vfs_ceph module not loaded — install samba-vfs-modules / samba-ceph package")]
    VfsCephMissing,
    #[error("ceph.conf `{path}` parse error: {message}")]
    CephConfParse { path: PathBuf, message: String },
    #[error("smb.conf `{path}` parse error: {message}")]
    SmbConfParse { path: PathBuf, message: String },
    #[error("CephFS `{filesystem}` not mountable from gateway: {message}")]
    CephFsUnreachable { filesystem: String, message: String },
    #[error("SMB share `{share}` not found")]
    SmbShareNotFound { share: String },
    #[error("CTDB cluster unhealthy: {0}")]
    CtdbUnhealthy(String),
    #[error("AD / winbind unreachable: {0}")]
    AdBindFailed(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-ceph-smb",
    category: "fs",
    vendor: "lnx-srv-ceph-smb",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
