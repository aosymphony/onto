//! # product-lnx-srv-gpfs
//!
//! Vendor: IBM. Originally **GPFS** (General Parallel File
//! System, mid-1990s); rebranded **IBM Spectrum Scale** in
//! 2015; rebranded again to **IBM Storage Scale** in 2023.
//! Real-name churn — code, vocabulary, and admin commands
//! (`mmlsfs`, `mmcrfs`, `mmchconfig`, …) all still use the
//! `mm` (Multi-Media — historic name) prefix and the GPFS
//! acronym in log messages.
//!
//! Distributed parallel filesystem aimed at:
//!   - HPC clusters (typical original deployment),
//!   - AI training data lakes (more recent positioning),
//!   - large-scale enterprise file storage (with snapshot,
//!     replication, encryption, policy-based ILM, AFM
//!     active-file-management caching).
//!
//! Notable Spectrum Scale vocabulary:
//!   - **Filesystem name** — the cluster-scoped FS handle
//!     (e.g. `gpfs1`, `data`, `scratch`). Not a path.
//!   - **Filesets** — independently-quotable subtrees within
//!     a filesystem; the closest btrfs analog is subvolumes.
//!   - **Storage pools** — disk-class tiers (SSD / HDD /
//!     tape) for ILM placement.
//!   - **AFM (Active File Management)** — async caching of
//!     remote filesystems; cache eviction + writeback policy.
//!   - **Snapshots** — per-filesystem (`mmcrsnapshot`) or
//!     per-fileset; CoW, instantaneous.
//!
//! Identity is the (cluster_name, filesystem, optional
//! fileset) triple. Operations use the `mm` command family
//! (`mmlsfs`, `mmlssnapshot`, `mmcrsnapshot`, `mmlsmount`,
//! `mmrestripefs`, `mmpolicy`).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// GPFS cluster name (the value reported by `mmlscluster`
    /// in the `GPFS cluster name:` field).
    pub cluster_name: String,
    /// Filesystem name within the cluster (as listed by
    /// `mmlsfs all`).
    pub filesystem: String,
    /// Optional fileset name. None = filesystem-wide
    /// operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fileset: Option<String>,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Server,
    iasf_entity::FsAttribute::Distributed,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::Tiering,
    iasf_entity::FsAttribute::Hpc,
    iasf_entity::FsAttribute::Ai,
    iasf_entity::FsAttribute::Enterprise,
    iasf_entity::FsAttribute::Lnx,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("mm-command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    MmCommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("filesystem `{filesystem}` not visible in cluster `{cluster_name}`")]
    FilesystemNotFound {
        cluster_name: String,
        filesystem: String,
    },
    #[error("fileset `{fileset}` not found in `{filesystem}`")]
    FilesetNotFound {
        filesystem: String,
        fileset: String,
    },
    #[error("snapshot `{snapshot}` already exists on `{filesystem}`")]
    SnapshotAlreadyExists {
        filesystem: String,
        snapshot: String,
    },
    #[error("AFM gateway unreachable: {0}")]
    AfmGateway(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-srv-gpfs",
    category: "fs",
    vendor: "lnx-srv-gpfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
