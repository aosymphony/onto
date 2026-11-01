//! # product-informix
//!
//! Vendor: IBM (originally Informix Software, acquired 2001).
//! Product-fndn crate for **IBM Informix** — distinct from
//! IBM Db2 (separate engine, separate tooling). Wire interface
//! is the Informix protocol via `dbaccess`/`onbar`.
//!
//! Identity is the Informix environment triple — INFORMIXDIR
//! (install root), ONCONFIG (per-server config file name),
//! INFORMIXSERVER (server name from sqlhosts). These three are
//! the canonical Informix addressing convention; the driver
//! exports them into the env before invoking `onbar`.
//!
//! Backup model is `onbar -b` against a Storage Manager (ON-Bar
//! backs up to ISM / TSM / NetBackup / etc.). Backup level
//! (full / incremental) and dbspace selection are backup-job
//! concerns and stay in the extractor's `InformixBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// `INFORMIXDIR` — Informix install root (e.g.
    /// `/opt/informix`).
    pub informixdir: String,
    /// `ONCONFIG` — per-server config file name (e.g.
    /// `onconfig.prod1`). Lives under
    /// `$INFORMIXDIR/etc/$ONCONFIG`.
    pub onconfig: String,
    /// `INFORMIXSERVER` — server name from sqlhosts.
    pub informixserver: String,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("onbar failed ({phase}): exit={exit_code}, stderr={stderr}")]
    OnbarFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("Storage Manager error: {0}")]
    StorageManager(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-informix",
    category: "db",
    vendor: "informix",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Emittable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Emit, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
