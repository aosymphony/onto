//! # product-ase
//!
//! Vendor: SAP (acquired Sybase 2010). Product-fndn crate
//! for **Adaptive Server Enterprise** — formerly Sybase ASE,
//! still widely deployed in financial-services / telco / public-
//! sector estates. Wire interface is TDS via `isql`.
//!
//! Two equivalent addressing modes:
//!   - host + port (default 5000)
//!   - server_name with an `interfaces` file lookup (the historic
//!     Sybase convention) — when set, takes precedence over
//!     host/port.
//!
//! Backup model is `DUMP DATABASE` (full) or `DUMP TRANSACTION`
//! (log) via the Backup Server. The dump path on the ASE host is
//! a backup-job concern and stays in the extractor's
//! `AseBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// ASE host. Ignored when `server_name` is set (isql uses
    /// the interfaces file instead).
    #[serde(default = "default_host")]
    pub host: String,
    /// TCP port (default 5000).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Optional server name — uses interfaces file lookup. When
    /// set, takes precedence over host/port.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_name: Option<String>,
    /// Username (default `sa`).
    #[serde(default = "default_user")]
    pub username: String,
    /// Password (passed via `isql -P`; production should use
    /// `-X` for encrypted password or external credential
    /// managers).
    #[serde(default, skip_serializing)]
    pub password: String,
    /// Database to connect to.
    pub database: String,
    /// Optional `interfaces` file path (`isql -I <file>`). Used
    /// when `server_name` is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interfaces_file: Option<PathBuf>,
}

fn default_host() -> String {
    "localhost".into()
}

fn default_port() -> u16 {
    5000
}

fn default_user() -> String {
    "sa".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("isql failed ({phase}): exit={exit_code}, stderr={stderr}")]
    IsqlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("backup server error: {0}")]
    BackupServer(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-ase",
    category: "db",
    vendor: "ase",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Emittable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Emit, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}

#[cfg(test)]
mod default_pins {
    //! Pin the serde default values: a mutated default (0, 1, "")
    //! must fail a test, not silently change parsed configs.
    use super::*;
    #[test]
    fn defaults_hold() {
        let expect: String = "localhost".into();
        assert_eq!(default_host(), expect);
        let expect: u16 = 5000;
        assert_eq!(default_port(), expect);
        let expect: String = "sa".into();
        assert_eq!(default_user(), expect);
    }
}
