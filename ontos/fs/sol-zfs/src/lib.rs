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

pub use fndn_asset::RunnerKind;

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


pub const ATTRIBUTES: &[fndn_asset::FsAttribute] = &[
    fndn_asset::FsAttribute::Local,
    fndn_asset::FsAttribute::SingleHost,
    fndn_asset::FsAttribute::Posix,
    fndn_asset::FsAttribute::PosixAcls,
    fndn_asset::FsAttribute::NtAcls,
    fndn_asset::FsAttribute::Xattrs,
    fndn_asset::FsAttribute::Snapshot,
    fndn_asset::FsAttribute::Replication,
    fndn_asset::FsAttribute::Compression,
    fndn_asset::FsAttribute::Deduplication,
    fndn_asset::FsAttribute::Encryption,
    fndn_asset::FsAttribute::Quotas,
    fndn_asset::FsAttribute::General,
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
    object_kinds: &[fndn_asset::AssetKind::Storage(fndn_asset::StorageKind::Filesystem)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Protectable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Pack, fndn_asset::KnownAction::Unpack],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
