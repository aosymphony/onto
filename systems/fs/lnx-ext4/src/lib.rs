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


pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Local,
    foundation_asset::FsAttribute::SingleHost,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Encryption,
    foundation_asset::FsAttribute::Quotas,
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
