//! # product-maxdb
//!
//! Vendor: SAP. Product-fndn crate for **SAP MaxDB** —
//! distinct from SAP HANA (different engine, different tooling).
//! Origin: SAP DB → MySQL MaxDB (briefly during the MySQL AB
//! period) → back to SAP. Still used for SAP Content Server and
//! some Business One installs. Wire interface is via `dbmcli`.
//!
//! Two equivalent auth modes:
//!   - inline `username` + `password` (driver passes `-u
//!     <user>,<pass>` — argv-visible, dev-only)
//!   - `xuser_key` referencing MaxDB's xuser store (driver
//!     passes `-U <key>` — credentials stay out of argv,
//!     production convention)
//!
//! Backup model is `dbmcli backup_start <template>` against a
//! pre-configured backup template. Backup kind (DATA /
//! INCREMENTAL / LOG) and template name are backup-job concerns
//! and stay in the extractor's `MaxdbBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// MaxDB database name (`-d <db>`).
    pub database: String,

    /// DBA username — used when `xuser_key` is unset.
    #[serde(default)]
    pub username: String,
    /// DBA password — used when `xuser_key` is unset.
    #[serde(default, skip_serializing)]
    pub password: String,
    /// xuser key (`-U <key>`) — preferred for production.
    /// When set, takes precedence over username/password.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xuser_key: Option<String>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("dbmcli failed ({phase}): exit={exit_code}, stderr={stderr}")]
    DbmcliFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("backup template error: {0}")]
    BackupTemplate(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-maxdb",
    category: "db",
    vendor: "maxdb",
    object_kinds: &[fnas_asset::AssetKind::Data(fnas_asset::DataKind::Database)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Emittable, fnas_asset::KnownCapability::Protectable, fnas_asset::KnownCapability::Migratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Emit, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Migrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
