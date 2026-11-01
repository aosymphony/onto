//! # product-mac-apfs
//!
//! Vendor: Apple. Default on macOS 10.13 High Sierra (2017) and
//! later, plus iOS / iPadOS / tvOS / watchOS. Replaces HFS+ as
//! the system FS across the Apple ecosystem.
//!
//! Notable APFS-specific vocabulary:
//!   - **Containers** — top-level allocation pool on a partition;
//!     contains one or more volumes that share free space.
//!   - **Volumes** — per-purpose namespaces (e.g. `Macintosh HD`
//!     + `Macintosh HD - Data` system/user split since macOS
//!     Catalina). Snapshots, clones, and quotas are per-volume.
//!   - **Snapshots** (`tmutil localsnapshot`, `apfs_snapshot`) —
//!     atomic CoW captures, used by Time Machine and the macOS
//!     installer's rollback mechanism.
//!   - **Clones** — `cp -c` produces a copy-on-write file copy
//!     instantaneously.
//!   - **Native encryption** — per-volume FileVault encryption
//!     with hardware-accelerated AES-XTS on Apple Silicon.
//!   - **Sparse files**, **defragmentation by reflow** rather
//!     than disk reorganization.
//!
//! Identity is the (container, volume, mountpoint) triple.
//! Operations use `diskutil apfs` (the canonical CLI),
//! `tmutil` (Time Machine snapshots), `mount` / `umount`,
//! `fsck_apfs`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// APFS container UUID (top-level allocation pool). Stable
    /// across reboots; visible from `diskutil apfs list`.
    pub container_uuid: String,
    /// Volume name within the container (e.g. `Macintosh HD`,
    /// `Macintosh HD - Data`, `Preboot`, `Recovery`, `VM`).
    pub volume: String,
    /// Where the volume is mounted (e.g. `/`, `/System/Volumes/Data`).
    pub mountpoint: PathBuf,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Local,
    iasf_entity::FsAttribute::SingleHost,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Forks,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Mac,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("diskutil apfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    DiskutilApfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("tmutil snapshot failed ({phase}): exit={exit_code}, stderr={stderr}")]
    TmutilFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("fsck_apfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    FsckApfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("container `{container_uuid}` not found or unmounted")]
    ContainerNotFound { container_uuid: String },
    #[error("volume `{volume}` does not exist in container `{container_uuid}`")]
    VolumeNotFound {
        container_uuid: String,
        volume: String,
    },
    #[error("encryption key required for FileVault-protected volume `{volume}`")]
    EncryptionLocked { volume: String },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-mac-apfs",
    category: "fs",
    vendor: "mac-apfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
