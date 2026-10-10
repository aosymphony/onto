//! # product-lnx-clt-ceph
//!
//! Vendor: Ceph Fndn. The Linux **kernel CephFS
//! client** — `ceph.ko` module + `mount.ceph` userspace
//! helper (`mount -t ceph`). The dominant production
//! CephFS client; lower-latency than the FUSE alternative
//! [`product-lnx-clt-ceph-fuse`] but constrained to
//! features the kernel module supports.
//!
//! Sister to [`product-lnx-clt-ceph-fuse`] +
//! [`product-lnx-srv-ceph-smb`] +
//! [`product-lnx-srv-ceph-nfs`] +
//! `product-ceph` (cluster vocabulary in stor/).
//!
//! Notable surface:
//!   - **Mount syntax** — `mount -t ceph
//!     <mon1>,<mon2>,<mon3>:/<subdir> /mnt -o
//!     name=<user>,secret=...`. Modern Ceph uses the
//!     v2 cluster-syntax (`<mon-list>:/path`).
//!   - **cephx auth** — per-user keyring at
//!     `/etc/ceph/ceph.client.<user>.keyring`; cap-based
//!     authorization (mds 'allow rw', mon 'allow r', osd
//!     'allow rw').
//!   - **Subvolume mounts** — most production deployments
//!     mount a CephFS subvolume rather than the FS root.
//!     The volumes plug-in (`ceph fs subvolume create`)
//!     produces the path under `/volumes/<subvolgroup>/...`.
//:   - **Snapshot dir** — `.snap` virtual directory under
//!     any mountpoint exposes per-directory snapshots.
//!   - **Recall behavior** — kernel client driven by MDS
//!     cap recall; backup tooling that pins file handles
//!     long-term should monitor MDS cap pressure.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Comma-separated list of MON endpoints
    /// (e.g. `10.0.0.1,10.0.0.2,10.0.0.3` or
    /// `mon1.example.com:3300`).
    pub mons: String,
    /// CephFS filesystem name (when the cluster has more
    /// than one FS — `ceph fs ls`).
    pub filesystem: String,
    /// CephFS path to mount (default `/`).
    #[serde(default = "default_subdir")]
    pub subdir: String,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// cephx user name (default `admin`).
    #[serde(default = "default_user")]
    pub user: String,
    /// Path to the keyring file
    /// (default `/etc/ceph/ceph.client.<user>.keyring`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyring: Option<PathBuf>,
}

fn default_subdir() -> String { "/".to_string() }
fn default_user() -> String { "admin".to_string() }

pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Client,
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
    #[error("mount.ceph failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("ceph.ko kernel module not loaded")]
    KernelModuleMissing,
    #[error("ceph-common (mount.ceph helper) not installed")]
    CephCommonMissing,
    #[error("MON quorum unreachable from `{mons}`")]
    MonsUnreachable { mons: String },
    #[error("MDS for filesystem `{filesystem}` unavailable")]
    MdsUnavailable { filesystem: String },
    #[error("cephx auth failed for user `{user}`: {message}")]
    CephxAuth { user: String, message: String },
    #[error("subdir `{subdir}` does not exist in CephFS `{filesystem}`")]
    SubdirNotFound { filesystem: String, subdir: String },
    #[error("MDS cap recall pressure — kernel client may evict file handles")]
    MdsCapPressure,
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-ceph",
    category: "fs",
    vendor: "lnx-clt-ceph",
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
        let expect: String = "/".to_string();
        assert_eq!(default_subdir(), expect);
        let expect: String = "admin".to_string();
        assert_eq!(default_user(), expect);
    }
}
