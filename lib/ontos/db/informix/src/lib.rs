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
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Database)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Emittable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Emit, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
