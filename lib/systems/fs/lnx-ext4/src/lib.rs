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


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Local,
    iasf_entity::FsAttribute::SingleHost,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Lnx,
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
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
