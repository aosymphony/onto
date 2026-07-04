//! # product-lnx-vxfs
//!
//! Vendor: Veritas (now Cohesity, post-2024 acquisition).
//! **Veritas File System** — commercial extents-based
//! journaling FS originally from VERITAS Software Corp.
//! (1991, on Solaris); ported to AIX, HP-UX, Linux, Windows.
//! Sold today as part of **Veritas InfoScale** (the umbrella
//! brand covering VxFS + VxVM + Storage Fndn + Cluster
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


pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Local,
    fndn_asset::FsAttribute::SingleHost,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::PosixAcls,
    fndn_asset::FsAttribute::NtAcls,
    fndn_asset::FsAttribute::Xattrs,
    fndn_asset::FsAttribute::Snapshot,
    fndn_asset::FsAttribute::Compression,
    fndn_asset::FsAttribute::Quotas,
    fndn_asset::FsAttribute::General,
    fndn_asset::FsAttribute::Enterprise,
    fndn_asset::FsAttribute::Lnx,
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


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-vxfs",
    category: "fs",
    vendor: "lnx-vxfs",
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
