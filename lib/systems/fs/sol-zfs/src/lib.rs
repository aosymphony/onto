//! # product-sol-zfs
//!
//! Vendor: Oracle Corporation. Product-fndn crate for
//! **Oracle Solaris ZFS** — Oracle's closed-source continuation
//! of the original Sun ZFS lineage. Ships only on Oracle
//! Solaris 11 (kernel-bundled). Sister product to
//! [`product-lnx-zfs`] (the OpenZFS community fork that
//! mainstream Linux / FreeBSD / macOS / Windows installs run).
//!
//! Both speak the same operator-facing surface (`zpool` /
//! `zfs` commands, dataset hierarchy, snapshot / clone /
//! send / recv semantics, properties for compression /
//! dedup / encryption / recordsize / atime / etc.). Where
//! they diverge:
//!
//!   - **Oracle-only features** — encrypted ZFS pools (the
//!     pre-OpenZFS-encryption format), shadow-data-migration,
//!     enterprise dedup, ZFS Storage Appliance integration
//!     (`shareiscsi`, `sharesmb` with AD-direct integration).
//!   - **Different feature flag namespace** — Oracle Solaris
//!     ZFS doesn't use the OpenZFS feature-flag model; it
//!     versions on integer `version` numbers up to 44 (the
//!     last-published Oracle ZFS version), so consumers must
//!     not invoke `zpool upgrade --features=…` style commands.
//!   - **No dRAID, no persistent L2ARC, no project quotas** —
//!     OpenZFS-only.
//!
//! Identity is the (pool, optional dataset) pair. The driver
//! runs `zfs` / `zpool` via the configured [`RunnerKind`].

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::RunnerKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// zpool name (e.g. `tank`, `rpool`). Scopes pool-level
    /// operations.
    pub pool: String,
    /// Optional dataset path within the pool. None = pool-wide
    /// operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataset: Option<String>,
    /// Where the `zfs` / `zpool` commands run.
    #[serde(default)]
    pub executor: RunnerKind,
}


pub const ATTRIBUTES: &[iasf_entity::FsAttribute] = &[
    iasf_entity::FsAttribute::Local,
    iasf_entity::FsAttribute::SingleHost,
    iasf_entity::FsAttribute::Posix,
    iasf_entity::FsAttribute::PosixAcls,
    iasf_entity::FsAttribute::NtAcls,
    iasf_entity::FsAttribute::Xattrs,
    iasf_entity::FsAttribute::Snapshot,
    iasf_entity::FsAttribute::Replication,
    iasf_entity::FsAttribute::Compression,
    iasf_entity::FsAttribute::Deduplication,
    iasf_entity::FsAttribute::Encryption,
    iasf_entity::FsAttribute::Quotas,
    iasf_entity::FsAttribute::General,
];

#[derive(Debug, Error)]
pub enum Error {
    #[error("zfs failed ({phase}): exit={exit_code}, stderr={stderr}")]
    ZfsFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("zpool failed ({phase}): exit={exit_code}, stderr={stderr}")]
    ZpoolFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("pool `{pool}` not imported / not visible")]
    PoolNotFound { pool: String },
    #[error("dataset `{dataset}` does not exist in pool `{pool}`")]
    DatasetNotFound { pool: String, dataset: String },
    #[error("snapshot `{snapshot}` already exists on `{dataset}`")]
    SnapshotAlreadyExists { dataset: String, snapshot: String },
    #[error("send/recv stream interrupted: {0}")]
    SendRecv(String),
    #[error("zpool version `{version}` does not support requested operation")]
    ZpoolVersionUnsupported { version: u32 },
    #[error("parse: {0}")]
    Parse(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-sol-zfs",
    category: "fs",
    vendor: "sol-zfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
