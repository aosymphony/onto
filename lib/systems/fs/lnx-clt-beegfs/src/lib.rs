//! # product-lnx-clt-beegfs
//!
//! Vendor: ThinkParQ. The BeeGFS **client** — kernel
//! module (`beegfs.ko`) + userspace helper. Mounts a remote
//! BeeGFS cluster via the `beegfs-helperd` agent, which
//! resolves the cluster topology from the configured
//! `beegfs-mgmtd` (Management Daemon).
//!
//! Sister to [`product-lnx-srv-beegfs`] (the cluster-side
//! mgmtd / meta / storage daemons).
//!
//! Architecturally simpler than Lustre client: the kernel
//! module talks directly to the metadata + storage services
//! discovered through mgmtd; no MGS NID syntax to learn.
//! Configuration lives in `/etc/beegfs/beegfs-client.conf`
//! (`sysMgmtdHost`).
//!
//! Identity is the (mgmtd_host, mount_point) pair.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// `beegfs-mgmtd` host the client resolves the cluster
    /// topology against (cf. `sysMgmtdHost` in
    /// `/etc/beegfs/beegfs-client.conf`).
    pub mgmtd_host: String,
    /// Local mount point — where `mount -t beegfs` exposes
    /// the FS.
    pub mount_point: PathBuf,
}

/// Characteristics of a BeeGFS client mount.
pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Client,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Hpc,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount.beegfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("mgmtd `{mgmtd_host}` unreachable from client")]
    MgmtdUnreachable { mgmtd_host: String },
    #[error("beegfs kernel module not loaded: {0}")]
    KernelModule(String),
    #[error("beegfs-helperd not running: {0}")]
    HelperdNotRunning(String),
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
    id: "ontos-fs-lnx-clt-beegfs",
    category: "fs",
    vendor: "lnx-clt-beegfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
