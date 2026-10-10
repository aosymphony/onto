//! # product-lnx-btrfs
//!
//! Vendor: Linux kernel community (started by Oracle 2007,
//! mainline since 2009). Default root FS on openSUSE / SUSE
//! Linux Enterprise; widely used elsewhere for its
//! copy-on-write + snapshot story.
//!
//! Btrfs sits between conventional filesystems (ext4 / xfs)
//! and full storage products (zfs) — it has rich features
//! borrowed from ZFS:
//!
//!   - **Subvolumes** — independently mountable namespaces
//!     within a single Btrfs filesystem. Snapshots ARE
//!     subvolumes (created from another subvolume via `btrfs
//!     subvolume snapshot`).
//!   - **Snapshots** — atomic copy-on-write captures, effectively
//!     instantaneous. Read-only snapshots can be sent / received
//!     between Btrfs filesystems via `btrfs send | btrfs
//!     receive`.
//!   - **Compression** — per-file or per-subvolume (`zlib`,
//!     `lzo`, `zstd`).
//!   - **Multi-device** — RAID0 / 1 / 10 / 5 / 6 across multiple
//!     block devices in a single FS.
//!   - **Quotas (qgroups)** — per-subvolume quotas; enable via
//!     `btrfs quota enable`.
//!
//! Identity is the (mountpoint, optional subvolume) pair —
//! since a single Btrfs FS can host many subvolumes, the
//! subvolume is part of the address. Operations use `btrfs`
//! (the subcommand-rich CLI from `btrfs-progs`), `mount` /
//! `umount`, `mkfs.btrfs`, `btrfs check`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Block device backing the FS (e.g. `/dev/sda1`,
    /// `/dev/mapper/vg0-data`). Multi-device Btrfs has
    /// multiple devices but accepts any one for mount —
    /// subsequent devices are auto-discovered.
    pub device: String,
    /// Where the FS is mounted (e.g. `/`, `/var/lib/data`).
    pub mountpoint: PathBuf,
    /// Optional subvolume path within the FS (e.g.
    /// `@`, `@home`, `containers/runtime`). None = root
    /// subvolume.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subvolume: Option<String>,
}


pub const ATTRIBUTES: &[asif_entity::FsAttribute] = &[
    asif_entity::FsAttribute::Local,
    asif_entity::FsAttribute::SingleHost,
    asif_entity::FsAttribute::Posix,
    asif_entity::FsAttribute::PosixAcls,
    asif_entity::FsAttribute::Xattrs,
    asif_entity::FsAttribute::Snapshot,
    asif_entity::FsAttribute::Replication,
    asif_entity::FsAttribute::Compression,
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
    #[error("btrfs check failed ({phase}): exit={exit_code}, stderr={stderr}")]
    BtrfsCheckFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("btrfs subvolume failed ({phase}): exit={exit_code}, stderr={stderr}")]
    BtrfsSubvolumeFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("btrfs send/receive failed ({phase}): exit={exit_code}, stderr={stderr}")]
    BtrfsSendReceiveFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("device `{device}` not found or unreadable")]
    DeviceNotFound { device: String },
    #[error("mountpoint `{mountpoint}` not mounted as btrfs")]
    MountpointMismatch { mountpoint: PathBuf },
    #[error("subvolume `{subvolume}` does not exist on `{mountpoint}`")]
    SubvolumeNotFound {
        mountpoint: PathBuf,
        subvolume: String,
    },
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-btrfs",
    category: "fs",
    vendor: "lnx-btrfs",
    object_kinds: &[asif_entity::AssetKind::Storage(asif_entity::StorageKind::Filesystem)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Protectable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Pack, asif_entity::KnownAction::Unpack],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
