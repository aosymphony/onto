//! # product-lnx-xfs
//!
//! Vendor: SGI originally (1994, IRIX), mainstream Linux since
//! 2002. Default root FS on RHEL / CentOS / Rocky / Alma since
//! v7. High-performance journaling design — extents-based,
//! delayed allocation, B+tree directories, allocation groups
//! for parallelism.
//!
//! Notable XFS-specific vocabulary:
//!   - **Project quotas** (xfs_quota -x) — directory-tree-scoped
//!     quotas keyed by `project_id`. Distinct from user/group
//!     quotas; the closest other-FS analog is btrfs qgroups.
//!   - **Reflinks** (`cp --reflink`) — copy-on-write file
//!     copies, available since kernel 4.9 + xfsprogs 4.9 +
//!     `mkfs.xfs -m reflink=1`.
//!
//! Identity is the (device, mountpoint) pair. Operations use
//! `mount` / `umount`, `mkfs.xfs`, `xfs_repair`, `xfs_admin`,
//! `xfs_growfs`, `xfs_quota`, `xfs_db`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Block device backing the FS (e.g. `/dev/sda1`,
    /// `/dev/mapper/vg0-data`, `LABEL=…`, `UUID=…`).
    pub device: String,
    /// Where the FS is mounted (e.g. `/`, `/var/lib/data`).
    pub mountpoint: PathBuf,
    /// Optional project ID (xfs_quota -x project quotas) when
    /// operations are scoped to a project subtree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<u32>,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Local,
    asif_entity::FsAttribute::SingleHost,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Quotas,
    asif_entity::FsAttribute::General,
    asif_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mount failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MountFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("xfs_repair failed ({phase}): exit={exit_code}, stderr={stderr}")]
    XfsRepairFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("xfs_admin failed ({phase}): exit={exit_code}, stderr={stderr}")]
    XfsAdminFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("xfs_quota failed ({phase}): exit={exit_code}, stderr={stderr}")]
    XfsQuotaFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("device `{device}` not found or unreadable")]
    DeviceNotFound { device: String },
    #[error("mountpoint `{mountpoint}` not mounted as xfs")]
    MountpointMismatch { mountpoint: PathBuf },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-xfs",
    category: "fs",
    vendor: "lnx-xfs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
