//! # product-lnx-ext4
//!
//! Vendor: Linux kernel community (mainstream Linux journaling
//! filesystem since ~2008). Successor to ext3, in turn the
//! journaled successor to the original ext2. Default root FS on
//! most Linux distributions before the recent btrfs / xfs drift.
//!
//! Identity is the (device, mountpoint) pair. Operations go
//! through standard Linux tooling — `mount` / `umount`,
//! `mkfs.ext4`, `e2fsck`, `tune2fs`, `dumpe2fs`, `debugfs`.
//! There's no separate management surface beyond those binaries
//! plus the kernel's `/sys/fs/ext4/<device>/` knobs.
//!
//! Notable ext4 vocabulary captured in [`Config`]:
//!   - `device` — the block device backing the FS
//!     (e.g. `/dev/sda1`, `/dev/mapper/vg0-root`,
//!     `LABEL=root`, `UUID=…`).
//!   - `mountpoint` — POSIX mount path (e.g. `/`, `/home`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Block device backing the FS (e.g. `/dev/sda1`,
    /// `/dev/mapper/vg0-root`, `LABEL=root`, `UUID=…`).
    pub device: String,
    /// Where the FS is mounted (e.g. `/`, `/home`).
    pub mountpoint: PathBuf,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Local,
    asif_entity::FsAttribute::SingleHost,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::Quotas,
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
    #[error("e2fsck failed ({phase}): exit={exit_code}, stderr={stderr}")]
    E2fsckFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("tune2fs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    Tune2fsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("device `{device}` not found or unreadable")]
    DeviceNotFound { device: String },
    #[error("mountpoint `{mountpoint}` not mounted as ext4")]
    MountpointMismatch { mountpoint: PathBuf },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-ext4",
    category: "fs",
    vendor: "lnx-ext4",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
