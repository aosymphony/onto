//! # product-lnx-clt-ceph-fuse
//!
//! Vendor: Ceph Fndn. The userspace **ceph-fuse**
//! CephFS client — FUSE driver that links libcephfs.
//! Sister to [`product-lnx-clt-ceph`] (kernel `ceph.ko`).
//!
//! When to choose ceph-fuse over the kernel client:
//!   - The kernel client is too old (e.g. RHEL/CentOS
//!     ships kernels lagging upstream Ceph features).
//!   - You need a feature only present in libcephfs but
//!     not yet in the kernel module (per-client encryption,
//!     newer MDS-protocol epochs).
//!   - You're running on a host where loading kernel
//!     modules is not permitted (CI, hardened images).
//!
//! Trade-off: higher per-syscall latency than the kernel
//! client (extra context switches), and FUSE imposes its
//! own constraints on file handle lifetime.
//!
//! Notable surface:
//!   - **Mount syntax** — `ceph-fuse /mnt -m
//!     <mon-list> -r <subdir> -n client.<user>
//!     --keyring=<path>`. Or via `mount -t fuse.ceph` with
//!     fuse-utils.
//!   - **cephx auth** — same per-user keyring +
//!     cap-based authorization as the kernel client.
//!   - **libcephfs version** — pin via the ceph package
//!     installed on the host; backup tooling that depends
//!     on specific behavior should validate the version.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Comma-separated list of MON endpoints.
    pub mons: String,
    /// CephFS filesystem name.
    pub filesystem: String,
    /// CephFS path to mount (default `/`).
    #[serde(default = "default_subdir")]
    pub subdir: String,
    /// Local mount point.
    pub mount_point: PathBuf,
    /// cephx user name (default `admin`).
    #[serde(default = "default_user")]
    pub user: String,
    /// Path to the keyring file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyring: Option<PathBuf>,
    /// Pinned libcephfs major.minor (None = whatever the
    /// installed ceph package provides).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub libcephfs_version: Option<String>,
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
    #[error("ceph-fuse failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CephFuseFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("ceph-fuse binary not installed")]
    CephFuseMissing,
    #[error("FUSE not loaded / `/dev/fuse` unavailable: {0}")]
    FuseUnavailable(String),
    #[error("MON quorum unreachable from `{mons}`")]
    MonsUnreachable { mons: String },
    #[error("MDS for filesystem `{filesystem}` unavailable")]
    MdsUnavailable { filesystem: String },
    #[error("cephx auth failed for user `{user}`: {message}")]
    CephxAuth { user: String, message: String },
    #[error("subdir `{subdir}` does not exist in CephFS `{filesystem}`")]
    SubdirNotFound { filesystem: String, subdir: String },
    #[error("libcephfs version mismatch: required `{required}`, installed `{installed}`")]
    LibcephfsVersion { required: String, installed: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-clt-ceph-fuse",
    category: "fs",
    vendor: "lnx-clt-ceph-fuse",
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
