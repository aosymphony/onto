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


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Local,
    asif_entity::FsAttribute::SingleHost,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::NtAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Forks,
    asif_entity::FsAttribute::Snapshot,
    asif_entity::FsAttribute::Compression,
    asif_entity::FsAttribute::Encryption,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Mac,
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
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
