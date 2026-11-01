//! # product-edb-epas
//!
//! Vendor: EnterpriseDB. Product-fndn crate for **EDB
//! Postgres Advanced Server (EPAS)** — Oracle-compatible
//! Postgres distribution. Discovered via `psql` / `pg_dump`
//! (Postgres-compatible) plus EDB-specific package introspection.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use iasf_entity::RunnerKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// EPAS DSN — `postgres://user[:pass]@host:port/dbname`
    /// (Postgres wire protocol).
    pub dsn: String,
    #[serde(default)]
    pub schemas: Vec<String>,
    #[serde(default)]
    pub executor: RunnerKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    Function,
    Procedure,
    Trigger,
    View,
    /// EPAS Oracle-compat package — `CREATE PACKAGE` /
    /// `CREATE PACKAGE BODY`. Sourced from `edb_package` /
    /// `edb_package_body` system tables.
    Package,
    /// EPAS Oracle-compat synonym. Sourced from `pg_synonym` /
    /// `dba_synonyms`.
    Synonym,
}

impl ObjectKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ObjectKind::Function => "function",
            ObjectKind::Procedure => "procedure",
            ObjectKind::Trigger => "trigger",
            ObjectKind::View => "view",
            ObjectKind::Package => "package",
            ObjectKind::Synonym => "synonym",
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("psql command failed ({phase}): exit={exit_code}, stderr={stderr}")]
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
    id: "ontos-db-edb-epas",
    category: "db",
    vendor: "edb-epas",
    object_kinds: &[iasf_entity::AssetKind::Data(iasf_entity::DataKind::Database)],
    capabilities: &[iasf_entity::KnownCapability::Discoverable, iasf_entity::KnownCapability::Extractable, iasf_entity::KnownCapability::Emittable, iasf_entity::KnownCapability::Protectable, iasf_entity::KnownCapability::Migratable],
    actions: &[iasf_entity::KnownAction::Discover, iasf_entity::KnownAction::Extract, iasf_entity::KnownAction::Emit, iasf_entity::KnownAction::Protect, iasf_entity::KnownAction::Migrate],
    links: &[iasf_entity::RelationshipKind::HostedOn],
}}
