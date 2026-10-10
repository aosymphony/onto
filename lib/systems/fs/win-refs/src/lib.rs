//! # product-win-refs
//!
//! Vendor: Microsoft. **Resilient File System** — introduced
//! with Windows Server 2012 as the next-generation NTFS
//! successor for high-volume / high-resilience workloads
//! (Hyper-V VHDX storage, Storage Spaces Direct, backup
//! repositories). Available on Windows Server + Windows 11
//! Pro for Workstations / Enterprise.
//!
//! Notable ReFS-specific vocabulary:
//!   - **Block Clone** — copy-on-write file copies via
//!     `FSCTL_DUPLICATE_EXTENTS_TO_FILE`. The basis for fast
//!     VM snapshots (used by Hyper-V checkpoints, Veeam
//!     synthetic-full reconstruction).
//!   - **Sparse VDL** (Valid Data Length) — initialise large
//!     files in O(1) without zero-writing.
//!   - **Integrity streams** — per-file integrity checksums
//!     (toggled via `Set-FileIntegrity`); detect + auto-repair
//!     bit-rot when paired with a redundant Storage Spaces
//!     volume.
//!   - **Mirror-accelerated parity** — Storage Spaces
//!     placement tier; ReFS routes hot data to mirror tier,
//!     cold data to parity tier.
//!
//! ReFS deliberately drops some NTFS features (compression,
//! EFS, hard links, named streams as ADS, file system-level
//! encryption) — backup tooling must check feature support
//! per-file.
//!
//! Identity is the (volume, mountpoint) pair. Operations use
//! `Format-Volume -FileSystem REFS`, `Get-FileIntegrity`,
//! `Repair-FileIntegrity`, `Get-Volume`, `Optimize-Volume`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Volume identifier (drive letter `D:`, `\\?\Volume{...}\`
    /// GUID path, or Storage Spaces virtual disk).
    pub volume: String,
    /// Where the FS is mounted (typically the drive letter).
    pub mountpoint: PathBuf,
    /// Whether integrity streams are enabled on this volume
    /// (controls whether backup tooling should expect / verify
    /// per-file checksums).
    #[serde(default)]
    pub integrity_streams_enabled: bool,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Local,
    asif_entity::FsAttribute::SingleHost,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::NtAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Snapshot,
    asif_entity::FsAttribute::Replication,
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Win,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("Format-Volume / mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("Repair-FileIntegrity failed ({phase}): exit={exit_code}, stderr={stderr}")]
    IntegrityRepairFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("integrity-stream checksum mismatch on `{path}`")]
    IntegrityChecksumMismatch { path: String },
    #[error("block-clone (FSCTL_DUPLICATE_EXTENTS_TO_FILE) failed on `{path}`: {message}")]
    BlockCloneFailed { path: String, message: String },
    #[error("ReFS does not support feature `{feature}` (NTFS-only)")]
    UnsupportedFeature { feature: String },
    #[error("volume `{volume}` not found or not ReFS")]
    VolumeNotFound { volume: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-win-refs",
    category: "fs",
    vendor: "win-refs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
