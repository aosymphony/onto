//! # product-mac-hfs-plus
//!
//! Vendor: Apple. Sometimes called **HFS Plus** or **Mac OS
//! Extended** in Disk Utility. Default macOS filesystem from
//! Mac OS 8.1 (1998) until macOS 10.13 High Sierra (2017),
//! when [`product-apfs`] took over. Still encountered on:
//!   - older macs (anything stuck on macOS 10.12 or earlier),
//!   - external HDDs / Time Machine drives that haven't been
//!     converted,
//!   - cross-platform exchange formats where APFS support is
//!     immature on the receiving side.
//!
//! Notable HFS+ vocabulary:
//!   - **Resource forks** — file metadata stream (icon /
//!     resource data) layered atop the main data fork.
//!     Backup tooling ignoring forks loses metadata for
//!     classic Mac apps.
//!   - **HFS+ ACLs** — NFSv4-derived ACLs distinct from POSIX.
//!   - **Compression** — transparent per-file LZVN /
//!     LZFSE / zlib compression via xattrs (driven by the
//!     `decmpfs` mechanism).
//!   - **Time Machine** support via per-file
//!     `com.apple.metadata:_kMDItemHFSCompressionFormat` and
//!     hard-link directory captures.
//!
//! Identity is the (device, mountpoint) pair. Operations use
//! `diskutil` (Apple-side), `mount` / `umount`, `fsck_hfs`,
//! plus on Linux the `hfsplus`-utils package.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Block device backing the FS (e.g. `/dev/disk2s1` on
    /// macOS, `/dev/sdb1` on Linux).
    pub device: String,
    /// Where the FS is mounted.
    pub mountpoint: PathBuf,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Local,
    iasf_entity::FsAttribute::SingleHost,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Forks,
    iasf_entity::FsAttribute::General,
    iasf_entity::FsAttribute::Mac,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("fsck_hfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    FsckHfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("resource fork decode failed on `{path}`: {message}")]
    ResourceForkDecode { path: String, message: String },
    #[error("decmpfs (transparent compression) decode failed on `{path}`: {message}")]
    DecmpfsDecode { path: String, message: String },
    #[error("device `{device}` not found or unreadable")]
    DeviceNotFound { device: String },
    #[error("mountpoint `{mountpoint}` not mounted as hfs+")]
    MountpointMismatch { mountpoint: PathBuf },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-mac-hfs-plus",
    category: "fs",
    vendor: "mac-hfs-plus",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
