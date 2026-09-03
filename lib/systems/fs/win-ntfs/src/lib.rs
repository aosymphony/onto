//! # product-win-ntfs
//!
//! Vendor: Microsoft (NT File System, since Windows NT 3.1
//! in 1993). Default FS for Windows installs from NT through
//! Windows 11; widely used on external drives + dual-boot
//! Linux setups via `ntfs-3g` (FUSE) or the in-kernel
//! `ntfs3` driver (since Linux 5.15).
//!
//! Notable NTFS-specific vocabulary:
//!   - **Volume identity** — typically a drive letter on
//!     Windows (`C:`, `D:`) or a mountpoint on Linux. The
//!     volume's NTFS UUID + label are stable identifiers.
//!   - **Alternate Data Streams (ADS)** — per-file streams
//!     beyond the default unnamed one (`file:streamname`
//!     syntax). Backup tooling that ignores ADS loses data.
//!   - **NT-style ACLs** — distinct from POSIX ACLs;
//!     SID-based DACL/SACL.
//!   - **Reparse points** — symlinks, junctions, mount points,
//!     dedup links, OneDrive placeholders, all share the same
//!     reparse-point primitive.
//!   - **Compression / encryption** — per-file flags;
//!     compression is in-NTFS LZNT1, encryption is EFS.
//!
//! Identity is the (volume, mountpoint) pair. Operations on
//! Windows use `mountvol`, `chkdsk`, `fsutil`; on Linux via
//! `ntfs-3g` use `mount.ntfs-3g`, `ntfsfix`, `ntfslabel`,
//! `ntfsclone`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AccessPath {
    /// Native Windows access (mountvol / fsutil / chkdsk).
    #[default]
    Native,
    /// Linux via the in-kernel `ntfs3` driver
    /// (Paragon-contributed, since Linux 5.15). Faster + more
    /// thoroughly tested write support than ntfs-3g.
    Ntfs3,
    /// Linux via `ntfs-3g` (FUSE userspace driver). Older,
    /// widely deployed, slower than ntfs3.
    Ntfs3g,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Volume identifier. On Windows: drive letter (`C:`,
    /// `D:`) or `\\?\Volume{...}\` GUID path. On Linux:
    /// block device (`/dev/sda1`).
    pub volume: String,
    /// Where the FS is mounted. On Windows this is typically
    /// the drive letter (mirrors `volume`); on Linux it's a
    /// POSIX mountpoint.
    pub mountpoint: PathBuf,
    /// Wire access path.
    #[serde(default)]
    pub access: AccessPath,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Local,
    iasf_entity::FsAttribute::SingleHost,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Forks,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Win,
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
    #[error("chkdsk / ntfsfix failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CheckFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("alternate data stream `{stream}` decode failed on `{path}`: {message}")]
    AdsDecode {
        path: String,
        stream: String,
        message: String,
    },
    #[error("NT ACL parse failed on `{path}`: {message}")]
    NtAclParse { path: String, message: String },
    #[error("reparse point on `{path}` could not be resolved: {message}")]
    ReparsePoint { path: String, message: String },
    #[error("volume `{volume}` not found or not NTFS")]
    VolumeNotFound { volume: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-win-ntfs",
    category: "fs",
    vendor: "win-ntfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
