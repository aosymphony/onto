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
    object_kinds: &[fndn_asset::AssetKind::Data(fndn_asset::DataKind::Database)],
    capabilities: &[fndn_asset::KnownCapability::Discoverable, fndn_asset::KnownCapability::Extractable, fndn_asset::KnownCapability::Emittable, fndn_asset::KnownCapability::Protectable, fndn_asset::KnownCapability::Migratable],
    actions: &[fndn_asset::KnownAction::Discover, fndn_asset::KnownAction::Extract, fndn_asset::KnownAction::Emit, fndn_asset::KnownAction::Protect, fndn_asset::KnownAction::Migrate],
    links: &[fndn_asset::RelationshipKind::HostedOn],
}}
