//! # product-lnx-tmpfs
//!
//! Vendor: Linux kernel community (replaced the older `ramfs`
//! in 2002). RAM + swap-backed filesystem; standard mount for
//! `/tmp` / `/run` / `/dev/shm` / `/var/run` on most modern
//! distributions, plus container-runtime ephemeral mounts and
//! `kubelet emptyDir: { medium: Memory }`.
//!
//! tmpfs is special-cased in any backup / discovery tool
//! because:
//!   - **Contents are ephemeral** — nothing on a tmpfs mount
//!     survives a reboot. Backing it up is almost always a
//!     bug; the discovery / dispatch surface should be able
//!     to identify and skip tmpfs mounts.
//!   - **Size is dynamic** — `size=` mount option caps the
//!     upper bound; actual consumption fluctuates with usage.
//!     Disk-usage stats (`df`) report the cap, not utilisation.
//!   - **No persistent backing device** — `device` is the
//!     literal string `tmpfs` (not a path) in `/etc/fstab` /
//!     `/proc/mounts`.
//!
//! Identity is the (mountpoint, optional size_limit_bytes)
//! pair. Operations: `mount -t tmpfs`, `umount`, plus reading
//! `/proc/mounts` + `/sys/fs/tmpfs/` for live state.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Where the tmpfs is mounted (e.g. `/tmp`, `/run`,
    /// `/dev/shm`).
    pub mountpoint: PathBuf,
    /// Optional upper-bound size in bytes (the `size=` mount
    /// option). None = the mount-time default (typically
    /// half of RAM).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_limit_bytes: Option<u64>,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Local,
    asif_entity::FsAttribute::SingleHost,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::Ephemeral,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("mountpoint `{mountpoint}` not mounted as tmpfs")]
    MountpointMismatch { mountpoint: PathBuf },
    #[error("size limit exceeded on `{mountpoint}`: {used_bytes} > {limit_bytes}")]
    SizeLimitExceeded {
        mountpoint: PathBuf,
        used_bytes: u64,
        limit_bytes: u64,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-tmpfs",
    category: "fs",
    vendor: "lnx-tmpfs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
