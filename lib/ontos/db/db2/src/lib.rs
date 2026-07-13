//! # product-db2
//!
//! Vendor: IBM. Product-fndn crate for **IBM Db2** —
//! discovered via the `db2` Command Line Processor (CLP).

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use fnas_asset::RunnerKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Db2 DSN — `db2://user[:pass]@host:port/DBNAME`.
    pub dsn: String,
    /// Schemas to discover. Empty = all non-system
    /// (excludes SYSIBM/SYSCAT/SYSSTAT/SYSPROC etc.).
    #[serde(default)]
    pub schemas: Vec<String>,
    #[serde(default)]
    pub executor: RunnerKind,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("db2 command failed ({phase}): exit={exit_code}, stderr={stderr}")]
    CommandFailed {
        phase: String,
        exit_code: i32,
        stderr: String,
    },
    #[error("parse: {0}")]
    Parse(String),
}


// ── ontology registration (Phase 4 category-default; refine per-vendor later) ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-db2",
    category: "db",
    vendor: "db2",
    object_kinds: &[fnas_asset::AssetKind::Data(fnas_asset::DataKind::Database)],
    capabilities: &[fnas_asset::KnownCapability::Discoverable, fnas_asset::KnownCapability::Extractable, fnas_asset::KnownCapability::Emittable, fnas_asset::KnownCapability::Protectable, fnas_asset::KnownCapability::Migratable],
    actions: &[fnas_asset::KnownAction::Discover, fnas_asset::KnownAction::Extract, fnas_asset::KnownAction::Emit, fnas_asset::KnownAction::Protect, fnas_asset::KnownAction::Migrate],
    links: &[fnas_asset::RelationshipKind::HostedOn],
}}
