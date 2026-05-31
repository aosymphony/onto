//! # product-lnx-vxfs
//!
//! Vendor: Veritas (now Cohesity, post-2024 acquisition).
//! **Veritas File System** — commercial extents-based
//! journaling FS originally from VERITAS Software Corp.
//! (1991, on Solaris); ported to AIX, HP-UX, Linux, Windows.
//! Sold today as part of **Veritas InfoScale** (the umbrella
//! brand covering VxFS + VxVM + Storage Foundation + Cluster
//! Server).
//!
//! Notable VxFS vocabulary that backup tooling needs:
//!   - **Disk Layout Version** (DLV) — on-disk format
//!     version (DLV5 → DLV15+). Some operations (e.g.
//!     online defragment, file-change-log) require a minimum
//!     DLV.
//!   - **Storage Checkpoints** (`fsckptadm`) — VxFS's
//!     in-FS persistent snapshot primitive (CoW). Marked
//!     `removable` / `non-removable`; deletion semantics
//!     differ.
//!   - **File Change Log** (FCL) — incremental tracking of
//!     namespace + extent changes for backup tools that
//!     want delta-only protection.
//!   - **Storage Tiering** (SmartTier) — multi-tier placement
//!     within a single FS via VxFS placement policies.
//!   - **VxVM volume backing** — VxFS typically sits on a
//!     Veritas Volume Manager volume; the (`diskgroup`,
//!     `volume`) pair identifies the underlying storage.
//!
//! Identity is the (vxvm_diskgroup, vxvm_volume, mountpoint)
//! triple. Operations use the Veritas command family
//! (`fsadm`, `fsckptadm`, `vxprint`, `vxassist`,
//! `vxlsdg`, `vxedit`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Veritas Volume Manager disk group (the named pool of
    /// disks that backs VxVM volumes — e.g. `datadg`,
    /// `appdg`).
    pub vxvm_diskgroup: String,
    /// VxVM volume within the disk group (e.g. `vol01`).
    pub vxvm_volume: String,
    /// Where the VxFS is mounted.
    pub mountpoint: PathBuf,
}


pub const ATTRIBUTES: &[foundation_asset::FsAttribute] = &[
    foundation_asset::FsAttribute::Local,
    foundation_asset::FsAttribute::SingleHost,
    foundation_asset::FsAttribute::Posix,
    foundation_asset::FsAttribute::PosixAcls,
    foundation_asset::FsAttribute::NtAcls,
    foundation_asset::FsAttribute::Xattrs,
    foundation_asset::FsAttribute::Snapshot,
    foundation_asset::FsAttribute::Compression,
    foundation_asset::FsAttribute::Quotas,
    foundation_asset::FsAttribute::General,
    foundation_asset::FsAttribute::Enterprise,
    foundation_asset::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("fsadm failed ({phase}): exit={exit_code}, stderr={stderr}")]
    FsadmFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("fsckptadm failed ({phase}): exit={exit_code}, stderr={stderr}")]
    FsckptadmFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("vxvm command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    VxvmFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("storage checkpoint `{checkpoint}` already exists on `{mountpoint}`")]
    CheckpointAlreadyExists {
        mountpoint: PathBuf,
        checkpoint: String,
    },
    #[error("FCL (file change log) not enabled on `{mountpoint}`")]
    FclNotEnabled { mountpoint: PathBuf },
    #[error("disk layout version `{dlv}` does not support requested operation")]
    DlvUnsupported { dlv: u32 },
    #[error("disk group `{diskgroup}` not imported / not visible")]
    DiskgroupNotFound { diskgroup: String },
    #[error("malformed config: {0}")]
    Config(String),
}
