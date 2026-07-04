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
pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Client,
    fndn_asset::FsAttribute::Distributed,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::Xattrs,
    fndn_asset::FsAttribute::Quotas,
    fndn_asset::FsAttribute::Hpc,
    fndn_asset::FsAttribute::Ai,
    fndn_asset::FsAttribute::Lnx,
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
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
