//! # product-lnx-f2fs
//!
//! Vendor: Samsung (originated 2012, mainlined into Linux 3.8
//! in 2013). **Flash-Friendly File System** — designed for the
//! sequential-write / random-read access patterns of NAND
//! flash storage. Default user-data FS on many Android phones;
//! used for SSDs, eMMC, UFS modules, and increasingly for
//! NVMe in compute environments where the workload matches.
//!
//! Notable F2FS-specific vocabulary:
//!   - **Log-structured layout** — writes are sequential
//!     within zones (Cleaning, GC, segment management).
//!   - **Multi-head logging** — separate log streams for
//!     hot / warm / cold data, reducing write amplification.
//!   - **Atomic write / volatile write** ioctls — F2FS-
//!     specific primitives for transactional file updates
//!     (used by Android's SQLite / RocksDB).
//!   - **fsck.f2fs / dump.f2fs / inject.f2fs** — the
//!     `f2fs-tools` package provides the offline toolchain.
//!
//! Identity is the (device, mountpoint) pair. Operations use
//! `mkfs.f2fs`, `fsck.f2fs`, `mount.f2fs`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Block device backing the FS (e.g. `/dev/mmcblk0p1`,
    /// `/dev/nvme0n1p2`, `/dev/sda1`).
    pub device: String,
    /// Where the FS is mounted.
    pub mountpoint: PathBuf,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Local,
    iasf_entity::FsAttribute::SingleHost,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Encryption,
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
    #[error("fsck.f2fs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    FsckF2fsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("device `{device}` not found or unreadable")]
    DeviceNotFound { device: String },
    #[error("mountpoint `{mountpoint}` not mounted as f2fs")]
    MountpointMismatch { mountpoint: PathBuf },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-f2fs",
    category: "fs",
    vendor: "lnx-f2fs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
