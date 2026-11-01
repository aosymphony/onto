//! # product-lnx-zfs
//!
//! Vendor: OpenZFS project (community fork of OpenSolaris ZFS,
//! mainstreamed after Oracle's 2010 closure of OpenSolaris).
//! Runs on FreeBSD, Linux (via the OpenZFS kernel module),
//! illumos, macOS (via OpenZFS on OS X / OpenZFSOnOSX), and
//! Windows (more recent port). Sister product to
//! [`product-sol-zfs`] (Oracle Solaris ZFS — closed-source
//! continuation of the original Sun ZFS).
//!
//! Both speak the same operator-facing surface (`zpool` /
//! `zfs` commands, dataset hierarchy, snapshot / clone /
//! send / recv semantics, properties for compression /
//! dedup / encryption / recordsize / atime / etc.). Where they
//! diverge is feature support — OpenZFS has dRAID, persistent
//! L2ARC, native encryption format details, and project
//! quotas that Oracle's branch lacks. The two product crates
//! exist so consumers can be precise about which target they
//! address (e.g. zpool feature flag vocabulary, send/recv
//! stream version compatibility).
//!
//! Identity is the (pool, optional dataset) pair. The driver
//! runs `zfs` / `zpool` via the configured [`RunnerKind`]
//! (local / ssh / sudo / container — same shell-execution
//! discipline as the db family).
//!
//! Snapshot semantics: `zfs snapshot tank/data@<name>` is
//! atomic at the dataset level; the snapshot lives forever in
//! `<mountpoint>/.zfs/snapshot/<name>/` until explicitly
//! destroyed. `zfs send …@snap | zfs recv …` produces a
//! portable byte stream — the canonical OpenZFS replication
//! primitive.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::RunnerKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// zpool name (e.g. `tank`, `rpool`, `zroot`). Scopes
    /// pool-level operations (`zpool status`, `zpool list`).
    pub pool: String,
    /// Optional dataset path within the pool, e.g.
    /// `tank/data/users`. None = pool-wide operations.
    /// Used for dataset-scoped commands (`zfs list`,
    /// `zfs snapshot`, `zfs send`).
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
    iasf_entity::FsAttribute::Lnx,
    iasf_entity::FsAttribute::Mac,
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
    #[error("feature `{feature}` requires zpool upgrade on `{pool}`")]
    FeatureNotEnabled { pool: String, feature: String },
    #[error("parse: {0}")]
    Parse(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-zfs",
    category: "fs",
    vendor: "lnx-zfs",
    object_kinds: &[iasf_entity::AssetKind::Storage(iasf_entity::StorageKind::Filesystem)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Protectable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Pack, iasf_entity::KnownAction::Unpack],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
