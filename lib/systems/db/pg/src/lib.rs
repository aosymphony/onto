//! # product-postgres
//!
//! Vendor: PostgreSQL Global Development Group (community).
//! Product-fndn crate for **PostgreSQL** — discovered via
//! the `psql` / `pg_dump` CLI tools (not REST). Auth lives in
//! the DSN per Postgres convention; `executor: RunnerKind`
//! says where to run the CLI.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use asif_entity::RunnerKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// PG DSN — `postgres://user[:pass]@host:port/dbname[?...]`.
    /// Auth (password, sslmode, hostaddr, etc.) is encoded in
    /// the DSN per Postgres convention.
    pub dsn: String,
    /// Schemas to discover. Empty = all non-system (excludes
    /// `pg_catalog`, `information_schema`, `pg_toast`).
    #[serde(default)]
    pub schemas: Vec<String>,
    /// Where to run psql / pg_dump.
    #[serde(default)]
    pub executor: RunnerKind,
}

/// Kind of PostgreSQL code-bearing object.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ObjectKind {
    /// `CREATE FUNCTION ... LANGUAGE plpgsql` etc.
    Function,
    /// `CREATE PROCEDURE` (PG 11+).
    Procedure,
    Trigger,
    View,
}

impl ObjectKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ObjectKind::Function => "function",
            ObjectKind::Procedure => "procedure",
            ObjectKind::Trigger => "trigger",
            ObjectKind::View => "view",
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


// ── ontology registration ──
onto_core::register_ontos! { onto_core::OntosType {
    id: "ontos-db-pg",
    category: "db",
    vendor: "pg",
    object_kinds: &[asif_entity::AssetKind::Data(asif_entity::DataKind::Database)],
    capabilities: &[
        asif_entity::KnownCapability::Discoverable,
        asif_entity::KnownCapability::Extractable,
        asif_entity::KnownCapability::Emittable,
        asif_entity::KnownCapability::Protectable,
        asif_entity::KnownCapability::Migratable,
    ],
    actions: &[
        asif_entity::KnownAction::Discover,
        asif_entity::KnownAction::Extract,
        asif_entity::KnownAction::Emit,
        asif_entity::KnownAction::Protect,
        asif_entity::KnownAction::Migrate,
    ],
    links: &[asif_entity::RelationshipKind::HostedOn],
}}
