//! # product-sap-hana
//!
//! Vendor: SAP. Product-fndn crate for **SAP HANA** —
//! the in-memory column-store DB at the heart of S/4HANA. Wire
//! interface is HANA SQL via `hdbsql`. Single-tenant systems
//! address the SystemDB on port 30015 (`3<inst>15`); multi-tenant
//! (MDC) systems carry tenant DBs on 30041, 30043, … or
//! `3<inst>4N` per tenant index. The `target_db` field disambiguates.
//!
//! Backup model is the SQL `BACKUP DATA` statement. The
//! destination handle (FILE path or BACKINT integration) is a
//! backup-job concern and stays in the extractor's
//! `HanaBackupConfig`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// HANA host (default `localhost`).
    #[serde(default = "default_host")]
    pub host: String,
    /// HANA SQL port (default 30015 — single-tenant SystemDB).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Username (default `SYSTEM`).
    #[serde(default = "default_user")]
    pub username: String,
    /// Password (passed via `hdbsql -p`).
    #[serde(default, skip_serializing)]
    pub password: String,
    /// Target database (`-d <db>`). For single-container systems
    /// this is the SID; for MDC this is the SystemDB or a tenant
    /// DB name.
    pub target_db: String,
}

fn default_host() -> String {
    "localhost".into()
}

fn default_port() -> u16 {
    30015
}

fn default_user() -> String {
    "SYSTEM".into()
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("hdbsql failed ({phase}): exit={exit_code}, stderr={stderr}")]
    HdbsqlFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("BACKINT integration error: {0}")]
    Backint(String),
    #[error("malformed config: {0}")]
    Config(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-sap-hana",
    category: "db",
    vendor: "sap-hana",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[asif_entity::KnownCapability::Discoverable, asif_entity::KnownCapability::Extractable, asif_entity::KnownCapability::Emittable, asif_entity::KnownCapability::Protectable, asif_entity::KnownCapability::Migratable],
    actions: &[asif_entity::KnownAction::Discover, asif_entity::KnownAction::Extract, asif_entity::KnownAction::Emit, asif_entity::KnownAction::Protect, asif_entity::KnownAction::Migrate],
    links: &[asif_entity::RelationshipKind::HostedOn],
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
        let expect: u16 = 30015;
        assert_eq!(default_port(), expect);
        let expect: String = "SYSTEM".into();
        assert_eq!(default_user(), expect);
    }
}
