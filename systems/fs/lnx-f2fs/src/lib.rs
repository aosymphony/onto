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


pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Local,
    foundation_asset::FsAttribute::SingleHost,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Encryption,
    foundation_asset::FsAttribute::General,
    foundation_asset::FsAttribute::Lnx,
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
