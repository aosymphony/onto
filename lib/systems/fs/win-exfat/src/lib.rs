//! # product-win-exfat
//!
//! Vendor: Microsoft (introduced 2006). **Extended File
//! Allocation Table** — the modern replacement for FAT32 on
//! removable media. Mandatory FS on SDXC cards (anything
//! 64 GB+); also dominant on USB sticks / external SSDs
//! used across Windows + macOS + Linux + camera + console
//! ecosystems.
//!
//! Mainstream Linux kernel since 5.4 (open-source
//! `exfat_fs` driver, contributed by Samsung). Earlier
//! installs use the FUSE-based `exfat-fuse` driver from the
//! `exfat-utils` package.
//!
//! Notable exFAT vocabulary:
//!   - **No POSIX permissions / ACLs / xattrs** — exFAT
//!     stores only basic create/access/modify timestamps and
//!     a coarse hidden/system/archive flag set. Backup
//!     tooling must not expect Linux-style metadata
//!     preservation across exFAT round-trips.
//!   - **256 EiB volume cap, 128 PiB file cap** — practically
//!     unlimited for removable-media use.
//!   - **No journaling** — corruption on unclean unmount is
//!     possible; `fsck.exfat` is the recovery path.
//!
//! Identity is the (device, mountpoint) pair. Operations use
//! `mkfs.exfat` / `mount.exfat` (in-kernel since 5.4),
//! `mount.exfat-fuse` (FUSE), `fsck.exfat`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccessPath {
    /// In-kernel `exfat` driver (Linux 5.4+, Samsung-
    /// contributed). Default and recommended.
    #[default]
    Kernel,
    /// FUSE-based `exfat-fuse` driver. Used when the kernel
    /// driver isn't available (older kernels) or when
    /// operating on macOS / FreeBSD via the FUSE port.
    Fuse,
    /// Native Windows / macOS access path (no Linux driver
    /// involved).
    Native,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Block device or partition backing the FS (e.g.
    /// `/dev/sdb1`, `/dev/disk2s1`).
    pub device: String,
    /// Where the FS is mounted.
    pub mountpoint: PathBuf,
    /// Wire access path.
    #[serde(default)]
    pub access: AccessPath,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Local,
    asif_entity::FsAttribute::SingleHost,
    asif_entity::FsAttribute::NonPosix,
    asif_entity::FsAttribute::Removable,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
    asif_entity::FsAttribute::Mac,
    asif_entity::FsAttribute::Win,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("fsck.exfat failed ({phase}): exit={exit_code}, stderr={stderr}")]
    FsckExfatFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("device `{device}` not found or unreadable")]
    DeviceNotFound { device: String },
    #[error("mountpoint `{mountpoint}` not mounted as exfat")]
    MountpointMismatch { mountpoint: PathBuf },
    #[error("metadata-not-supported on exfat for `{path}`: {detail}")]
    MetadataNotSupported { path: String, detail: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-win-exfat",
    category: "fs",
    vendor: "win-exfat",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
