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

pub use ifas_entity::RunnerKind;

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


pub const ATTRIBUTES: &[ifas_entity::FsAttribute] = &[
    ifas_entity::FsAttribute::Local,
    ifas_entity::FsAttribute::SingleHost,
    ifas_entity::FsAttribute::Posix,
    ifas_entity::FsAttribute::PosixAcls,
    ifas_entity::FsAttribute::NtAcls,
    ifas_entity::FsAttribute::Xattrs,
    ifas_entity::FsAttribute::Snapshot,
    ifas_entity::FsAttribute::Replication,
    ifas_entity::FsAttribute::Compression,
    ifas_entity::FsAttribute::Deduplication,
    ifas_entity::FsAttribute::Encryption,
    ifas_entity::FsAttribute::Quotas,
    ifas_entity::FsAttribute::General,
    ifas_entity::FsAttribute::Lnx,
    ifas_entity::FsAttribute::Mac,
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
// The configuration check of this ontos (onto_core::check_config).
onto_core::register_config!("ontos-fs-lnx-zfs", Config);

onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-fs-lnx-zfs",
    category: "fs",
    vendor: "lnx-zfs",
    object_kinds: &[ifas_entity::AssetKind::Storage(ifas_entity::StorageKind::Filesystem)],
    capabilities: &[ifas_entity::KnownCapability::Discoverable, ifas_entity::KnownCapability::Protectable],
    actions: &[ifas_entity::KnownAction::Discover, ifas_entity::KnownAction::Protect, ifas_entity::KnownAction::Pack, ifas_entity::KnownAction::Unpack],
    links: &[ifas_entity::RelationshipKind::HostedOn],
}}

// Versions (OpenZFS 2.1 to 2.3), stability, identity.
onto_core::register_ontos_meta! { onto_core::OntosMeta {
    id: "ontos-fs-lnx-zfs",
    stability: onto_core::Stability::Experimental,
    versions: &[onto_core::VersionRange { from: "2.1", to: Some("2.3") }],
    identity: &["host", "pool_guid", "dataset"],
}}
